//! `handlers/move_status.py`: 先頭が「ha」行の関数。

use crate::handlers::move_status::common::{_blocked_by_bouon, _blocked_by_ougon_no_karada};
#[allow(unused_imports)]
use crate::handlers::prelude::*;
use crate::state::{BatonData, Interrupt};

/// MOVE_FAILED (`FailureLogPayload(move=ctx.move.name, display_reason=reason)`) を `src` に出す。
fn log_fail(b: &mut Battle, c: &AttackCtx, src: MonRef, reason: &'static str) {
    let p = Payload::Failure {
        mv: Some(c.mv.id),
        reason: ReasonStr::Static(reason),
    };
    b.log(LogSrc::Mon(src), LogCode::MoveFailed, p);
}

/// attacker に MOVE_FAILED を出して `HR(False, stop)`。
fn fail(b: &mut Battle, c: &AttackCtx, reason: &'static str) -> HR<bool> {
    log_fail(b, c, c.attacker, reason);
    HR::stop(false)
}

fn def(c: &AttackCtx) -> MonRef {
    c.defender.expect("defender が無い")
}

/// STAT_CHANGED (`StatChangePayload(stats, display_reason)`) を出す。
fn log_stat_changed(b: &mut Battle, mon: MonRef, stats: StatDelta, reason: &'static str) {
    let p = Payload::StatChange {
        stats,
        source: None,
        reason: ReasonStr::Static(reason),
    };
    b.log(LogSrc::Mon(mon), LogCode::StatChanged, p);
}

/// `_BATON_PASS_VOLATILES` (`handlers/move_status.py:53`)。
const _BATON_PASS_VOLATILES: [Volatile; 11] = [
    Volatile::Substitute,
    Volatile::Confusion,
    Volatile::CritUp,
    Volatile::LeechSeed,
    Volatile::Curse,
    Volatile::PerishSong,
    Volatile::Ingrain,
    Volatile::NoAbility,
    Volatile::AquaRing,
    Volatile::HealBlock,
    Volatile::MagnetRise,
];

/// `はいすいのじん_apply` (`:2338`): 全能力 +1、上げられなければ値 False (stop しない)。
pub fn はいすいのじん_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    let all = [
        (Stat::Atk, 1),
        (Stat::Def, 1),
        (Stat::Spa, 1),
        (Stat::Spd, 1),
        (Stat::Spe, 1),
    ];
    let result = b.modify_stats(mon, &all, Some(mon), StatReason::None);
    if result.is_empty() {
        return HR::cont(PyVal::Bool(false));
    }
    if !b.mon(mon).has_volatile(Volatile::Trapped) {
        let init = VolatileInit {
            source: Some(mon),
            move_name: Some(Move::NoRetreat),
            ..Default::default()
        };
        b.apply_volatile(mon, Volatile::Trapped, init);
    }
    HR::cont(v)
}

/// `はいすいのじん_can_apply` (`:2357`, ON_TRY_MOVE_1)。
pub fn はいすいのじん_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let st = b.mon(c.attacker).get_volatile(Volatile::Trapped);
    if st.is_some_and(|s| s.move_name == Some(Move::NoRetreat)) {
        return fail(b, c, "はいすいのじん_すでに状態変化");
    }
    HR::cont(v)
}

/// `はねやすめ_heal_and_remove_flying` (`:2374`)。
pub fn はねやすめ_heal_and_remove_flying(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let mon = c.attacker;
    let m = b.mon(mon);
    if m.hp == m.max_hp() {
        return HR::stop(PyVal::Bool(false));
    }
    b.modify_hp(mon, HpDelta::Ratio(0.5), None, HpReason::None);
    if b.mon(mon).active_tera_type().is_some() {
        return HR::cont(v);
    }
    if b.mon(mon).has_type(Type::Flying) {
        b.apply_volatile(mon, Volatile::Roost, VolatileInit::default());
    }
    HR::cont(v)
}

/// `ハバネロエキス_apply` (`:2394`)。
pub fn ハバネロエキス_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Atk, 2), (Stat::Def, -2)], 1.0)
}

