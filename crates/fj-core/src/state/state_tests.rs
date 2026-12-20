//! P2-A (state) の単体テスト。jpoke 由来のゴールデン値は `state_golden.rs` (tools/gen_state_golden.py)。

use arrayvec::ArrayVec;
use fj_data::{Ability, AbilityFlag, DisableReason, Item, Move, Nature, Species, Type, Volatile};

use super::state_golden::{HP_POLICY, STATS, WEIGHTS};
use crate::pyhash::reseed;
use crate::state::*;

fn sp(name: &str) -> Species {
    Species::from_name(name).unwrap_or_else(|| panic!("species {name}"))
}

fn mon(name: &str) -> Pokemon {
    Pokemon::new(&PokemonBuild::new(sp(name)))
}

#[test]
fn golden_stats() {
    for &(name, nature, level, ivs, evs, stats, hp) in STATS {
        let mut b = PokemonBuild::new(sp(name));
        b.nature = Nature::from_name(nature).unwrap();
        b.level = level;
        b.ivs = ivs;
        b.evs = evs;
        let p = Pokemon::new(&b);
        assert_eq!(p.stats, stats, "{name} {nature} lv{level} {ivs:?} {evs:?}");
        assert_eq!(p.hp, hp);
        // 構築後の set_* 経由でも同じ値になる。
        let mut q = mon(name);
        q.set_level(level, HpPolicy::KeepAbsolute);
        q.set_nature(b.nature, HpPolicy::KeepAbsolute);
        q.set_ivs(ivs, HpPolicy::KeepAbsolute);
        q.set_evs(evs, HpPolicy::KeepAbsolute);
        assert_eq!((q.stats, q.hp), (stats, hp));
    }
}

#[test]
fn golden_weights() {
    for &(name, ab, it, w) in WEIGHTS {
        let mut b = PokemonBuild::new(sp(name));
        b.ability = Ability::from_name(ab).unwrap();
        b.item = Item::from_name(it).unwrap();
        assert_eq!(Pokemon::new(&b).weight(), w, "{name} {ab} {it}");
    }
}

#[test]
fn golden_hp_policy() {
    for &(name, dmg, evs, policy, hp, max_hp) in HP_POLICY {
        let mut p = mon(name);
        p.hp = p.max_hp() - dmg;
        let pol = match policy {
            "keep_absolute" => HpPolicy::KeepAbsolute,
            "keep_ratio" => HpPolicy::KeepRatio,
            _ => HpPolicy::Reset,
        };
        p.set_evs(evs, pol);
        assert_eq!(
            (p.hp, p.max_hp()),
            (hp, max_hp),
            "{name} {dmg} {evs:?} {policy}"
        );
    }
}

#[test]
fn build_defaults() {
    let p = mon("ピカチュウ");
    assert_eq!(p.nature, Nature::Serious);
    assert_eq!(p.level, 50);
    assert_eq!(p.moves.len(), 1);
    assert_eq!(p.moves[0].id, Move::Splash);
    assert_eq!(p.tera_type, Type::Electric);
    assert_eq!(p.hp, p.max_hp());
    assert!(p.ability.revealed && p.item.revealed && p.moves[0].revealed);
    assert!(!p.revealed);
    assert_eq!(p.boosts, [0; 8]);
}

#[test]
fn set_stat_inverse() {
    let mut p = mon("ガブリアス");
    let target = {
        let mut q = mon("ガブリアス");
        q.set_evs_at(1, 32, HpPolicy::KeepAbsolute);
        q.stats[1]
    };
    p.set_stat(1, target, HpPolicy::KeepAbsolute);
    assert_eq!((p.evs[1], p.stats[1]), (32, target));
    // 該当なしは変更しない。
    p.set_stat(1, 1, HpPolicy::KeepAbsolute);
    assert_eq!(p.evs[1], 32);
    p.set_stats(&[(Stat::Hp, p.max_hp())], HpPolicy::KeepAbsolute);
    assert_eq!(p.evs[0], 0);
}

