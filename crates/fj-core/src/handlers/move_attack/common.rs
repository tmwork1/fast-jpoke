//! `handlers/move_attack.py`: 英字始まりの共通ハンドラと、行をまたぐ共通ヘルパ (指揮者所有, docs/PHASE3.md)。

use crate::handlers::prelude::*;

/// `ohko_damage` (`handlers/move_attack.py:52`, ON_MODIFY_MOVE_DAMAGE): 一撃必殺 = 相手の残り HP。
pub fn ohko_damage(b: &mut Battle, c: &mut AttackCtx, _v: i32) -> HR<i32> {
    let def = c.defender.expect("ohko_damage: defender が無い");
    HR::cont(b.mon(def).hp as i32)
}

/// `half_damage` (`:56`): `max(1, hp // 2)`。
pub fn half_damage(b: &mut Battle, c: &mut AttackCtx, _v: i32) -> HR<i32> {
    let def = c.defender.expect("half_damage: defender が無い");
    HR::cont((b.mon(def).hp as i32 / 2).max(1))
}

/// `reduce_damage_in_double_battle` (`:60`, ON_CALC_DAMAGE_MODIFIER): ダブルのみ 3072/4096。
pub fn reduce_damage_in_double_battle(b: &mut Battle, _c: &mut AttackCtx, v: i32) -> HR<i32> {
    if b.opt.double_battle {
        return HR::cont(apply_fixed_modifier(v as i64, 3072) as i32);
    }
    HR::cont(v)
}

/// `level_fixed_damage` (`:2705`): 使用者のレベル。
pub fn level_fixed_damage(b: &mut Battle, c: &mut AttackCtx, _v: i32) -> HR<i32> {
    HR::cont(b.mon(c.attacker).level as i32)
}

/// `_is_sheer_force_blocked` (`:924`)。
#[inline]
pub fn _is_sheer_force_blocked(b: &Battle, c: &AttackCtx) -> bool {
    is_sheer_force_blocked(b, c)
}

/// `_drain_hp` (`:947`): `max(1, round_half_up((damage or substitute_damage) * ratio))` →
/// ON_CALC_DRAIN (EventCtx(source=attacker)) → `modify_hp(attacker, v, reason="drain")`。
pub fn _drain_hp(b: &mut Battle, c: &AttackCtx, damage: i32, heal_ratio: f64) {
    let damage = if damage != 0 {
        damage
    } else {
        c.substitute_damage
    };
    let heal = round_half_up(damage as f64 * heal_ratio).max(1) as i32;
    let att = c.attacker;
    let heal = b.emit::<ev::OnCalcDrain>(&mut EventCtx::source(att), heal);
    b.modify_hp(att, HpDelta::Value(heal), None, HpReason::Drain);
}

/// `_recoil` (`:964`): `max(1, round_half_down((value or substitute_damage) * ratio))` を
/// reason="recoil", source=attacker で受ける。値は素通し。
pub fn _recoil(b: &mut Battle, c: &AttackCtx, v: i32, ratio: f64) -> HR<i32> {
    let damage = if v != 0 { v } else { c.substitute_damage };
    let recoil = round_half_down(damage as f64 * ratio).max(1) as i32;
    let att = c.attacker;
    b.modify_hp(att, HpDelta::Value(-recoil), Some(att), HpReason::Recoil);
    HR::cont(v)
}

/// `_recoil(battle, ctx, value, ratio)` + `HandlerReturn(value=value)` の ON_HIT (PyVal) 版。値は素通し。
pub(crate) fn recoil_on_hit(b: &mut Battle, c: &mut AttackCtx, v: PyVal, ratio: f64) -> HR<PyVal> {
    _recoil(b, c, pyval_i32(&v), ratio);
    HR::cont(v)
}

/// `_drain_hp(battle, ctx, value, heal_ratio)` + `HandlerReturn(value=value)` の ON_HIT (PyVal) 版。
pub(crate) fn drain_on_hit(b: &mut Battle, c: &mut AttackCtx, v: PyVal, ratio: f64) -> HR<PyVal> {
    _drain_hp(b, c, pyval_i32(&v), ratio);
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;

    #[test]
    fn fixed_damages() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::SeismicToss);
        let hp = b.mon(foe_of(&b, 0)).hp as i32;
        assert_eq!(ohko_damage(&mut b, &mut c, 0).value, hp);
        assert_eq!(half_damage(&mut b, &mut c, 0).value, (hp / 2).max(1));
        assert_eq!(level_fixed_damage(&mut b, &mut c, 0).value, 50);
        assert_eq!(
            reduce_damage_in_double_battle(&mut b, &mut c, 100).value,
            100
        );
    }

    #[test]
    fn recoil_and_drain_use_substitute_damage_when_zero() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::DoubleEdge);
        let att = c.attacker;
        let max = b.mon(att).max_hp() as i32;
        c.substitute_damage = 30;
        _recoil(&mut b, &c, 0, 1.0 / 3.0);
        assert_eq!(b.mon(att).hp as i32, max - 10);
        b.mon_mut(att).hp = (max - 20) as u16;
        _drain_hp(&mut b, &c, 0, 0.5);
        assert_eq!(b.mon(att).hp as i32, max - 5);
    }
}