/// `はらだいこ_apply` (`:2404`): こうげき +6 まで → HP 1/2 消費 (self_cost)。
pub fn はらだいこ_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    let delta = 6 - b.mon(mon).boosts[Stat::Atk as usize];
    b.modify_stats(mon, &[(Stat::Atk, delta)], Some(mon), StatReason::None);
    b.modify_hp(mon, HpDelta::Ratio(-0.5), Some(mon), HpReason::SelfCost);
    HR::cont(v)
}

/// `はらだいこ_can_apply` (`:2416`)。
pub fn はらだいこ_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let m = b.mon(c.attacker);
    if m.boosts[Stat::Atk as usize] >= 6 || m.hp <= m.max_hp() / 2 {
        return fail(b, c, "はらだいこ");
    }
    HR::cont(v)
}

/// `ハロウィン_apply` (`:2428`)。
pub fn ハロウィン_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(
        b,
        c,
        v,
        Volatile::TrickOrTreat,
        VolatileInit::default(),
        1.0,
    )
}

/// `ハロウィン_can_apply` (`:2433`)。
pub fn ハロウィン_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let d = b.mon(def(c));
    if d.has_type(Type::Ghost) || d.is_terastallized {
        return fail(b, c, "ハロウィン");
    }
    HR::cont(v)
}

/// `ハートスワップ_swap_ranks` (`:2445`): 全ランクを入れ替え、差分を両者にログ。
pub fn ハートスワップ_swap_ranks(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let (a, d) = (c.attacker, def(c));
    let ab = b.mon(a).boosts;
    let db = b.mon(d).boosts;
    let mut a_changed = StatDelta::new();
    let mut d_changed = StatDelta::new();
    for s in Stat::ALL {
        let (x, y) = (ab[s as usize], db[s as usize]);
        if x != y {
            a_changed.push((s, y - x));
            d_changed.push((s, x - y));
        }
    }
    b.mon_mut(a).boosts = db;
    b.mon_mut(d).boosts = ab;
    if !a_changed.is_empty() {
        log_stat_changed(b, a, a_changed, "ハートスワップ");
    }
    if !d_changed.is_empty() {
        log_stat_changed(b, d, d_changed, "ハートスワップ");
    }
    HR::cont(v)
}

/// `バトンタッチ_apply` (`:2476`): ランク・引き継ぎ揮発状態を保存してピボット交代。
pub fn バトンタッチ_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    let seat = mon.seat();
    let m = b.mon(mon);
    let mut data = BatonData {
        boosts: Some(m.boosts),
        volatiles: Default::default(),
    };
    for st in m.volatiles.iter() {
        if !_BATON_PASS_VOLATILES.contains(&st.id) {
            continue;
        }
        let mut init = VolatileInit {
            count: st.count,
            ..Default::default()
        };
        if st.id == Volatile::Substitute {
            init.hp = st.hp;
        }
        data.volatiles.push((st.id, init));
    }
    let s = b.state_mut(seat);
    s.baton_pass = Some(data);
    s.interrupt = Interrupt::Pivot;
    HR::cont(v)
}

/// `バトンタッチ_check` (`:2511`): 控えに生存個体がいなければ失敗。
pub fn バトンタッチ_check(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let st = b.state(c.attacker.seat());
    if !st.bench().iter().any(|&i| st.team[i as usize].alive()) {
        return fail(b, c, "バトンタッチ_交代不可");
    }
    HR::cont(v)
}

/// `パワーシェア_equalize_stats` (`:2529`): A/C の実数値を平均 (切り捨て)。
pub fn パワーシェア_equalize_stats(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let (a, d) = (c.attacker, def(c));
    for idx in [1usize, 3] {
        let avg =
            ((b.mon(a).get_raw_stat(idx) as u32 + b.mon(d).get_raw_stat(idx) as u32) / 2) as u16;
        b.mon_mut(a).set_raw_stat(idx, avg);
        b.mon_mut(d).set_raw_stat(idx, avg);
    }
    HR::cont(v)
}