#[test]
fn types_override_rules() {
    let mut p = mon("リザードン"); // ほのお/ひこう
    assert_eq!(p.types().as_slice(), [Type::Fire, Type::Flying]);
    p.mem_switch.added_types.push(Type::Grass);
    p.mem_switch.added_types.push(Type::Fire); // 既存は追加しない
    assert_eq!(
        p.types().as_slice(),
        [Type::Fire, Type::Flying, Type::Grass]
    );
    p.mem_switch.removed_types.push(Type::Flying);
    assert_eq!(p.types().as_slice(), [Type::Fire, Type::Grass]);
    p.mem_switch.volatile_override_type = Some(Type::Water);
    // added は「上書き後の base に無いもの」を追記するので Fire も付く (jpoke 実測)。
    assert_eq!(p.types().as_slice(), [Type::Water, Type::Grass, Type::Fire]);
    p.mem_switch.ability_override_type = Some(Type::Rock);
    assert_eq!(p.types().as_slice(), [Type::Rock, Type::Grass, Type::Fire]);
    p.mem_switch.move_override_types = Some([Type::Ice, Type::Flying].into_iter().collect());
    assert_eq!(p.types().as_slice(), [Type::Ice, Type::Grass, Type::Fire]); // removed は適用
    assert!(p.has_type(Type::Ice) && !p.has_type(Type::Flying));
    // テラ: removed 無視・added は追記。
    p.tera_type = Type::Steel;
    p.terastallize();
    assert_eq!(p.types().as_slice(), [Type::Steel, Type::Grass, Type::Fire]);
    assert_eq!(
        p.types_before_tera().as_slice(),
        [Type::Ice, Type::Grass, Type::Fire]
    );
    // ステラ: transform_types > 種族タイプ。
    p.tera_type = Type::Stellar;
    assert_eq!(
        p.types().as_slice(),
        [Type::Fire, Type::Flying, Type::Grass]
    );
    p.mem_switch.transform_types = Some([Type::Ghost].into_iter().collect());
    assert_eq!(p.types().as_slice(), [Type::Ghost, Type::Grass, Type::Fire]);
    assert_eq!(p.base_types().as_slice(), [Type::Fire, Type::Flying]);
}

#[test]
fn transform_types_used_as_base() {
    let mut p = mon("メタモン");
    p.mem_switch.transform_types = Some([Type::Dragon, Type::Ground].into_iter().collect());
    p.mem_switch.removed_types.push(Type::Ground);
    assert_eq!(p.types().as_slice(), [Type::Dragon]);
}

#[test]
fn weight_rules() {
    let mut p = mon("メタモン"); // 4.0
    p.mem_switch.transform_weight = Some(95.0);
    assert_eq!(p.weight(), 95.0);
    p.ability = AbilityState::new(Ability::LightMetal);
    assert_eq!(p.weight(), 47.5);
    p.item = ItemState::new(Item::FloatStone);
    assert_eq!(p.weight(), 23.7); // int(237.5)/10
    p.item.disabled.insert(DisableReason::Klutz);
    assert_eq!(p.weight(), 47.5);
    p.mem_switch.transform_weight = Some(0.1);
    p.item = ItemState::new(Item::FloatStone);
    assert_eq!(p.weight(), 0.1); // 下限
}

#[test]
fn hp_and_rank() {
    let mut p = mon("ピカチュウ");
    let mx = p.max_hp() as i32;
    assert_eq!(p.modify_hp_raw(-1000), -mx);
    assert!(p.fainted() && !p.alive());
    assert_eq!(p.modify_hp_raw(10), 10);
    assert_eq!(p.hp_fraction(), 10.0 / mx as f64);
    assert_eq!(p.modify_stat(Stat::Atk, 4), 4);
    assert_eq!(p.modify_stat(Stat::Atk, 4), 2);
    assert_eq!(p.rank_modifier(Stat::Atk), 4.0);
    assert_eq!(p.modify_stat(Stat::Spe, -3), -3);
    assert_eq!(p.rank_modifier(Stat::Spe), 0.4);
    assert_eq!(p.modify_stat(Stat::Spe, -10), -3);
}

#[test]
fn critical_rank_and_sub_hp_volatiles() {
    let mut p = mon("ピカチュウ");
    assert_eq!((p.critical_rank(), p.sub_hp()), (0, 0));
    p.set_sub_hp(30);
    p.set_critical_rank(2);
    assert_eq!((p.critical_rank(), p.sub_hp()), (2, 30));
    let ids: Vec<_> = p.volatiles.iter().map(|v| v.id).collect();
    assert_eq!(ids, [Volatile::Substitute, Volatile::CritUp]);
    assert_eq!(p.get_volatile(Volatile::Substitute).unwrap().count, Some(0));
    p.set_sub_hp(0);
    assert!(!p.has_volatile(Volatile::Substitute));
    p.set_critical_rank(0);
    assert!(p.volatiles.is_empty());
}

