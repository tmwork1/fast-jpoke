//! `handlers/move_status.py`: 先頭が「a」行の関数 (英字始まりの吹き飛ばし系 `on_blow_*` / `blow` を含む。PHASE3.md)。

use super::common::_blocked_by_ougon_no_karada;
use crate::handlers::prelude::*;

/// `battle.add_event_log(who, MOVE_FAILED, FailureLogPayload(move=ctx.move.name, display_reason=reason))`。
fn log_fail(b: &mut Battle, who: MonRef, mv: Move, reason: &'static str) {
    let reason = if reason.is_empty() {
        ReasonStr::Empty
    } else {
        ReasonStr::Static(reason)
    };
    let payload = Payload::Failure {
        mv: Some(mv),
        reason,
    };
    b.log(LogSrc::Mon(who), LogCode::MoveFailed, payload);
}

/// 失敗ログを出して `HandlerReturn(value=False, stop_event=True)`。
fn fail(b: &mut Battle, c: &AttackCtx, reason: &'static str) -> HR<bool> {
    log_fail(b, c.attacker, c.mv.id, reason);
    HR::stop(false)
}

fn def(c: &AttackCtx) -> MonRef {
    c.defender.expect("defender が無い")
}

/// `state.selection` のうち状態異常のポケモンを全て回復 (いやしのすず / アロマセラピー 共通)。
fn cure_team_ailment(b: &mut Battle, c: &AttackCtx, v: PyVal) -> HR<PyVal> {
    let seat = c.attacker.seat();
    let targets: Vec<MonRef> = b
        .state(seat)
        .selection()
        .iter()
        .map(|&i| MonRef::new(seat, i))
        .filter(|&m| b.mon(m).ailment.is_active())
        .collect();
    if targets.is_empty() {
        return HR::stop(PyVal::Bool(false));
    }
    for t in targets {
        b.remove_ailment(t);
    }
    HR::cont(v)
}

/// `on_blow_apply` (`handlers/move_status.py:144`, ON_BEFORE_APPLY_MOVE)。
pub fn on_blow_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let v = b.emit::<ev::OnTryBlow>(c, v);
    if !v {
        let payload = Payload::Failure {
            mv: Some(c.mv.id),
            reason: ReasonStr::Empty,
        };
        b.log(LogSrc::Mon(c.attacker), LogCode::MoveImmuned, payload);
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `on_blow_check_switch_target` (`:155`, ON_BEFORE_APPLY_MOVE): 控えに交代先が無ければ失敗。
pub fn on_blow_check_switch_target(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let seat = def(c).seat();
    if get_forced_switch_commands_at(b, seat).is_empty() {
        return fail(b, c, "交代不可");
    }
    HR::cont(v)
}

/// `blow` (`:171`, ON_STATUS_HIT): [R] `choice(commands)` で強制交代。
pub fn blow(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let seat = def(c).seat();
    let commands = get_forced_switch_commands_at(b, seat);
    if !commands.is_empty() {
        let i = b.rng().choice_index(commands.len());
        b.run_switch_at(seat, commands[i], true);
    }
    HR::cont(v)
}

/// `アクアリング_apply` (`:193`)。
pub fn アクアリング_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_attacker(b, c, v, Volatile::AquaRing, VolatileInit::default(), 1.0)
}

/// `あくび_apply` (`:198`): ねむけ (count=2)。
pub fn あくび_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let init = VolatileInit {
        count: Some(2),
        ..Default::default()
    };
    apply_volatile_to_defender(b, c, v, Volatile::YawnState, init, 1.0)
}

/// `あくび_can_apply` (`:203`)。
pub fn あくび_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let m = b.mon(def(c));
    if m.has_volatile(Volatile::YawnState) || m.ailment.is_active() {
        return fail(b, c, "すでに状態異常になっている");
    }
    HR::cont(v)
}

/// `あくまのキッス_apply_ailment_to_defender` (`:215`)。
pub fn あくまのキッス_apply_ailment_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Sleep, None, 1.0)
}

/// `あさのひざし_heal_self` (`:220`): 天候で回復量が変わる。
pub fn あさのひざし_heal_self(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    if b.mon(mon).hp == b.mon(mon).max_hp() {
        return HR::stop(PyVal::Bool(false));
    }
    let r = match b.weather_for(mon) {
        Weather::Sun | Weather::DesolateLand => 2.0 / 3.0,
        Weather::Rain | Weather::PrimordialSea | Weather::Sandstorm | Weather::Snow => 1.0 / 4.0,
        _ => 1.0 / 2.0,
    };
    b.modify_hp(mon, HpDelta::Ratio(r), None, HpReason::None);
    HR::cont(v)
}

