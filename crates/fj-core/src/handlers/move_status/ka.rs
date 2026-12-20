//! `handlers/move_status.py`: 先頭が「ka」行の関数。

use crate::handlers::prelude::*;

/// 失敗ログ (MOVE_FAILED, display_reason) を出して `HandlerReturn(value=False, stop_event=True)`。
fn fail(b: &mut Battle, c: &AttackCtx, reason: &'static str) -> HR<bool> {
    let payload = Payload::Failure {
        mv: Some(c.mv.id),
        reason: ReasonStr::Static(reason),
    };
    b.log(LogSrc::Mon(c.attacker), LogCode::MoveFailed, payload);
    HR::stop(false)
}

fn def(c: &AttackCtx) -> MonRef {
    c.defender.expect("defender が無い")
}

/// `かいでんぱ_lower_defender_spa` (`handlers/move_status.py:652`)。
pub fn かいでんぱ_lower_defender_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spa, -2)], 1.0)
}

/// `かいふくふうじ_apply` (`:657`): 5 ターン。
pub fn かいふくふうじ_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let init = VolatileInit {
        count: Some(5),
        ..Default::default()
    };
    apply_volatile_to_defender(b, c, v, Volatile::HealBlock, init, 1.0)
}

/// `かえんのまもり_apply` (`:662`)。
pub fn かえんのまもり_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_attacker(
        b,
        c,
        v,
        Volatile::BurningBulwark,
        VolatileInit::default(),
        1.0,
    )
}

/// `かえんのまもり_check` (`:666`, ON_TRY_MOVE_2): 後攻なら失敗。
pub fn かえんのまもり_check(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if b.is_second_actor(c.attacker.seat()) == Some(true) {
        return fail(b, c, "かえんのまもり_最終行動");
    }
    HR::cont(v)
}

/// `かげぶんしん_boost_attacker_evasion` (`:686`)。
pub fn かげぶんしん_boost_attacker_evasion(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Evasion, 1)], 1.0)
}

/// `かたくなる_boost_attacker_def` (`:691`)。
pub fn かたくなる_boost_attacker_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Def, 1)], 1.0)
}

/// `かなしばり_apply` (`:696`): 最後に PP を消費した技を 4 ターン封じる。
pub fn かなしばり_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let init = VolatileInit {
        count: Some(4),
        move_name: b.mon(def(c)).pp_consumed_move,
        ..Default::default()
    };
    apply_volatile_to_defender(b, c, v, Volatile::Disable, init, 1.0)
}

/// `かなしばり_can_apply` (`:708`)。
pub fn かなしばり_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let m = b.mon(def(c)).pp_consumed_move;
    if m.is_none_or(|m| m == Move::Struggle) {
        return fail(b, c, "かなしばり");
    }
    HR::cont(v)
}

/// `からにこもる_boost_attacker_def` (`:727`)。
pub fn からにこもる_boost_attacker_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Def, 1)], 1.0)
}

/// `からをやぶる_modify_attacker_stats` (`:731`)。
pub fn からをやぶる_modify_attacker_stats(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let s = [
        (Stat::Def, -1),
        (Stat::Spd, -1),
        (Stat::Atk, 2),
        (Stat::Spa, 2),
        (Stat::Spe, 2),
    ];
    modify_attacker_stats(b, c, v, &s, 1.0)
}

/// `ガードシェア_equalize_stats` (`:735`): ぼうぎょ・とくぼうの実数値を平均化 (切り捨て)。
pub fn ガードシェア_equalize_stats(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let (a, d) = (c.attacker, def(c));
    for idx in [2usize, 4] {
        let avg = (b.mon(a).get_raw_stat(idx) as u32 + b.mon(d).get_raw_stat(idx) as u32) / 2;
        b.mon_mut(a).set_raw_stat(idx, avg as u16);
        b.mon_mut(d).set_raw_stat(idx, avg as u16);
    }
    HR::cont(v)
}