#[test]
fn effect_resets() {
    let once = Ability::ALL
        .into_iter()
        .find(|a| a.data().has_flag(AbilityFlag::PerBattleOnce))
        .unwrap();
    let mut a = AbilityState::new(once);
    a.count = 3;
    a.disabled.insert(DisableReason::Consumed);
    a.disabled.insert(DisableReason::NeutralizingGas);
    a.reset_on_switch_out();
    assert_eq!(a.count, 0);
    assert_eq!(a.disabled, {
        let mut d = Disabled::default();
        d.insert(DisableReason::Consumed);
        d
    });
    let mut a = AbilityState::new(Ability::Intimidate);
    a.disabled.insert(DisableReason::Consumed);
    a.reset_enable_state();
    assert!(a.enabled());

    let mut it = ItemState::new(Item::SitrusBerry);
    assert!(it.is_berry());
    it.count = 2;
    it.disabled.insert(DisableReason::Consumed);
    it.disabled.insert(DisableReason::MagicRoom);
    it.reset_on_switch_out();
    assert!(it.disabled.contains(DisableReason::Consumed));
    assert!(!it.disabled.contains(DisableReason::MagicRoom));
    assert_eq!(it.count, 0);
    assert!(!it.is_berry()); // 無効時は名前 "" 扱い
    assert!(!ItemState::new(Item::Leftovers).is_berry());

    let mut ai = AilmentState::new(fj_data::Ailment::from_name("ねむり").unwrap(), Some(1));
    ai.tick();
    ai.tick();
    assert_eq!((ai.count, ai.elapsed_turns), (Some(0), 2));
    ai.reset_on_switch_out();
    assert_eq!((ai.count, ai.elapsed_turns), (Some(0), 0));

    let mut v = VolatileState::new(
        Volatile::Substitute,
        &VolatileInit {
            count: Some(1),
            ..Default::default()
        },
    );
    v.tick();
    v.tick();
    assert_eq!(v.count, Some(0));
    assert_eq!(v.bind_damage_ratio, 0.125);
}

#[test]
fn move_slot_and_active_move() {
    let mut s = MoveSlot::new(Move::Thunderbolt);
    let d = Move::Thunderbolt.data();
    assert_eq!((s.pp as u32, s.ty, s.base_power), (d.pp, d.type_, Some(90)));
    s.pp = 1;
    s.ty = Type::Water;
    s.base_power = Some(1);
    s.reset(false);
    assert_eq!((s.pp, s.ty, s.base_power), (1, d.type_, Some(90)));
    s.reset(true);
    assert_eq!(s.pp as u32, d.pp);
    let am = ActiveMove::from_slot(MonRef::new(1, 2), 3, &s);
    assert_eq!(am.slot, Some((MonRef::new(1, 2), 3)));
    assert!(am.is_attack());
    let st = ActiveMove::temp(Move::Struggle, true);
    assert_eq!(st.temp_pp, Move::Struggle.data().pp);
    assert!(st.slot.is_none() && st.is_forced_continuation);
    assert!(!ActiveMove::temp(Move::Splash, false).is_attack());
}

#[test]
fn reset_on_switch_out_restores() {
    let mut b = PokemonBuild::new(sp("メタモン"));
    b.ability = Ability::Imposter;
    b.gender = Gender::None;
    let mut p = Pokemon::new(&b);
    let orig_stats = p.stats;
    p.mem_switch.pre_transform_moves = Some(p.moves.clone());
    p.mem_switch.pre_transform_gender = Some(Gender::None);
    p.set_moves(&[Move::Thunderbolt, Move::Surf]);
    p.gender = Gender::Female;
    p.set_raw_stat(1, 999);
    p.boosts[1] = 3;
    p.ability = AbilityState::new(Ability::Intimidate);
    p.last_move = Some(LastMove {
        id: Move::Surf,
        slot: None,
    });
    p.mem_turn.hits_taken = 2;
    p.mem_battle.ate_berry = true;
    p.ailment = AilmentState::new(fj_data::Ailment::from_name("もうどく").unwrap(), None);
    p.ailment.elapsed_turns = 3;
    p.reset_on_switch_out();
    assert_eq!(p.moves.len(), 1);
    assert_eq!(p.moves[0].id, Move::Splash);
    assert_eq!(p.gender, Gender::None);
    assert_eq!(p.stats, orig_stats);
    assert_eq!(p.boosts, [0; 8]);
    assert_eq!(p.ability.id, Ability::Imposter);
    assert!(p.ability.revealed);
    assert!(p.last_move.is_none());
    assert!(p.mem_switch.pre_transform_moves.is_none());
    assert_eq!(p.mem_turn.hits_taken, 2); // turn スコープは残る
    assert!(p.mem_battle.ate_berry);
    assert_eq!(p.ailment.elapsed_turns, 0);
    // 空の base_ability (観測で隠蔽) は未公開で復元。
    p.base_ability = Ability::None;
    p.reset_on_switch_out();
    assert_eq!(p.ability.id, Ability::None);
    assert!(!p.ability.revealed);
    p.reset_turn_state();
    assert_eq!(p.mem_turn.hits_taken, 0);
    p.mem_switch.acted = true;
    assert!(!p.first_turn());
    p.reset_on_switch_in();
    assert!(p.revealed && p.first_turn());
}

