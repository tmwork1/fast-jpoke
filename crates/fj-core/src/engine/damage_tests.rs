//! ダメージ計算のゴールデンテスト (P2-C)。データは `tools/gen_damage_golden.py` が jpoke から生成。
//!
//! - `golden_pure`: ハンドラ無しの前提で、damage.rs の純関数を Battle メソッドと同じ順に組んで突合 (常時実行)。
//! - `golden_battle`: Battle を構築して `query_calc_damages` を突合。P2-A (状態構築) / P2-B (emit) /
//!   P2-D (is_floating, deals_physical_damage) の実装が揃うまで `#[ignore]`。統合後に外す。

use fj_data::stats::{calc_hp, calc_stat, chmp_to_legacy_effort};
use fj_data::{Move, MoveFlag, Nature, Species, Type};

use super::*;

const GOLDEN: &str = include_str!("damage_golden.txt");

struct MonCase {
    species: Species,
    level: u8,
    nature: Nature,
    ivs: [u8; 6],
    evs: [u8; 6],
    /// atk, def, spa, spd
    boosts: [i8; 4],
    tera: Option<Type>,
    stellar_boosted: bool,
}

struct Case {
    att: MonCase,
    def: MonCase,
    mv: Move,
    critical: bool,
    rolls: Vec<i64>,
    line: usize,
}

fn csv<T: std::str::FromStr>(s: &str) -> Vec<T>
where
    T::Err: std::fmt::Debug,
{
    s.split(',').map(|x| x.parse().unwrap()).collect()
}

fn parse_mon(s: &str) -> MonCase {
    let f: Vec<&str> = s.split(' ').collect();
    assert_eq!(f.len(), 8, "{s}");
    let ivs: [u8; 6] = if f[3] == "-" {
        [31; 6]
    } else {
        csv::<u8>(f[3]).try_into().unwrap()
    };
    let boosts: [i8; 4] = if f[5] == "-" {
        [0; 4]
    } else {
        csv::<i8>(f[5]).try_into().unwrap()
    };
    MonCase {
        species: Species::from_name(f[0]).unwrap_or_else(|| panic!("species {}", f[0])),
        level: f[1].parse().unwrap(),
        nature: Nature::from_name(f[2]).unwrap(),
        ivs,
        evs: csv::<u8>(f[4]).try_into().unwrap(),
        boosts,
        tera: if f[6] == "-" {
            None
        } else {
            Some(Type::from_name(f[6]).unwrap())
        },
        stellar_boosted: f[7] == "1",
    }
}

fn parse_rolls(s: &str) -> Vec<i64> {
    if let Some((first, diffs)) = s.split_once(':') {
        let mut v = vec![first.parse::<i64>().unwrap()];
        for c in diffs.chars() {
            let last = *v.last().unwrap();
            v.push(last + c.to_digit(10).unwrap() as i64);
        }
        v
    } else {
        csv(s)
    }
}

fn cases() -> Vec<Case> {
    GOLDEN
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.is_empty())
        .map(|(i, l)| {
            let cols: Vec<&str> = l.split('\t').collect();
            let (mv, crit) = cols[2].split_once(' ').unwrap();
            let rolls = parse_rolls(cols[3]);
            assert_eq!(rolls.len(), 16);
            Case {
                att: parse_mon(cols[0]),
                def: parse_mon(cols[1]),
                mv: Move::from_name(mv).unwrap_or_else(|| panic!("move {mv}")),
                critical: crit == "1",
                rolls,
                line: i + 1,
            }
        })
        .collect()
}

// ---- 純関数経路 (ハンドラ無しの Battle と同じ順で組む) ------------------------

/// `Pokemon._recalc_stats` 相当 (fj_data::stats)。
fn stats(m: &MonCase) -> [i32; 6] {
    let d = m.species.data();
    let nc = m.nature.modifier();
    let lv = m.level as u32;
    let mut s = [0i32; 6];
    for i in 0..6 {
        let (b, iv, ev) = (
            d.base[i] as u32,
            m.ivs[i] as u32,
            chmp_to_legacy_effort(m.evs[i] as u32),
        );
        s[i] = if i == 0 {
            calc_hp(lv, b, iv, ev)
        } else {
            calc_stat(lv, b, iv, ev, nc[i])
        } as i32;
    }
    s
}