/// `あまいかおり_lower_defender_evasion` (`:238`)。
pub fn あまいかおり_lower_defender_evasion(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Evasion, -2)], 1.0)
}

/// `あまえる_lower_defender_atk` (`:242`)。
pub fn あまえる_lower_defender_atk(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Atk, -2)], 1.0)
}

/// `あまごい_activate_weather` (`:246`)。
pub fn あまごい_activate_weather(b: &mut Battle, c: &mut AttackCtx, _v: PyVal) -> HR<PyVal> {
    HR::cont(PyVal::Bool(b.apply_weather(
        Weather::Rain,
        5,
        Some(c.attacker),
    )))
}

/// `あやしいひかり_apply` (`:250`): [R] こんらんターン数。
pub fn あやしいひかり_apply(b: &mut Battle, c: &mut AttackCtx, _v: PyVal) -> HR<PyVal> {
    HR::cont(PyVal::Bool(b.apply_confusion(c.defender, Some(c.attacker))))
}

/// `アロマセラピー_cure_team_ailment` (`:257`)。
pub fn アロマセラピー_cure_team_ailment(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    cure_team_ailment(b, c, v)
}

/// `アンコール_apply` (`:273`): 最後に PP を消費した技でロック (count=3)。
pub fn アンコール_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let init = VolatileInit {
        count: Some(3),
        move_name: b.mon(def(c)).pp_consumed_move,
        ..Default::default()
    };
    apply_volatile_to_defender(b, c, v, Volatile::Encore, init, 1.0)
}

/// `アンコール_can_apply` (`:285`)。
pub fn アンコール_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let m = b.mon(def(c)).pp_consumed_move;
    if m.is_none_or(|m| m.data().has_flag(MoveFlag::NonEncore)) {
        return fail(b, c, "アンコール失敗");
    }
    HR::cont(v)
}

/// `いえき_apply` (`:305`)。
pub fn いえき_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::NoAbility, VolatileInit::default(), 1.0)
}

/// `いえき_can_apply` (`:310`)。
pub fn いえき_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let d = def(c);
    if b.mon(d).ability.has_flag(AbilityFlag::Protected) || b.is_ability_change_blocked(d) {
        return fail(b, c, "いえき");
    }
    HR::cont(v)
}

/// `いたみわけ_equalize_hp` (`:328`)。
pub fn いたみわけ_equalize_hp(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let (a, d) = (c.attacker, def(c));
    let shared = (b.mon(a).hp as i32 + b.mon(d).hp as i32) / 2;
    for mon in [a, d] {
        let delta = shared - b.mon(mon).hp as i32;
        b.modify_hp(mon, HpDelta::Value(delta), None, HpReason::PainSplit);
    }
    HR::cont(v)
}

/// `いちゃもん_apply` (`:336`): 直前に選択した技 (無ければ "")。
pub fn いちゃもん_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let init = VolatileInit {
        move_name: b.mon(def(c)).selected_move,
        ..Default::default()
    };
    apply_volatile_to_defender(b, c, v, Volatile::Torment, init, 1.0)
}

/// `いとをはく_lower_defender_spe` (`:348`)。
pub fn いとをはく_lower_defender_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spe, -2)], 1.0)
}

/// `いのちのしずく_heal` (`:353`): 最大 HP の 1/4 (四捨五入)。
pub fn いのちのしずく_heal(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    let max = b.mon(mon).max_hp();
    if b.mon(mon).hp == max {
        return HR::stop(PyVal::Bool(false));
    }
    let heal = round_half_up(max as f64 / 4.0) as i32;
    b.modify_hp(mon, HpDelta::Value(heal), None, HpReason::None);
    HR::cont(v)
}

/// `いばる_apply` (`:367`): こうげき +2 → こんらん。
pub fn いばる_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = def(c);
    b.modify_stats(d, &[(Stat::Atk, 2)], Some(c.attacker), StatReason::None);
    b.apply_confusion(Some(d), Some(c.attacker));
    HR::cont(v)
}