#[test]
fn items_ailments_queries() {
    let mut b = PokemonBuild::new(sp("ピカチュウ"));
    b.item = Item::Leftovers;
    let mut p = Pokemon::new(&b);
    assert!(p.has_item(None, false) && p.has_item(Some(Item::Leftovers), true));
    p.item.disabled.insert(DisableReason::Klutz);
    assert!(p.has_item(None, false) && !p.has_item(None, true));
    assert!(!p.has_item(Some(Item::Leftovers), true));
    let par = fj_data::Ailment::from_name("まひ").unwrap();
    let brn = fj_data::Ailment::from_name("やけど").unwrap();
    assert!(!p.has_ailment(&[par]));
    p.ailment = AilmentState::new(par, None);
    assert!(p.has_ailment(&[brn, par]) && !p.has_ailment(&[brn]));
    assert!(p.has_move(Move::Splash) && !p.has_move(Move::Surf));
    assert!(!p.paradox_boost_active());
}

#[test]
fn tera_and_mega() {
    let mut p = mon("ピカチュウ");
    assert!(p.can_terastallize() && p.active_tera_type().is_none());
    p.terastallize();
    assert!(!p.can_terastallize());
    assert_eq!(p.active_tera_type(), Some(Type::Electric));

    let &(stone, forms) = fj_data::mega::all_mega_stones().first().unwrap();
    let (before, after) = forms[0];
    let mut b = PokemonBuild::new(before);
    b.item = stone;
    let mut m = Pokemon::new(&b);
    m.hp -= 1;
    assert!(m.can_megaevolve() && !m.megaevolved());
    m.megaevolve();
    assert_eq!(m.species, after);
    assert!(m.megaevolved() && !m.can_megaevolve());
    assert_eq!(m.ability.id, after.data().abilities[0]);
    assert_eq!(m.base_ability, m.ability.id);
    assert_eq!(m.hp, m.max_hp() - 1); // keep_absolute
    let base: Vec<u16> = after.data().base.iter().map(|&x| x as u16).collect();
    assert_eq!(m.base.as_slice(), base.as_slice());
    // set_form は特性を変えない。
    let ab = m.ability.id;
    m.set_form(before, HpPolicy::Reset);
    assert_eq!((m.species, m.ability.id, m.hp), (before, ab, m.max_hp()));
}

fn team(names: &[&str]) -> ArrayVec<Pokemon, 6> {
    names.iter().map(|n| mon(n)).collect()
}

#[test]
fn player_state() {
    let mut s = PlayerState::new(team(&["ピカチュウ", "リザードン", "カメックス"]));
    assert!(s
        .team
        .iter()
        .all(|m| !m.ability.revealed && !m.item.revealed && m.moves.iter().all(|x| !x.revealed)));
    s.reveal_sheet();
    assert!(s.team.iter().all(|m| m.ability.revealed && m.item.revealed));
    s.selected = [2, 0].into_iter().collect();
    s.active = Some(2);
    assert_eq!(s.bench().as_slice(), [0]);
    s.has_switched = true;
    s.last_move_succeeded = Some(true);
    s.team[2].mem_turn.hits_taken = 1;
    s.reset_turn_state();
    assert!(!s.has_switched && s.last_move_succeeded.is_none());
    assert_eq!(s.team[2].mem_turn.hits_taken, 0);
    let (m0, m2) = (s.team[0].max_hp() as f64, s.team[2].max_hp() as f64);
    s.team[0].hp = 0;
    s.team[2].hp = 10;
    assert_eq!(s.tod_score(1.0), 1.0 + 10.0 / (m0 + m2));
    assert_eq!(s.tod_score(0.5), 1.0 + 0.5 * 10.0 / (m0 + m2));
}

