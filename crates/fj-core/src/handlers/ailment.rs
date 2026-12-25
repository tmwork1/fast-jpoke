//! jpoke `handlers/ailment.py` のハンドラ (DESIGN §6)。H-it 所有。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

/// ACTION_BLOCKED (FailureLogPayload(move, display_reason))。
fn action_blocked(b: &mut Battle, c: &AttackCtx, reason: &'static str) {
    b.log(
        LogSrc::Mon(c.attacker),
        LogCode::ActionBlocked,
        Payload::Failure {
            mv: Some(c.mv.id),
            reason: ReasonStr::Static(reason),
        },
    );
}

/// `こおり_action` (`handlers/ailment.py:27`, ON_TRY_ACTION)。
/// [R] self_thaw 技でなく elapsed<2 で、テスト固定が無ければ `random() < 0.25`。
pub fn こおり_action(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let mon = c.attacker;
    if c.mv.has_flag(MoveFlag::SelfThaw) {
        return HR::cont(v);
    }
    if b.mon(mon).ailment.elapsed_turns >= 2 {
        b.remove_ailment(mon);
        return HR::cont(true);
    }
    let thaw = match b.test.trigger_ailment {
        Some(t) => t,
        None => b.event_chance(crate::state::Event::Thaw, mon, 0.25),
    };
    if thaw {
        b.remove_ailment(mon);
        return HR::cont(true);
    }
    b.tick_ailment(mon);
    action_blocked(b, c, "こおり");
    HR::stop(false)
}

/// `こおり_cure_by_thaw_move` (`:69`, ON_DAMAGE_HIT): ほのお技 / thaw 技で解凍 (非ほのおの追加効果技はちからずくで不発)。
pub fn こおり_cure_by_thaw_move(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let fire = c.mv.ty == Type::Fire;
    if !fire && !c.mv.has_flag(MoveFlag::Thaw) {
        return HR::cont(v);
    }
    if !fire
        && c.mv.has_flag(MoveFlag::SecondaryEffect)
        && b.mon(c.attacker).ability.name() == Ability::SheerForce
    {
        return HR::cont(v);
    }
    b.remove_ailment(
        c.defender
            .expect("こおり_cure_by_thaw_move: defender が無い"),
    );
    HR::cont(v)
}

/// `どく_damage` (`:98`, ON_TURN_END): 最大 HP の 1/8 (最小 1)。
pub fn どく_damage(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("どく_damage: source が無い");
    let damage = (b.mon(mon).max_hp() as i32 / 8).max(1);
    b.modify_hp(mon, HpDelta::Value(-damage), None, HpReason::Poison);
    HR::cont(v)
}

/// `ねむり_check_action` (`:106`, ON_TRY_ACTION)。
pub fn ねむり_check_action(b: &mut Battle, c: &mut AttackCtx, _v: bool) -> HR<bool> {
    let mon = c.attacker;
    if b.mon(mon).mem_turn.sleep_talk_active {
        return HR::cont(true);
    }
    let snore_or_talk = matches!(c.mv.id, Move::Snore | Move::SleepTalk);
    if !snore_or_talk && b.mon(mon).has_volatile(Volatile::Confusion) {
        action_blocked(b, c, "ねむり");
        return HR::stop(false);
    }
    b.tick_ailment(mon);
    if !b.mon(mon).has_ailment(&[Ailment::Sleep]) {
        b.remove_ailment(mon);
        return HR::cont(true);
    }
    if snore_or_talk {
        return HR::cont(true);
    }
    action_blocked(b, c, "ねむり");
    HR::stop(false)
}

/// `まひ_action` (`:141`, ON_TRY_ACTION): [R] テスト固定が無ければ `random() < 0.125`。
pub fn まひ_action(b: &mut Battle, c: &mut AttackCtx, _v: bool) -> HR<bool> {
    let trigger = match b.test.trigger_ailment {
        Some(t) => t,
        None => b.event_chance(crate::state::Event::Paralysis, c.attacker, 0.125),
    };
    if trigger {
        action_blocked(b, c, "まひ");
        return HR::stop(false);
    }
    HR::cont(true)
}

/// `まひ_speed` (`:159`, ON_CALC_SPEED): 素早さ半減 (`//2`)。
pub fn まひ_speed(_b: &mut Battle, _c: &mut EventCtx, v: i32) -> HR<i32> {
    HR::cont(floordiv(v as i64, 2) as i32)
}

/// `もうどく_damage` (`:164`, ON_TURN_END): tick → `max(1, max_hp*min(15,elapsed)//16)`。
pub fn もうどく_damage(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("もうどく_damage: source が無い");
    b.tick_ailment(mon);
    let m = b.mon(mon);
    let turns = (m.ailment.elapsed_turns as i32).min(15);
    let damage = (m.max_hp() as i32 * turns / 16).max(1);
    b.modify_hp(mon, HpDelta::Value(-damage), None, HpReason::Poison);
    HR::cont(v)
}