/// `パワースワップ_swap_ranks` (`:2544`): A/C のランクを入れ替え (ログなし)。
pub fn パワースワップ_swap_ranks(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let (a, d) = (c.attacker, def(c));
    for s in [Stat::Atk, Stat::Spa] {
        let i = s as usize;
        let x = b.mon(a).boosts[i];
        let y = b.mon(d).boosts[i];
        b.mon_mut(a).boosts[i] = y;
        b.mon_mut(d).boosts[i] = x;
    }
    HR::cont(v)
}

/// `パワートリック_swap_stats` (`:2556`): 自分の A/B 実数値を入れ替え。
pub fn パワートリック_swap_stats(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let m = b.mon_mut(c.attacker);
    let (x, y) = (m.get_raw_stat(1), m.get_raw_stat(2));
    m.set_raw_stat(1, y);
    m.set_raw_stat(2, x);
    HR::cont(v)
}

/// `ひかりのかべ_set_side_field` (`:2570`)。
pub fn ひかりのかべ_set_side_field(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let att = c.attacker;
    if !b.apply_side(att.seat(), SideField::LightScreen, 5, Some(att)) {
        return HR::stop(PyVal::Bool(false));
    }
    HR::cont(v)
}

/// `ひっくりかえす_invert_ranks` (`:2578`)。
pub fn ひっくりかえす_invert_ranks(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let d = def(c);
    let boosts = b.mon(d).boosts;
    if boosts.iter().all(|&x| x == 0) {
        log_fail(b, c, c.attacker, "能力ランクに変化がない");
        return HR::stop(PyVal::Bool(false));
    }
    let changed: StatDelta = Stat::ALL
        .iter()
        .filter(|s| boosts[**s as usize] != 0)
        .map(|&s| (s, -2 * boosts[s as usize]))
        .collect();
    for x in b.mon_mut(d).boosts.iter_mut() {
        *x = -*x;
    }
    log_stat_changed(b, d, changed, "ひっくりかえす");
    HR::cont(v)
}

/// `ビルドアップ_boost_attacker_atk_def` (`:2600`)。
pub fn ビルドアップ_boost_attacker_atk_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Atk, 1), (Stat::Def, 1)], 1.0)
}

/// `ファストガード_apply` (`:2604`)。
pub fn ファストガード_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_attacker(b, c, v, Volatile::QuickGuard, VolatileInit::default(), 1.0)
}

/// `ふういん_apply` (`:2608`)。
pub fn ふういん_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_attacker(b, c, v, Volatile::Imprison, VolatileInit::default(), 1.0)
}

/// `フェアリーロック_activate_global_field` (`:2612`): count=2。
pub fn フェアリーロック_activate_global_field(
    b: &mut Battle,
    _c: &mut AttackCtx,
    _v: PyVal,
) -> HR<PyVal> {
    HR::cont(PyVal::Bool(b.activate_global(GlobalField::FairyLock, 2)))
}

/// `フェザーダンス_lower_defender_atk` (`:2623`)。
pub fn フェザーダンス_lower_defender_atk(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Atk, -2)], 1.0)
}

/// `ふしょくガス_remove_item` (`:2627`): track_loss=False。
pub fn ふしょくガス_remove_item(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    b.remove_item(def(c), Some(c.attacker), false);
    HR::cont(v)
}

/// `フラフラダンス_apply` (`:2637`): [R] randint(2,5)。
pub fn フラフラダンス_apply(b: &mut Battle, c: &mut AttackCtx, _v: PyVal) -> HR<PyVal> {
    HR::cont(PyVal::Bool(b.apply_confusion(c.defender, Some(c.attacker))))
}