/// `ガードスワップ_swap_ranks` (`:750`)。
pub fn ガードスワップ_swap_ranks(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let (a, d) = (c.attacker, def(c));
    for s in [Stat::Def, Stat::Spd] {
        let (ra, rd) = (b.mon(a).boosts[s.idx()], b.mon(d).boosts[s.idx()]);
        b.mon_mut(a).boosts[s.idx()] = rd;
        b.mon_mut(d).boosts[s.idx()] = ra;
    }
    HR::cont(v)
}

/// `きあいだめ_apply` (`:762`): きゅうしょアップ (count=2)。
pub fn きあいだめ_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let init = VolatileInit {
        count: Some(2),
        ..Default::default()
    };
    apply_volatile_to_attacker(b, c, v, Volatile::CritUp, init, 1.0)
}

/// `キノコのほうし_apply_ailment_to_defender` (`:767`)。
pub fn キノコのほうし_apply_ailment_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Sleep, None, 1.0)
}

/// `きりばらい_defog` (`:771`): 回避率 -1 (みがわりで防がれる) → 相手側の壁 → 両側の設置技 → 地形。
pub fn きりばらい_defog(b: &mut Battle, c: &mut AttackCtx, _v: PyVal) -> HR<PyVal> {
    let mut changed = false;
    let d = def(c);
    if !b.check_substitute_blocks_effect(c)
        && !b
            .modify_stats(
                d,
                &[(Stat::Evasion, -1)],
                Some(c.attacker),
                StatReason::None,
            )
            .is_empty()
    {
        changed = true;
    }
    const WALLS: [SideField; 5] = [
        SideField::LightScreen,
        SideField::Reflect,
        SideField::AuroraVeil,
        SideField::Safeguard,
        SideField::Mist,
    ];
    for w in WALLS {
        if b.deactivate_side(d.seat(), w) {
            changed = true;
        }
    }
    const TRAPS: [SideField; 4] = [
        SideField::Spikes,
        SideField::ToxicSpikes,
        SideField::StealthRock,
        SideField::StickyWeb,
    ];
    for seat in 0..2 {
        for t in TRAPS {
            if b.deactivate_side(seat, t) {
                changed = true;
            }
        }
    }
    if b.remove_terrain() {
        changed = true;
    }
    HR::cont(PyVal::Bool(changed))
}

/// `キングシールド_apply` (`:816`)。
pub fn キングシールド_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_attacker(b, c, v, Volatile::KingsShield, VolatileInit::default(), 1.0)
}

/// `きんぞくおん_lower_defender_spd` (`:820`)。
pub fn きんぞくおん_lower_defender_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spd, -2)], 1.0)
}

/// `ギアチェンジ_boost_attacker_atk_spe` (`:824`)。
pub fn ギアチェンジ_boost_attacker_atk_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Atk, 1), (Stat::Spe, 2)], 1.0)
}

/// `くすぐる_lower_defender_atk_def` (`:829`)。
pub fn くすぐる_lower_defender_atk_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Atk, -1), (Stat::Def, -1)], 1.0)
}

/// `くろいきり_reset_all_ranks` (`:834`): 場の全員のランクを直接 0 に (ON_BEFORE_MODIFY_STAT を通らない)。
pub fn くろいきり_reset_all_ranks(b: &mut Battle, _c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    for mon in b.actives() {
        let mut changed = StatDelta::new();
        for s in Stat::ALL {
            let x = b.mon(mon).boosts[s.idx()];
            if x != 0 {
                changed.push((s, -x));
            }
        }
        if !changed.is_empty() {
            for &(s, _) in &changed {
                b.mon_mut(mon).boosts[s.idx()] = 0;
            }
            let payload = Payload::StatChange {
                stats: changed,
                source: None,
                reason: ReasonStr::Static("くろいきり"),
            };
            b.log(LogSrc::Mon(mon), LogCode::StatChanged, payload);
        }
    }
    HR::cont(v)
}