fn battle(seed: u32, opt: BattleOption) -> Battle {
    Battle::new([team(&["ピカチュウ"]), team(&["リザードン"])], seed, 1, opt)
}

#[test]
fn battle_new_defaults() {
    let mut b = battle(42, BattleOption::default());
    assert_eq!(
        (b.turn, b.phase, b.winner, b.echoed_voice_power),
        (-1, Phase::None, None, 40)
    );
    assert!(b.opt.mega_evolution && b.opt.terastal && !b.opt.open_sheet);
    assert!(!b.mon(MonRef::new(0, 0)).ability.revealed);
    let mut r = crate::rng::Random::new(42);
    assert_eq!(b.rng().random(), r.random());
    let mut d = crate::rng::Random::new(crate::pyhash::decision_seed(42) as u64);
    assert_eq!(b.decision_rng().random(), d.random());
    let open = battle(
        1,
        BattleOption {
            open_sheet: true,
            ..Default::default()
        },
    );
    assert!(open.mon(MonRef::new(1, 0)).ability.revealed);
}

#[test]
fn copy_and_branch_seeds() {
    let mut b = battle(12345, BattleOption::default());
    b.rng().random();
    b.late_field_activation = true;
    b.log.entries = Some(Vec::new());
    b.log.seq = 7;
    // reseed=false: 状態ごと複製、カウント不変。
    let mut c = b.copy(false);
    assert_eq!(c.rng().random(), b.rng().random());
    assert_eq!((c.seed, c.reseed_count, b.reseed_count), (12345, 0, 0));
    assert!(!c.late_field_activation && b.late_field_activation);
    assert_eq!(c.log.seq, 7);
    // reseed=true / branch: 親のカウントを先に +1、子は +1 前の値。
    let mut c1 = b.copy(true);
    let mut c2 = b.branch();
    let c3 = b.branch();
    assert_eq!(b.reseed_count, 3);
    assert_eq!(
        (c1.reseed_count, c2.reseed_count, c3.reseed_count),
        (0, 1, 2)
    );
    assert_eq!(c1.seed, reseed(12345, 1));
    assert_eq!(c2.seed, reseed(12345, 2));
    assert_eq!(c3.seed, reseed(12345, 3));
    let mut r = crate::rng::Random::new(reseed(12345, 1) as u64);
    assert_eq!(c1.rng().random(), r.random());
    let mut d = crate::rng::Random::new(crate::pyhash::decision_seed(c2.seed) as u64);
    assert_eq!(c2.decision_rng().random(), d.random());
    // copy はログ引継ぎ、branch は空ログ (有効状態は維持)。
    assert_eq!(c1.log.seq, 7);
    assert_eq!(
        (c2.log.seq, c2.log.entries.as_ref().map(Vec::len)),
        (0, Some(0))
    );
    assert_eq!(b.log.seq, 7);
    // 子からの分岐は子の seed / カウントから派生。
    let g = c2.branch();
    assert_eq!(
        (g.seed, g.reseed_count, c2.reseed_count),
        (reseed(c2.seed, 2), 1, 2)
    );
}

#[test]
fn find_move_slot_falls_back_to_pre_transform_moves() {
    // jpoke `find_move`: 現在の技に無ければへんしん前の技 (PP 消費後にへんしんした場合のうらみ等)
    let mut p = Pokemon::new(&PokemonBuild::new(sp("メタモン")));
    p.set_moves(&[Move::Transform]);
    p.mem_switch.pre_transform_moves = Some(p.moves.clone());
    p.set_moves(&[Move::Thunderbolt, Move::Surf]);
    assert_eq!(p.find_move(Move::Transform), None); // get_move
    assert_eq!(p.find_move_slot(Move::Surf), Some((1, false)));
    assert_eq!(p.find_move_slot(Move::Transform), Some((0, true)));
    p.move_slot_mut((0, true)).pp = 3;
    assert_eq!(p.mem_switch.pre_transform_moves.as_ref().unwrap()[0].pp, 3);
    assert_eq!(p.find_move_slot(Move::Splash), None);
}