/// `フラワーヒール_heal_defender` (`:2644`)。
pub fn フラワーヒール_heal_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let mon = def(c);
    let m = b.mon(mon);
    let max = m.max_hp() as i64;
    if m.hp as i64 == max {
        return HR::stop(PyVal::Bool(false));
    }
    let heal = if b.terrain() == Terrain::GrassyTerrain {
        round_half_down(max as f64 * 2732.0 / 4096.0)
    } else {
        (max + 1) / 2
    };
    b.modify_hp(mon, HpDelta::Value(heal as i32), None, HpReason::None);
    HR::cont(v)
}

/// `ふるいたてる_boost_attacker_atk_spa` (`:2661`)。
pub fn ふるいたてる_boost_attacker_atk_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Atk, 1), (Stat::Spa, 1)], 1.0)
}

/// `ブレイブチャージ_apply` (`:2666`): C/D +1 と状態異常回復。失敗しない。
pub fn ブレイブチャージ_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    modify_attacker_stats(b, c, v.clone(), &[(Stat::Spa, 1), (Stat::Spd, 1)], 1.0);
    b.remove_ailment(c.attacker);
    HR::cont(v)
}

/// `へびにらみ_apply_ailment_to_defender` (`:2676`)。
pub fn へびにらみ_apply_ailment_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 1.0)
}

/// `へんしん_apply` (`:2680`)。
pub fn へんしん_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    b.transform(c.attacker, def(c));
    HR::cont(v)
}

/// `へんしん_can_apply` (`:2687`)。
pub fn へんしん_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let a = b.mon(c.attacker);
    let d = b.mon(def(c));
    let name = d.name().name();
    let special = name.starts_with("オーガポン") || name.starts_with("テラパゴス");
    if a.has_volatile(Volatile::Transform)
        || d.has_volatile(Volatile::Substitute)
        || d.has_volatile(Volatile::Transform)
        || ((a.is_terastallized || d.is_terastallized) && special)
        || a.active_tera_type() == Some(Type::Stellar)
    {
        return fail(b, c, "へんしん");
    }
    HR::cont(v)
}

/// `ほおばる_check_defense_max` (`:2717`, ON_TRY_MOVE_2): あまのじゃくは -6 で失敗。
pub fn ほおばる_check_defense_max(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let m = b.mon(c.attacker);
    let d = m.boosts[Stat::Def as usize];
    let maxed = if m.ability.name() == Ability::Contrary {
        d <= -6
    } else {
        d >= 6
    };
    if maxed {
        return fail(b, c, "ほおばる_ぼうぎょ最大");
    }
    HR::cont(v)
}

/// `ほおばる_check_has_berry` (`:2740`, ON_TRY_MOVE_1)。
pub fn ほおばる_check_has_berry(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if !b.mon(c.attacker).item.is_berry() {
        return fail(b, c, "ほおばる_きのみなし");
    }
    HR::cont(v)
}

/// `ほおばる_consume_berry_and_boost` (`:2750`): きのみを強制発動 → ぼうぎょ +2。
pub fn ほおばる_consume_berry_and_boost(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    b.force_trigger_berry(c.attacker, true);
    modify_attacker_stats(b, c, v, &[(Stat::Def, 2)], 1.0)
}

/// `ほたるび_boost_attacker_spa` (`:2762`)。
pub fn ほたるび_boost_attacker_spa(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spa, 3)], 1.0)
}

/// `ほろびのうた_apply` (`:2767`): 場の全員に count=3 (使用者以外は おうごんのからだ/ぼうおん で防ぐ)。
pub fn ほろびのうた_apply(b: &mut Battle, c: &mut AttackCtx, _v: PyVal) -> HR<PyVal> {
    let mut triggered = false;
    for mon in b.actives() {
        if mon != c.attacker && (_blocked_by_ougon_no_karada(b, mon) || _blocked_by_bouon(b, mon)) {
            continue;
        }
        let init = VolatileInit {
            count: Some(3),
            source: Some(c.attacker),
            ..Default::default()
        };
        if b.apply_volatile(mon, Volatile::PerishSong, init) {
            triggered = true;
        }
    }
    HR::cont(PyVal::Bool(triggered))
}