/// `くろいまなざし_apply` (`:853`)。
pub fn くろいまなざし_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Trapped, VolatileInit::default(), 1.0)
}

/// `グラスフィールド_activate_terrain` (`:858`)。
pub fn グラスフィールド_activate_terrain(
    b: &mut Battle,
    _c: &mut AttackCtx,
    _v: PyVal,
) -> HR<PyVal> {
    HR::cont(PyVal::Bool(b.apply_terrain(
        Terrain::GrassyTerrain,
        5,
        None,
    )))
}

/// `こうそくいどう_boost_attacker_spe` (`:863`)。
pub fn こうそくいどう_boost_attacker_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spe, 2)], 1.0)
}

/// `コスモパワー_boost_attacker_def_spd` (`:867`)。
pub fn コスモパワー_boost_attacker_def_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Def, 1), (Stat::Spd, 1)], 1.0)
}

/// `コットンガード_boost_attacker_def` (`:871`)。
pub fn コットンガード_boost_attacker_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Def, 3)], 1.0)
}

/// `こらえる_apply` (`:875`)。
pub fn こらえる_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_attacker(b, c, v, Volatile::Endure, VolatileInit::default(), 1.0)
}

/// `こわいかお_lower_defender_spe` (`:880`)。
pub fn こわいかお_lower_defender_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spe, -2)], 1.0)
}

/// `_COURT_CHANGE_TARGET_FIELDS` (`:893`)。
const _COURT_CHANGE_TARGET_FIELDS: [SideField; 10] = [
    SideField::Reflect,
    SideField::LightScreen,
    SideField::AuroraVeil,
    SideField::Spikes,
    SideField::ToxicSpikes,
    SideField::StealthRock,
    SideField::StickyWeb,
    SideField::Tailwind,
    SideField::Mist,
    SideField::Safeguard,
];

/// `コートチェンジ_can_apply` (`:900`)。
pub fn コートチェンジ_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let (sa, sd) = (c.attacker.seat() as usize, def(c).seat() as usize);
    let has_target = _COURT_CHANGE_TARGET_FIELDS.iter().any(|&f| {
        b.sides[sa].slots[f as usize].is_active() || b.sides[sd].slots[f as usize].is_active()
    });
    if !has_target {
        return fail(b, c, "コートチェンジ_場の状態なし");
    }
    HR::cont(v)
}

/// `コートチェンジ_swap_fields` (`:917`): イベント・ログなしで count を交換。
pub fn コートチェンジ_swap_fields(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    b.swap_side_fields_from(c.attacker.seat(), &_COURT_CHANGE_TARGET_FIELDS);
    HR::cont(v)
}