/// `Pokemon.rank_modifier`。
fn rank_mod(v: i8) -> f64 {
    let v = v as f64;
    if v >= 0.0 {
        (2.0 + v) / 2.0
    } else {
        2.0 / (2.0 - v)
    }
}

/// `Pokemon.types` (上書き無し): テラ中は [tera] (ステラは元タイプ)。
fn types(m: &MonCase) -> Vec<Type> {
    match m.tera {
        Some(t) if t != Type::Stellar => vec![t],
        _ => m.species.data().types.to_vec(),
    }
}

fn boost_of(m: &MonCase, s: Stat) -> i8 {
    match s {
        Stat::Atk => m.boosts[0],
        Stat::Def => m.boosts[1],
        Stat::Spa => m.boosts[2],
        Stat::Spd => m.boosts[3],
        _ => 0,
    }
}

fn pure_damages(c: &Case) -> DamageRolls {
    let data = c.mv.data();
    let mv = ActiveMove {
        id: c.mv,
        ty: data.type_,
        category: data.category,
        base_power: data.power.map(|p| p as i32),
        is_forced_continuation: false,
        slot: None,
        temp_pp: data.pp,
    };
    let (sa, sd) = (stats(&c.att), stats(&c.def));
    // final_power
    let power = final_power_arith(
        mv.base_power.unwrap(),
        4096,
        tera_floor_applies(c.att.tera, &mv),
    );
    // final_attack
    let (use_def, st) = attack_stat_source(&mv);
    let (src, src_stats) = if use_def {
        (&c.def, &sd)
    } else {
        (&c.att, &sa)
    };
    let r = crit_rank(rank_mod(boost_of(src, st)), c.critical, true);
    let attack = final_stat_arith(src_stats[st as usize], r, 4096);
    // final_defense
    let phys = mv.category == MoveCategory::Physical || mv.has_flag(MoveFlag::PhysicalDamage);
    let ds = if phys { Stat::Def } else { Stat::Spd };
    let r = crit_rank(rank_mod(boost_of(&c.def, ds)), c.critical, false);
    let defense = final_stat_arith(sd[ds as usize], r, 4096);
    let maxd = max_damage(c.att.level, power, attack, defense, c.critical);
    // type modifiers
    let orig = c.att.species.data().types.contains(&mv.ty);
    let boosted = c.att.stellar_boosted;
    let stab = stab_base(mv.ty, orig, c.att.tera, boosted);
    let dtypes = types(&c.def);
    let def_type = if mv.ty == Type::Stellar && c.def.tera.is_some() {
        8192
    } else {
        let floating = (mv.ty == Type::Ground).then(|| dtypes.contains(&Type::Flying));
        type_chart_modifier(mv.ty, &dtypes, floating)
    };
    apply_rolls(maxd, [stab, def_type, 4096, 4096, 4096])
}

#[test]
fn golden_pure() {
    let cs = cases();
    assert!(cs.len() >= 1000);
    let mut bad = Vec::new();
    for c in &cs {
        let got = pure_damages(c);
        if got.as_slice() != c.rolls.as_slice() {
            bad.push(format!(
                "line {}: want {:?} got {:?}",
                c.line,
                c.rolls,
                got.as_slice()
            ));
        }
    }
    assert!(
        bad.is_empty(),
        "{} / {} mismatches:\n{}",
        bad.len(),
        cs.len(),
        bad[..bad.len().min(10)].join("\n")
    );
}