/// `いばる_can_apply` (`:374`)。
pub fn いばる_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let m = b.mon(def(c));
    if m.boosts[Stat::Atk.idx()] == 6 && m.has_volatile(Volatile::Confusion) {
        return fail(b, c, "いばる");
    }
    HR::cont(v)
}

/// `いやしのすず_cure_ailment` (`:386`)。
pub fn いやしのすず_cure_ailment(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    cure_team_ailment(b, c, v)
}

/// `いやしのねがい_apply` (`:403`)。
pub fn いやしのねがい_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    let seat = mon.seat();
    if !b.can_switch(seat) {
        log_fail(b, mon, c.mv.id, "いやしのねがい_交代不可");
        return HR::stop(PyVal::Bool(false));
    }
    b.activate_side(seat, SideField::HealingWish, 1);
    b.faint(mon, None, HpReason::None);
    HR::cont(v)
}

/// `いやしのはどう_heal_defender` (`:424`)。
pub fn いやしのはどう_heal_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let mon = def(c);
    let max = b.mon(mon).max_hp();
    if b.mon(mon).hp == max {
        return HR::stop(PyVal::Bool(false));
    }
    let heal = if b.mon(c.attacker).ability.name() == Ability::MegaLauncher {
        round_half_down(max as f64 * 3.0 / 4.0) as i32
    } else {
        (max as i32 + 1) / 2
    };
    b.modify_hp(mon, HpDelta::Value(heal), None, HpReason::None);
    HR::cont(v)
}

/// `いやなおと_lower_defender_def` (`:441`)。
pub fn いやなおと_lower_defender_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Def, -2)], 1.0)
}

/// `うそなき_lower_defender_spd` (`:445`)。
pub fn うそなき_lower_defender_spd(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spd, -2)], 1.0)
}

/// `うたう_apply_sleep` (`:450`)。
pub fn うたう_apply_sleep(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Sleep, None, 1.0)
}

/// `_ability_name_to_copy` (`:455`): とくせいなし状態なら無効化された名前 (なし)、それ以外は base_name。
fn _ability_name_to_copy(b: &Battle, mon: MonRef) -> Ability {
    let m = b.mon(mon);
    if m.has_volatile(Volatile::NoAbility) {
        m.ability.name()
    } else {
        m.ability.id
    }
}

/// `うつしえ_can_apply` (`:469`)。
pub fn うつしえ_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let (a, d) = (c.attacker, def(c));
    if b.mon(d).ability.has_flag(AbilityFlag::Uncopyable)
        || b.mon(a).ability.has_flag(AbilityFlag::Protected)
        || b.mon(a).ability.id == b.mon(d).ability.id
        || b.is_ability_change_blocked(a)
    {
        return fail(b, c, "うつしえ");
    }
    HR::cont(v)
}

/// `うつしえ_change_ability` (`:493`)。
pub fn うつしえ_change_ability(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let ab = _ability_name_to_copy(b, def(c));
    b.change_ability(c.attacker, ab);
    HR::cont(v)
}

/// 最後に PP を消費した技のスロット添字 (`defender.find_move(defender.pp_consumed_move_name)`)。
fn pp_consumed_slot(b: &Battle, mon: MonRef) -> Option<u8> {
    let m = b.mon(mon);
    m.pp_consumed_move.and_then(|mv| m.find_move(mv))
}

/// `うらみ_can_apply` (`:505`)。
pub fn うらみ_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let d = def(c);
    let ok = pp_consumed_slot(b, d).is_some_and(|i| {
        let s = &b.mon(d).moves[i as usize];
        s.id != Move::Struggle && s.pp > 0
    });
    if !ok {
        return fail(b, c, "うらみ");
    }
    HR::cont(v)
}

/// `うらみ_deplete_pp` (`:526`): PP -4 → ON_PP_CONSUMED (ヒメリのみ等)。
pub fn うらみ_deplete_pp(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = def(c);
    let idx = pp_consumed_slot(b, d).expect("うらみ_deplete_pp: 技が無い");
    let slot = &mut b.mon_mut(d).moves[idx as usize];
    let max_pp = slot.id.data().pp.min(u8::MAX as u32) as i32;
    slot.pp = (slot.pp as i32 - 4).min(max_pp).max(0) as u8;
    let pp = slot.pp as i32;
    let am = ActiveMove::from_slot(d, idx, &b.mon(d).moves[idx as usize]);
    let mut c2 = c.derive();
    c2.attacker = d;
    c2.defender = Some(b.foe(d));
    c2.mv = am;
    b.emit::<ev::OnPpConsumed>(&mut c2, pp);
    HR::cont(v)
}