/// `やけど_damage` (`:178`, ON_TURN_END): 最大 HP の 1/16 (最小 1)。
pub fn やけど_damage(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("やけど_damage: source が無い");
    let damage = (b.mon(mon).max_hp() as i32 / 16).max(1);
    b.modify_hp(mon, HpDelta::Value(-damage), None, HpReason::Burn);
    HR::cont(v)
}

/// `やけど_modifier` (`:186`, ON_CALC_BURN_MODIFIER): 物理技 ×0.5 (こんらん自傷は対象外)。
pub fn やけど_modifier(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if c.mv.id == Move::ConfusionSelfHit {
        return HR::cont(v);
    }
    let mv = c.mv.clone();
    if b.query_move_category(c.attacker, &mv) == MoveCategory::Physical {
        return HR::cont(apply_fixed_modifier(v as i64, 2048) as i32);
    }
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    fn set(b: &mut Battle, seat: u8, a: Ailment, count: Option<i8>) {
        let m = active(b, seat);
        assert!(b.set_ailment(m, a, count, None, true));
    }

    #[test]
    fn poison_and_burn_damage() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        let max = b.mon(me).max_hp() as i32;
        super::どく_damage(&mut b, &mut EventCtx::source(me), ());
        assert_eq!(b.mon(me).hp as i32, max - max / 8);
        super::やけど_damage(&mut b, &mut EventCtx::source(me), ());
        assert_eq!(b.mon(me).hp as i32, max - max / 8 - max / 16);
    }

    #[test]
    fn toxic_damage_grows() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        set(&mut b, 0, Ailment::Toxic, None);
        let me = active(&b, 0);
        let max = b.mon(me).max_hp() as i32;
        super::もうどく_damage(&mut b, &mut EventCtx::source(me), ());
        assert_eq!(b.mon(me).hp as i32, max - (max / 16).max(1));
        let hp = b.mon(me).hp as i32;
        super::もうどく_damage(&mut b, &mut EventCtx::source(me), ());
        assert_eq!(b.mon(me).hp as i32, hp - max * 2 / 16);
    }

    #[test]
    fn paralysis_blocks_when_triggered_and_halves_speed() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        b.test.trigger_ailment = Some(true);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(super::まひ_action(&mut b, &mut c, true), HR::stop(false));
        assert_eq!(*log_codes(&b).last().unwrap(), LogCode::ActionBlocked);
        b.test.trigger_ailment = Some(false);
        assert_eq!(super::まひ_action(&mut b, &mut c, true), HR::cont(true));
        let me = active(&b, 0);
        assert_eq!(
            super::まひ_speed(&mut b, &mut EventCtx::source(me), 101),
            HR::cont(50)
        );
    }

    #[test]
    fn sleep_counts_down_and_wakes() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        set(&mut b, 0, Ailment::Sleep, Some(2));
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            super::ねむり_check_action(&mut b, &mut c, true),
            HR::stop(false)
        );
        assert_eq!(b.mon(c.attacker).ailment.id, Ailment::Sleep);
        assert_eq!(
            super::ねむり_check_action(&mut b, &mut c, true),
            HR::cont(true)
        );
        assert_eq!(b.mon(c.attacker).ailment.id, Ailment::None);
    }

    #[test]
    fn sleep_snore_acts_while_asleep() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        set(&mut b, 0, Ailment::Sleep, Some(3));
        let mut c = attack_ctx(&b, 0, Move::Snore);
        assert_eq!(
            super::ねむり_check_action(&mut b, &mut c, true),
            HR::cont(true)
        );
        assert_eq!(b.mon(c.attacker).ailment.count, Some(2));
    }

    #[test]
    fn freeze_thaws_on_third_action_and_by_fire() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        set(&mut b, 0, Ailment::Freeze, None);
        b.test.trigger_ailment = Some(false);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(super::こおり_action(&mut b, &mut c, true), HR::stop(false));
        assert_eq!(super::こおり_action(&mut b, &mut c, true), HR::stop(false));
        assert_eq!(super::こおり_action(&mut b, &mut c, true), HR::cont(true));
        assert_eq!(b.mon(c.attacker).ailment.id, Ailment::None);
        // 相手がほのお技を当てると解凍
        set(&mut b, 1, Ailment::Freeze, None);
        let mut c = attack_ctx(&b, 0, Move::Ember);
        super::こおり_cure_by_thaw_move(&mut b, &mut c, PyVal::Int(1));
        assert_eq!(b.mon(foe_of(&b, 0)).ailment.id, Ailment::None);
    }

    #[test]
    fn burn_halves_physical_only() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(super::やけど_modifier(&mut b, &mut c, 4096).value, 2048);
        let mut c = attack_ctx(&b, 0, Move::Ember);
        assert_eq!(super::やけど_modifier(&mut b, &mut c, 4096).value, 4096);
    }
}