#[test]
fn rolls_floor_and_zero() {
    // 無効 (相性 0) は 0 のまま、ダメージ補正 >0 なら最低 1
    assert!(apply_rolls(10, [4096, 0, 4096, 4096, 4096])
        .iter()
        .all(|&d| d == 0));
    assert!(apply_rolls(1, [4096, 1024, 4096, 4096, 4096])
        .iter()
        .all(|&d| d == 1));
    // 急所 1.5 倍は五捨五超入
    assert_eq!(max_damage(50, 1, 1, 1000, true), 3); // 2 * 1.5 = 3
    assert_eq!(round_half_down(5.0 * 1.5), 7);
}

#[test]
fn stab_table() {
    use Type::{Dragon, Fire, Flying, Ground, Ice, Stellar, Water};
    assert_eq!(stab_base(Fire, true, None, false), 6144);
    assert_eq!(stab_base(Fire, false, None, false), 4096);
    assert_eq!(stab_base(Fire, true, Some(Fire), false), 8192);
    assert_eq!(stab_base(Fire, false, Some(Fire), false), 6144);
    assert_eq!(stab_base(Fire, true, Some(Water), false), 6144);
    assert_eq!(stab_base(Fire, true, Some(Stellar), false), 8192);
    assert_eq!(stab_base(Fire, true, Some(Stellar), true), 6144);
    assert_eq!(stab_base(Fire, false, Some(Stellar), false), 4915);
    assert_eq!(stab_base(Fire, false, Some(Stellar), true), 4096);
    // 浮いていないひこうにじめんは等倍、浮いていれば 0
    assert_eq!(
        type_chart_modifier(Ground, &[Flying, Fire], Some(false)),
        8192
    );
    assert_eq!(type_chart_modifier(Ground, &[Fire], Some(true)), 0);
    assert_eq!(type_chart_modifier(Ice, &[Flying, Dragon], None), 16384);
}

// ---- Battle 経路 (統合後に有効化) ---------------------------------------------

fn build_mon(m: &MonCase, mv: Option<Move>) -> crate::state::Pokemon {
    use crate::state::{Pokemon, PokemonBuild};
    let mut b = PokemonBuild::new(m.species);
    b.level = m.level;
    b.nature = m.nature;
    b.ability = fj_data::Ability::None;
    b.item = fj_data::Item::None;
    b.ivs = m.ivs;
    b.evs = m.evs;
    if let Some(mv) = mv {
        b.moves.clear();
        b.moves.push(mv);
    }
    let mut p = Pokemon::new(&b);
    for (i, s) in [Stat::Atk, Stat::Def, Stat::Spa, Stat::Spd]
        .iter()
        .enumerate()
    {
        p.boosts[*s as usize] = m.boosts[i];
    }
    if let Some(t) = m.tera {
        p.tera_type = t;
        p.is_terastallized = true;
    }
    p
}

#[test]
#[ignore = "P2-A/B/D 統合後に有効化"]
fn golden_battle() {
    use crate::state::BattleOption;
    let cs = cases();
    let mut bad = Vec::new();
    for c in &cs {
        let mut t0 = arrayvec::ArrayVec::new();
        t0.push(build_mon(&c.att, Some(c.mv)));
        let mut t1 = arrayvec::ArrayVec::new();
        t1.push(build_mon(&c.def, None));
        let mut b = Battle::new([t0, t1], 1, 1, BattleOption::default());
        for st in b.states.iter_mut() {
            st.active = Some(0);
        }
        let (a, d) = (MonRef::new(0, 0), MonRef::new(1, 0));
        if c.att.stellar_boosted {
            b.mon_mut(a).mem_battle.stellar_boosted_types |= 1 << (c.mv.data().type_ as u32);
        }
        let got = b.query_calc_damages(a, d, c.mv, c.critical);
        if got.as_slice() != c.rolls.as_slice() {
            bad.push(format!(
                "line {}: want {:?} got {:?}",
                c.line,
                c.rolls,
                got.as_slice()
            ));
        }
    }
    assert!(
        bad.is_empty(),
        "{} mismatches:\n{}",
        bad.len(),
        bad[..bad.len().min(10)].join("\n")
    );
}