/// `エレキフィールド_activate_terrain` (`:545`)。
pub fn エレキフィールド_activate_terrain(
    b: &mut Battle,
    _c: &mut AttackCtx,
    _v: PyVal,
) -> HR<PyVal> {
    HR::cont(PyVal::Bool(b.apply_terrain(
        Terrain::ElectricTerrain,
        5,
        None,
    )))
}

/// `えんまく_lower_defender_accuracy` (`:550`)。
pub fn えんまく_lower_defender_accuracy(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Accuracy, -1)], 1.0)
}

/// `おいかぜ_set_side_field` (`:554`): 4 ターン。
pub fn おいかぜ_set_side_field(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    if !b.activate_side(c.attacker.seat(), SideField::Tailwind, 4) {
        return HR::stop(PyVal::Bool(false));
    }
    HR::cont(v)
}

/// `おかたづけ_cleanup` (`:562`): 両陣営のみがわり・設置技を除去 → こうげき・すばやさ +1。
pub fn おかたづけ_cleanup(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    for mon in b.actives() {
        if b.mon(mon).has_volatile(Volatile::Substitute) {
            b.remove_volatile(mon, Volatile::Substitute, ReasonStr::Empty);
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
            b.deactivate_side(seat, t);
        }
    }
    modify_attacker_stats(b, c, v, &[(Stat::Atk, 1), (Stat::Spe, 1)], 1.0)
}

/// `おきみやげ_apply` (`:574`): 自分はひんし → 相手のこうげき・とくこう -2。
pub fn おきみやげ_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    b.faint(c.attacker, None, HpReason::None);
    modify_defender_stats(b, c, v.clone(), &[(Stat::Atk, -2), (Stat::Spa, -2)], 1.0);
    HR::cont(v)
}

/// `おたけび_lower_defender_atk_spa` (`:581`)。
pub fn おたけび_lower_defender_atk_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Atk, -1), (Stat::Spa, -1)], 1.0)
}

/// `おだてる_apply` (`:586`): とくこう +1 → こんらん。
pub fn おだてる_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = def(c);
    b.modify_stats(d, &[(Stat::Spa, 1)], Some(c.attacker), StatReason::None);
    b.apply_confusion(Some(d), Some(c.attacker));
    HR::cont(v)
}

/// `おだてる_can_apply` (`:593`)。
pub fn おだてる_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let m = b.mon(def(c));
    if m.boosts[Stat::Spa.idx()] == 6 && m.has_volatile(Volatile::Confusion) {
        return fail(b, c, "おだてる");
    }
    HR::cont(v)
}

/// `おちゃかい_force_consume_berries` (`:605`): 使用者 → 相手の順にきのみを強制消費。
pub fn おちゃかい_force_consume_berries(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    const HIDDEN: [Volatile; 3] = [Volatile::Fly, Volatile::Dig, Volatile::Dive];
    let attacker = c.attacker;
    let mut targets = vec![attacker];
    targets.extend(b.actives().into_iter().filter(|&m| m != attacker));
    for mon in targets {
        if HIDDEN.iter().any(|&h| b.mon(mon).has_volatile(h)) {
            continue;
        }
        if !b.mon(mon).item.is_berry() {
            continue;
        }
        if mon != attacker && _blocked_by_ougon_no_karada(b, mon) {
            continue;
        }
        b.force_trigger_berry(mon, true);
    }
    HR::cont(v)
}

/// `おにび_apply_burn` (`:629`)。
pub fn おにび_apply_burn(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 1.0)
}

/// `オーロラベール_check_weather` (`:633`, ON_TRY_MOVE_1)。
pub fn オーロラベール_check_weather(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if b.weather() != Weather::Snow {
        return fail(b, c, "オーロラベール");
    }
    HR::cont(v)
}