/// `ごりむちゅう_release_lock_on_ability_change` (`:930`, ON_MOVE_END priority 110)。
pub fn ごりむちゅう_release_lock_on_ability_change(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: (),
) -> HR<()> {
    let mon = c.attacker;
    let m = b.mon(mon);
    if m.ability.id == Ability::GorillaTactics && m.has_volatile(Volatile::GorillaTactics) {
        b.remove_volatile(mon, Volatile::GorillaTactics, ReasonStr::Empty);
    }
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;

    fn sh(
        b: &mut Battle,
        f: fn(&mut Battle, &mut AttackCtx, PyVal) -> HR<PyVal>,
        mv: Move,
    ) -> HR<PyVal> {
        let mut c = attack_ctx(b, 0, mv);
        f(b, &mut c, PyVal::Bool(true))
    }

    #[test]
    fn shell_smash_order() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let r = sh(&mut b, からをやぶる_modify_attacker_stats, Move::ShellSmash);
        let PyVal::Stats(s) = r.value else { panic!() };
        assert_eq!(s.len(), 5);
        assert_eq!(s[0], (Stat::Def, -1));
    }

    #[test]
    fn guard_split_and_swap() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let (a, d) = (active(&b, 0), foe_of(&b, 0));
        let (da, dd) = (b.mon(a).stats[2], b.mon(d).stats[2]);
        sh(&mut b, ガードシェア_equalize_stats, Move::GuardSplit);
        assert_eq!(b.mon(a).stats[2], (da + dd) / 2);
        assert_eq!(b.mon(d).stats[2], (da + dd) / 2);
        b.mon_mut(a).boosts[Stat::Def.idx()] = 2;
        sh(&mut b, ガードスワップ_swap_ranks, Move::GuardSwap);
        assert_eq!(b.mon(a).boosts[Stat::Def.idx()], 0);
        assert_eq!(b.mon(d).boosts[Stat::Def.idx()], 2);
    }

    #[test]
    fn disable_checks() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Disable);
        assert_eq!(かなしばり_can_apply(&mut b, &mut c, true), HR::stop(false));
        let d = foe_of(&b, 0);
        b.mon_mut(d).pp_consumed_move = Some(Move::Splash);
        assert_eq!(かなしばり_can_apply(&mut b, &mut c, true), HR::cont(true));
        かなしばり_apply(&mut b, &mut c, PyVal::Bool(true));
        let v = b.mon(d).get_volatile(Volatile::Disable).unwrap();
        assert_eq!((v.count, v.move_name), (Some(4), Some(Move::Splash)));
    }

    #[test]
    fn defog_clears() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        assert_eq!(
            sh(&mut b, きりばらい_defog, Move::Defog).value,
            PyVal::Bool(true)
        );
        assert_eq!(b.mon(foe_of(&b, 0)).boosts[Stat::Evasion.idx()], -1);
        b.activate_side(1, SideField::Reflect, 5);
        b.activate_side(0, SideField::Spikes, 1);
        b.set_terrain(Terrain::ElectricTerrain, 5);
        b.mon_mut(foe_of(&b, 0)).boosts[Stat::Evasion.idx()] = -6;
        assert_eq!(
            sh(&mut b, きりばらい_defog, Move::Defog).value,
            PyVal::Bool(true)
        );
        assert!(!b.sides[1].slots[SideField::Reflect as usize].is_active());
        assert!(!b.sides[0].slots[SideField::Spikes as usize].is_active());
        assert_eq!(b.terrain(), Terrain::None);
        assert_eq!(
            sh(&mut b, きりばらい_defog, Move::Defog).value,
            PyVal::Bool(false)
        );
    }

    #[test]
    fn haze_resets_and_logs() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let a = active(&b, 0);
        b.mon_mut(a).boosts[Stat::Atk.idx()] = 2;
        sh(&mut b, くろいきり_reset_all_ranks, Move::Haze);
        assert_eq!(b.mon(a).boosts[Stat::Atk.idx()], 0);
        assert_eq!(log_codes(&b).last(), Some(&LogCode::StatChanged));
    }

    #[test]
    fn court_change() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::CourtChange);
        assert_eq!(
            コートチェンジ_can_apply(&mut b, &mut c, true),
            HR::stop(false)
        );
        b.activate_side(1, SideField::Reflect, 5);
        b.activate_side(0, SideField::Spikes, 1);
        assert_eq!(
            コートチェンジ_can_apply(&mut b, &mut c, true),
            HR::cont(true)
        );
        sh(&mut b, コートチェンジ_swap_fields, Move::CourtChange);
        assert_eq!(b.sides[0].slots[SideField::Reflect as usize].count, 5);
        assert_eq!(b.sides[1].slots[SideField::Spikes as usize].count, 1);
        assert!(!b.sides[1].slots[SideField::Reflect as usize].is_active());
    }

    #[test]
    fn burning_bulwark_fails_when_moving_last() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::BurningBulwark);
        b.tc.action_order.push(1);
        b.tc.action_order.push(0);
        assert_eq!(かえんのまもり_check(&mut b, &mut c, true), HR::stop(false));
        b.tc.action_order.clear();
        b.tc.action_order.push(0);
        assert_eq!(かえんのまもり_check(&mut b, &mut c, true), HR::cont(true));
    }
}
