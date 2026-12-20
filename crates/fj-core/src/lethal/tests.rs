//! 致死率計算の単体テスト。ゴールデン (`lethal_golden.rs`) は `tools/gen_lethal_golden.py` が jpoke から生成。
//! ハンドラ群 (基本ループ / 特性 / 道具 / 固定ダメージ技 / 技 / ターン終了時) ごとに 1 テスト。

use arrayvec::ArrayVec;
use fj_data::{Ability, Ailment, Item, MoveCategory, Species, Terrain, Volatile, Weather};

use super::*;
use crate::state::{BattleOption, PokemonBuild, Stat};

#[path = "lethal_golden.rs"]
mod golden;

/// ゴールデンの状態設定 (gen_lethal_golden.py の setup と同じ)。
pub(super) enum S {
    Weather(&'static str, i8),
    Terrain(&'static str, i8),
    Ailment(u8, &'static str),
    Volatile(u8, &'static str, i16),
    Hp(u8, i32),
    Boost(u8, &'static str, i8),
    StatRaised(u8),
    LastDamage(u8, u16, &'static str),
}

pub(super) struct Case {
    pub group: &'static str,
    pub name: &'static str,
    pub atk: (&'static str, &'static str, &'static str),
    pub def: (&'static str, &'static str, &'static str),
    pub setup: &'static [S],
    pub moves: &'static [(&'static str, u32)],
    pub critical: bool,
    pub secondary: bool,
    pub max_attack: u32,
    pub expect: &'static str,
    pub monitor: &'static str,
}

fn stat(s: &str) -> Stat {
    match s {
        "atk" => Stat::Atk,
        "def" => Stat::Def,
        "spa" => Stat::Spa,
        "spd" => Stat::Spd,
        "spe" => Stat::Spe,
        _ => panic!("stat {s}"),
    }
}

fn build_mon(m: (&str, &str, &str)) -> Pokemon {
    let mut b = PokemonBuild::new(Species::from_name(m.0).expect(m.0));
    if !m.1.is_empty() {
        b.ability = Ability::from_name(m.1).expect(m.1);
    }
    if !m.2.is_empty() {
        b.item = Item::from_name(m.2).expect(m.2);
    }
    Pokemon::new(&b)
}

/// jpoke `testing.start_battle(team0=[atk], team1=[def])` + setup。
fn build(c: &Case) -> Battle {
    let t0: ArrayVec<Pokemon, 6> = [build_mon(c.atk)].into_iter().collect();
    let t1: ArrayVec<Pokemon, 6> = [build_mon(c.def)].into_iter().collect();
    let mut b = Battle::new([t0, t1], 1, 1, BattleOption::default());
    b.start([&[0], &[0]]);
    let act = |b: &Battle, s: u8| b.active(s).unwrap();
    for op in c.setup {
        match *op {
            S::Weather(w, n) => {
                b.set_weather(Weather::from_name(w).unwrap(), n);
            }
            S::Terrain(t, n) => {
                b.set_terrain(Terrain::from_name(t).unwrap(), n);
            }
            S::Ailment(s, a) => {
                let m = act(&b, s);
                b.set_ailment(m, Ailment::from_name(a).unwrap(), None, None, true);
            }
            S::Volatile(s, v, n) => {
                let m = act(&b, s);
                b.set_volatile(m, Volatile::from_name(v).unwrap(), Some(n), None);
            }
            S::Hp(s, v) => {
                let m = act(&b, s);
                b.mon_mut(m).hp = v as u16;
            }
            S::Boost(s, st, v) => {
                let m = act(&b, s);
                b.mon_mut(m).boosts[stat(st).idx()] = v;
            }
            S::StatRaised(s) => {
                let m = act(&b, s);
                b.mon_mut(m).mem_turn.stat_raised = true;
            }
            S::LastDamage(s, d, cat) => {
                let m = act(&b, s);
                let cat = match cat {
                    "physical" => MoveCategory::Physical,
                    _ => MoveCategory::Special,
                };
                b.mon_mut(m).mem_turn.last_damage_taken = (d, Some(cat));
            }
        }
    }
    b
}

fn canon_dist(d: &Dist) -> String {
    let tf = |x: bool| if x { 'T' } else { 'F' };
    d.iter()
        .map(|(s, f)| {
            format!(
                "{}{}{}*{}",
                s.value,
                tf(s.ability_enabled),
                tf(s.item_enabled),
                f
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn canon(rs: &[LethalHitResult]) -> String {
    rs.iter()
        .map(|r| {
            format!(
                "{}.{}[{}][{}]",
                r.attack_count,
                r.hit_count,
                canon_dist(&r.hp_dist),
                canon_dist(&r.damage_dist)
            )
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn canon_mon(m: &Pokemon) -> String {
    let boosts = [Stat::Atk, Stat::Def, Stat::Spa, Stat::Spd, Stat::Spe]
        .iter()
        .zip(["atk", "def", "spa", "spd", "spe"])
        .filter(|(s, _)| m.boosts[s.idx()] != 0)
        .map(|(s, n)| format!("{n}{}", m.boosts[s.idx()]))
        .collect::<Vec<_>>()
        .join(",");
    let vols = m
        .volatiles
        .iter()
        .map(|v| v.id.name())
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "hp{} b[{boosts}] a[{}] v[{vols}] i[{}]",
        m.hp,
        m.ailment.name().name(),
        m.item.name().name()
    )
}

fn run_group(group: &str) {
    let mut n = 0;
    for c in golden::CASES.iter().filter(|c| c.group == group) {
        let b = build(c);
        let moves: Vec<(Move, u32)> = c
            .moves
            .iter()
            .map(|&(m, k)| (Move::from_name(m).expect(m), k))
            .collect();
        let (rs, mon) =
            b.calc_lethal_monitor(0, &moves, c.critical, c.secondary, c.max_attack, None);
        assert_eq!(canon(&rs), c.expect, "case {}", c.name);
        let got_mon = format!(
            "A:{} D:{}",
            canon_mon(&mon.attacker),
            canon_mon(&mon.defender)
        );
        assert_eq!(got_mon, c.monitor, "monitor {}", c.name);
        n += 1;
    }
    assert!(n > 0);
}

#[test]
fn golden_basic() {
    run_group("basic");
}

#[test]
fn golden_ability() {
    run_group("ability");
}

#[test]
fn golden_item() {
    run_group("item");
}

#[test]
fn golden_fixed_damage() {
    run_group("fixed");
}

#[test]
fn golden_move_effects() {
    run_group("move");
}

#[test]
fn golden_turn_end() {
    run_group("status");
}

fn tackle_battle() -> Battle {
    let c = golden::CASES.iter().find(|c| c.name == "tackle3").unwrap();
    build(c)
}

/// `resume_from`: 起点 HP・分布・攻撃回数を引き継ぎ、続けて計算した結果と一致する。
#[test]
fn resume_from_continues() {
    let b = tackle_battle();
    let mv = [(Move::Tackle, 1)];
    let full = b.calc_lethal(0, &mv, false, false, 2, None);
    let first = b.calc_lethal(0, &mv, false, false, 1, None);
    let second = b.calc_lethal(0, &mv, false, false, 1, Some(&first[0]));
    assert_eq!(second.len(), 1);
    assert_eq!(second[0].attack_count, 2);
    assert_eq!(second[0].hp_dist, full[1].hp_dist);
    assert_eq!(second[0].initial_hp, full[0].initial_hp);
    // 元の Battle は変更されない
    assert_eq!(
        b.mon(b.active(1).unwrap()).hp,
        b.mon(b.active(1).unwrap()).max_hp()
    );
}

/// `LethalHitResult.__add__` (jpoke `test_LethalHitResult加算_...`)。
#[test]
fn hit_result_add() {
    let b = tackle_battle();
    let mv = [(Move::Tackle, 1)];
    let direct = b.calc_lethal(0, &mv, false, false, 2, None);
    let one = b.calc_lethal(0, &mv, false, false, 1, None);
    let combined = direct[0].add(&one[0]);
    assert_eq!(combined.attack_count, 2);
    assert_eq!(combined.hit_count, 1);
    assert_eq!(combined.hp_dist, direct[1].hp_dist);
    assert_eq!((combined.min_damage(), combined.max_damage()), (40, 48));
}

/// 確率は Python の int / int と同じ。
#[test]
fn lethal_probability() {
    let c = golden::CASES
        .iter()
        .find(|c| c.name == "scale_shot4")
        .unwrap();
    let b = build(c);
    let rs = b.calc_lethal(0, &[(Move::ScaleShot, 4)], false, false, 1, None);
    let p = rs.last().unwrap().lethal_probability();
    assert!(p > 0.0 && p < 1.0);
    let last = rs.last().unwrap();
    let zero = last.hp_counter().into_iter().find(|e| e.0 == 0).unwrap().1;
    assert_eq!(p, Freq::ratio(&zero, &last.hp_dist.total()));
}

/// 頻度が u128 を超える (16^40 超) 長い計算でも桁あふれしない。
#[test]
fn big_frequencies() {
    let c = golden::CASES.iter().find(|c| c.name == "tackle3").unwrap();
    let mut b = build(c);
    // カイリューを十分硬くして 40 ヒット以上生存させる
    let d = b.active(1).unwrap();
    b.mon_mut(d).boosts[Stat::Def.idx()] = 6;
    let a = b.active(0).unwrap();
    b.mon_mut(a).boosts[Stat::Atk.idx()] = -6;
    let rs = b.calc_lethal(0, &[(Move::Tackle, 5)], false, false, 9, None);
    let last = rs.last().unwrap();
    assert!(rs.len() >= 33, "{}", rs.len());
    assert!(matches!(last.hp_dist.total(), Freq::Big(_)));
    let p = last.lethal_probability();
    assert!((0.0..=1.0).contains(&p));
}

/// DamageFromHp: おやこあい合成 (みねうち) は HP-1 でキャップし続ける。
#[test]
fn damage_from_hp_second_hit_cap() {
    let dd = Dist::from_values([30, 40]);
    let f = DamageFromHp::SecondHit(Box::new(DamageFromHp::FalseSwipe), true);
    let r = f.eval(35, &dd);
    // 30→37→cap34, 40→min(40,34)=34→42→cap34
    assert_eq!(r.counter(), vec![(34, Freq::from(2u64))]);
    assert_eq!(DamageFromHp::Half.eval(1, &dd).counter()[0].0, 1);
    assert_eq!(DamageFromHp::Endeavor(50).eval(30, &dd).counter()[0].0, 0);
}