/// `オーロラベール_set_side_field` (`:644`): 5 ターン (ひかりのねんど延長は ON_MODIFY_DURATION)。
pub fn オーロラベール_set_side_field(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let a = c.attacker;
    if !b.apply_side(a.seat(), SideField::AuroraVeil, 5, Some(a)) {
        return HR::stop(PyVal::Bool(false));
    }
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;
    use crate::state::PokemonBuild;

    fn sh(
        b: &mut Battle,
        f: fn(&mut Battle, &mut AttackCtx, PyVal) -> HR<PyVal>,
        mv: Move,
    ) -> HR<PyVal> {
        let mut c = attack_ctx(b, 0, mv);
        f(b, &mut c, PyVal::Bool(true))
    }

    #[test]
    fn stat_drops() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let r = sh(&mut b, うそなき_lower_defender_spd, Move::FakeTears);
        assert_eq!(r.value, PyVal::Stats(stats(&[(Stat::Spd, -2)])));
        sh(&mut b, おたけび_lower_defender_atk_spa, Move::NobleRoar);
        let d = foe_of(&b, 0);
        assert_eq!(b.mon(d).boosts[Stat::Atk.idx()], -1);
        assert_eq!(b.mon(d).boosts[Stat::Spa.idx()], -1);
    }

    #[test]
    fn yawn_fails_on_ailment() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Yawn);
        assert_eq!(あくび_can_apply(&mut b, &mut c, true), HR::cont(true));
        let r = あくび_apply(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(r.value, PyVal::Bool(true));
        assert_eq!(
            b.mon(foe_of(&b, 0))
                .get_volatile(Volatile::YawnState)
                .unwrap()
                .count,
            Some(2)
        );
        assert_eq!(あくび_can_apply(&mut b, &mut c, true), HR::stop(false));
        assert_eq!(log_codes(&b).last(), Some(&LogCode::MoveFailed));
    }

    #[test]
    fn morning_sun_by_weather() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        assert_eq!(
            sh(&mut b, あさのひざし_heal_self, Move::MorningSun),
            HR::stop(PyVal::Bool(false))
        );
        let max = b.mon(me).max_hp();
        b.mon_mut(me).hp = 1;
        b.set_weather(Weather::Sun, 5);
        sh(&mut b, あさのひざし_heal_self, Move::MorningSun);
        assert_eq!(b.mon(me).hp, 1 + (max as f64 * 2.0 / 3.0) as u16);
        b.mon_mut(me).hp = 1;
        b.set_weather(Weather::Rain, 5);
        sh(&mut b, あさのひざし_heal_self, Move::MorningSun);
        assert_eq!(b.mon(me).hp, 1 + (max as f64 / 4.0) as u16);
    }

    #[test]
    fn pain_split() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let (a, d) = (active(&b, 0), foe_of(&b, 0));
        b.mon_mut(a).hp = 10;
        let dh = b.mon(d).hp;
        sh(&mut b, いたみわけ_equalize_hp, Move::PainSplit);
        let shared = (10 + dh) / 2;
        assert_eq!(b.mon(a).hp, shared);
        assert_eq!(b.mon(d).hp, shared);
    }

    #[test]
    fn swagger_and_fail() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Swagger);
        いばる_apply(&mut b, &mut c, PyVal::Bool(true));
        let d = foe_of(&b, 0);
        assert_eq!(b.mon(d).boosts[Stat::Atk.idx()], 2);
        assert!(b.mon(d).has_volatile(Volatile::Confusion));
        assert_eq!(いばる_can_apply(&mut b, &mut c, true), HR::cont(true));
        b.mon_mut(d).boosts[Stat::Atk.idx()] = 6;
        assert_eq!(いばる_can_apply(&mut b, &mut c, true), HR::stop(false));
    }

    #[test]
    fn encore_and_spite_need_pp_consumed_move() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Encore);
        assert_eq!(アンコール_can_apply(&mut b, &mut c, true), HR::stop(false));
        assert_eq!(うらみ_can_apply(&mut b, &mut c, true), HR::stop(false));
        let d = foe_of(&b, 0);
        b.mon_mut(d).pp_consumed_move = Some(Move::Splash);
        assert_eq!(アンコール_can_apply(&mut b, &mut c, true), HR::cont(true));
        assert_eq!(うらみ_can_apply(&mut b, &mut c, true), HR::cont(true));
        let pp = b.mon(d).moves[0].pp;
        うらみ_deplete_pp(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.mon(d).moves[0].pp, pp - 4);
        アンコール_apply(&mut b, &mut c, PyVal::Bool(true));
        let e = b.mon(d).get_volatile(Volatile::Encore).unwrap();
        assert_eq!((e.count, e.move_name), (Some(3), Some(Move::Splash)));
    }

    #[test]
    fn heal_bell_cures_selection() {
        let mut b = battle3(&[Species::Pikachu, Species::Eevee], &[Species::Magikarp]);
        assert_eq!(
            sh(&mut b, いやしのすず_cure_ailment, Move::HealBell),
            HR::stop(PyVal::Bool(false))
        );
        b.states[0].team[1].ailment.id = Ailment::Burn;
        assert_eq!(
            sh(&mut b, いやしのすず_cure_ailment, Move::HealBell),
            HR::cont(PyVal::Bool(true))
        );
        assert_eq!(b.states[0].team[1].ailment.id, Ailment::None);
    }

    #[test]
    fn healing_wish_needs_bench() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        assert_eq!(
            sh(&mut b, いやしのねがい_apply, Move::HealingWish),
            HR::stop(PyVal::Bool(false))
        );
        let mut b = battle3(&[Species::Pikachu, Species::Eevee], &[Species::Magikarp]);
        sh(&mut b, いやしのねがい_apply, Move::HealingWish);
        assert!(b.mon(active(&b, 0)).fainted());
        assert!(b.sides[0].slots[SideField::HealingWish as usize].is_active());
    }

    #[test]
    fn memento_faints_and_lowers() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let r = sh(&mut b, おきみやげ_apply, Move::Memento);
        assert_eq!(r, HR::cont(PyVal::Bool(true)));
        assert!(b.mon(active(&b, 0)).fainted());
        assert_eq!(b.mon(foe_of(&b, 0)).boosts[Stat::Atk.idx()], -2);
    }

    #[test]
    fn tidy_up_removes_hazards() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        b.activate_side(1, SideField::Spikes, 1);
        b.activate_side(0, SideField::StealthRock, 1);
        let r = sh(&mut b, おかたづけ_cleanup, Move::TidyUp);
        assert_eq!(
            r.value,
            PyVal::Stats(stats(&[(Stat::Atk, 1), (Stat::Spe, 1)]))
        );
        assert!(!b.sides[1].slots[SideField::Spikes as usize].is_active());
        assert!(!b.sides[0].slots[SideField::StealthRock as usize].is_active());
    }

    #[test]
    fn tailwind_once() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        assert_eq!(
            sh(&mut b, おいかぜ_set_side_field, Move::Tailwind),
            HR::cont(PyVal::Bool(true))
        );
        assert_eq!(b.sides[0].slots[SideField::Tailwind as usize].count, 4);
        assert_eq!(
            sh(&mut b, おいかぜ_set_side_field, Move::Tailwind),
            HR::stop(PyVal::Bool(false))
        );
    }

    #[test]
    fn aurora_veil_needs_snow() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::AuroraVeil);
        assert_eq!(
            オーロラベール_check_weather(&mut b, &mut c, true),
            HR::stop(false)
        );
        b.set_weather(Weather::Snow, 5);
        assert_eq!(
            オーロラベール_check_weather(&mut b, &mut c, true),
            HR::cont(true)
        );
    }

    #[test]
    fn skill_copy_checks() {
        let mut p = PokemonBuild::new(Species::Pikachu);
        p.ability = Ability::Static;
        let mut q = PokemonBuild::new(Species::Magikarp);
        q.ability = Ability::SwiftSwim;
        let mut b = battle_with(p, q);
        let mut c = attack_ctx(&b, 0, Move::RolePlay);
        assert_eq!(うつしえ_can_apply(&mut b, &mut c, true), HR::cont(true));
        うつしえ_change_ability(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.mon(active(&b, 0)).ability.id, Ability::SwiftSwim);
        assert_eq!(うつしえ_can_apply(&mut b, &mut c, true), HR::stop(false));
    }

    #[test]
    fn blow_switches_randomly() {
        let mut b = battle3(&[Species::Pikachu], &[Species::Magikarp, Species::Eevee]);
        let mut c = attack_ctx(&b, 0, Move::Roar);
        assert_eq!(
            on_blow_check_switch_target(&mut b, &mut c, true),
            HR::cont(true)
        );
        blow(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.states[1].active, Some(1));
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Roar);
        assert_eq!(
            on_blow_check_switch_target(&mut b, &mut c, true),
            HR::stop(false)
        );
    }
}