/// `ほろびのうた_can_apply` (`:2792`)。
pub fn ほろびのうた_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if b.actives()
        .iter()
        .all(|&m| b.mon(m).has_volatile(Volatile::PerishSong))
    {
        return fail(b, c, "ほろびのうた_すでに状態");
    }
    HR::cont(v)
}

/// `ぼうぎょしれい_boost_attacker_def_spd` (`:2804`)。
pub fn ぼうぎょしれい_boost_attacker_def_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Def, 1), (Stat::Spd, 1)], 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;
    use crate::state::PokemonBuild;

    #[test]
    fn belly_drum_maxes_atk_and_costs_half() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::BellyDrum);
        let me = c.attacker;
        let max = b.mon(me).max_hp();
        assert_eq!(はらだいこ_can_apply(&mut b, &mut c, true), HR::cont(true));
        はらだいこ_apply(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.mon(me).boosts[Stat::Atk as usize], 6);
        assert_eq!(b.mon(me).hp, max - max / 2);
        assert_eq!(はらだいこ_can_apply(&mut b, &mut c, true), HR::stop(false));
    }

    #[test]
    fn no_retreat_boosts_and_traps_once() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::NoRetreat);
        let me = c.attacker;
        assert_eq!(
            はいすいのじん_can_apply(&mut b, &mut c, true),
            HR::cont(true)
        );
        let r = はいすいのじん_apply(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(r.value, PyVal::Bool(true));
        assert!(Stat::ALL[1..6]
            .iter()
            .all(|s| b.mon(me).boosts[*s as usize] == 1));
        let st = b.mon(me).get_volatile(Volatile::Trapped).unwrap();
        assert_eq!(st.move_name, Some(Move::NoRetreat));
        assert_eq!(
            はいすいのじん_can_apply(&mut b, &mut c, true),
            HR::stop(false)
        );
        // 全能力 +6 → 値 False (stop しない)
        b.mon_mut(me).boosts = [0, 6, 6, 6, 6, 6, 0, 0];
        let r = はいすいのじん_apply(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(r, HR::cont(PyVal::Bool(false)));
    }

    #[test]
    fn roost_removes_flying_only_when_flying() {
        let mut b = battle1(Species::Pidgeot, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Roost);
        let me = c.attacker;
        let r = はねやすめ_heal_and_remove_flying(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(r, HR::stop(PyVal::Bool(false)));
        b.mon_mut(me).hp = 1;
        はねやすめ_heal_and_remove_flying(&mut b, &mut c, PyVal::Bool(true));
        assert!(b.mon(me).has_volatile(Volatile::Roost));
        assert_eq!(b.mon(me).hp, 1 + b.mon(me).max_hp() / 2);
    }

    #[test]
    fn heart_swap_and_topsy_turvy_log_changes() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::TopsyTurvy);
        let (a, d) = (c.attacker, c.defender.unwrap());
        let r = ひっくりかえす_invert_ranks(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(r, HR::stop(PyVal::Bool(false)));
        b.mon_mut(d).boosts[Stat::Atk as usize] = 2;
        b.mon_mut(d).boosts[Stat::Spe as usize] = -1;
        ひっくりかえす_invert_ranks(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.mon(d).boosts[Stat::Atk as usize], -2);
        assert_eq!(b.mon(d).boosts[Stat::Spe as usize], 1);
        let last = b.event_logs(None).last().unwrap().code;
        assert_eq!(last, LogCode::StatChanged);
        ハートスワップ_swap_ranks(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.mon(a).boosts[Stat::Atk as usize], -2);
        assert_eq!(b.mon(d).boosts[Stat::Atk as usize], 0);
    }

    #[test]
    fn power_moves_swap_values() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::PowerTrick);
        let (a, d) = (c.attacker, c.defender.unwrap());
        let (atk, df) = (b.mon(a).get_raw_stat(1), b.mon(a).get_raw_stat(2));
        パワートリック_swap_stats(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(
            (b.mon(a).get_raw_stat(1), b.mon(a).get_raw_stat(2)),
            (df, atk)
        );
        let s = (b.mon(a).get_raw_stat(3) + b.mon(d).get_raw_stat(3)) / 2;
        パワーシェア_equalize_stats(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.mon(a).get_raw_stat(3), s);
        assert_eq!(b.mon(d).get_raw_stat(3), s);
        b.mon_mut(a).boosts[Stat::Spa as usize] = 3;
        パワースワップ_swap_ranks(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.mon(d).boosts[Stat::Spa as usize], 3);
        assert_eq!(b.mon(a).boosts[Stat::Spa as usize], 0);
    }

    #[test]
    fn baton_pass_saves_boosts_and_volatiles() {
        let mut b = battle3(&[Species::Snorlax, Species::Eevee], &[Species::Magikarp]);
        let mut c = attack_ctx(&b, 0, Move::BatonPass);
        let me = c.attacker;
        assert_eq!(バトンタッチ_check(&mut b, &mut c, true), HR::cont(true));
        b.mon_mut(me).boosts[Stat::Atk as usize] = 2;
        let init = VolatileInit {
            hp: 30,
            ..Default::default()
        };
        b.apply_volatile(me, Volatile::Substitute, init);
        b.apply_volatile(me, Volatile::Roost, VolatileInit::default());
        バトンタッチ_apply(&mut b, &mut c, PyVal::Bool(true));
        let st = b.state(0);
        assert_eq!(st.interrupt, Interrupt::Pivot);
        let data = st.baton_pass.as_ref().unwrap();
        assert_eq!(data.boosts.unwrap()[Stat::Atk as usize], 2);
        assert_eq!(data.volatiles.len(), 1);
        assert_eq!(data.volatiles[0].0, Volatile::Substitute);
        assert_eq!(data.volatiles[0].1.hp, 30);
        // 控えが倒れていれば失敗
        b.states[0].team[1].hp = 0;
        assert_eq!(バトンタッチ_check(&mut b, &mut c, true), HR::stop(false));
    }

    #[test]
    fn perish_song_blocked_by_soundproof_foe() {
        let mut p = PokemonBuild::new(Species::Magikarp);
        p.ability = Ability::Soundproof;
        let mut b = battle_with(PokemonBuild::new(Species::Snorlax), p);
        let mut c = attack_ctx(&b, 0, Move::PerishSong);
        assert_eq!(ほろびのうた_can_apply(&mut b, &mut c, true), HR::cont(true));
        let r = ほろびのうた_apply(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(r.value, PyVal::Bool(true));
        let me = c.attacker;
        assert_eq!(
            b.mon(me).get_volatile(Volatile::PerishSong).unwrap().count,
            Some(3)
        );
        assert!(!b.mon(foe_of(&b, 0)).has_volatile(Volatile::PerishSong));
    }

    #[test]
    fn floral_healing_rounds_up() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::FloralHealing);
        let d = c.defender.unwrap();
        b.mon_mut(d).hp = 1;
        フラワーヒール_heal_defender(&mut b, &mut c, PyVal::Bool(true));
        let max = b.mon(d).max_hp();
        assert_eq!(b.mon(d).hp, (1 + max.div_ceil(2)).min(max));
    }

    #[test]
    fn stuff_cheeks_checks() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::StuffCheeks);
        assert_eq!(
            ほおばる_check_has_berry(&mut b, &mut c, true),
            HR::stop(false)
        );
        b.mon_mut(c.attacker).boosts[Stat::Def as usize] = 6;
        assert_eq!(
            ほおばる_check_defense_max(&mut b, &mut c, true),
            HR::stop(false)
        );
    }

    #[test]
    fn transform_fails_on_substitute() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Transform);
        let d = c.defender.unwrap();
        assert_eq!(へんしん_can_apply(&mut b, &mut c, true), HR::cont(true));
        へんしん_apply(&mut b, &mut c, PyVal::Bool(true));
        assert!(b.mon(c.attacker).has_volatile(Volatile::Transform));
        assert_eq!(へんしん_can_apply(&mut b, &mut c, true), HR::stop(false));
        let _ = d;
    }
}
