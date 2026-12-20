//! `handlers/item.py`: 先頭が「na」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

use super::common::*;

/// `ながねぎ_boost_critical_rank` (`handlers/item.py:1447`)。
pub fn ながねぎ_boost_critical_rank(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if matches!(
        b.mon(c.attacker).name(),
        Species::Farfetchd | Species::Sirfetchd
    ) {
        return HR::cont(v + 2);
    }
    HR::cont(v)
}

/// `ナゾのみ_heal_on_super_effective` (`:1454`, ON_DAMAGE_HIT)。
pub fn ナゾのみ_heal_on_super_effective(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let mon = c.defender.expect("ナゾのみ: defender が無い");
    if c.mv.has_flag(MoveFlag::FixedDamage) {
        return HR::cont(v);
    }
    if b.is_nervous(mon) {
        return HR::cont(v);
    }
    if b.is_super_effective(c) {
        let amount = berry_heal_amount(b, mon, BerryHeal::Ratio(1.0 / 4.0));
        b.modify_hp(mon, HpDelta::Value(amount), None, HpReason::None);
        _announce_and_consume_item(b, mon, true);
    }
    HR::cont(v)
}

/// `ナナシのみ_cure_freeze` (`:1472`)。
pub fn ナナシのみ_cure_freeze(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _cure_ailment_berry(b, c, &[Ailment::Freeze]);
    HR::cont(v)
}

/// `ナナシのみ_cure_freeze_on_apply` (`:1476`)。
pub fn ナナシのみ_cure_freeze_on_apply(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Ailment,
) -> HR<Ailment> {
    _cure_ailment_berry_on_apply(b, c, v, &[Ailment::Freeze]);
    HR::cont(v)
}

/// `ナモのみ_modify_super_effective_damage` (`:1481`)。
pub fn ナモのみ_modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_super_effective_damage(b, c, v, Type::Dark, 0.5, true)
}

/// `ねばりのかぎづめ_fix_bind_duration` (`:1485`, ON_MODIFY_BIND_DURATION)。
pub fn ねばりのかぎづめ_fix_bind_duration(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    v: (Volatile, i32),
) -> HR<(Volatile, i32)> {
    if v.0 == Volatile::PartiallyTrapped {
        return HR::cont((v.0, 7));
    }
    HR::cont(v)
}

/// `ねらいのまと_negate_immunity` (`:1492`, ON_CALC_DEF_TYPE_MODIFIER): タイプ相性の 0 倍を 1 倍にして再計算。
pub fn ねらいのまと_negate_immunity(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let ty = c.mv.ty;
    let d = c.defender.expect("ねらいのまと: defender が無い");
    if ty == Type::Stellar && b.mon(d).is_terastallized {
        return HR::cont(v);
    }
    let ground = ty == Type::Ground;
    if ground && b.is_floating(d) {
        return HR::cont(v);
    }
    let mut base: i64 = 4096;
    for t in b.mon(d).types() {
        let mut rate = if ground && t == Type::Flying {
            1.0
        } else {
            ty.effectiveness_against(t)
        };
        if rate == 0.0 {
            rate = 1.0;
        }
        base = (base as f64 * rate) as i64;
    }
    HR::cont(base as i32)
}

/// `のどスプレー_boost_spatk_on_sound` (`:1521`, ON_MOVE_END)。
pub fn のどスプレー_boost_spatk_on_sound(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    let mon = c.attacker;
    if c.mv.has_flag(MoveFlag::Sound)
        && !b.mx.move_missed
        && b.mx.move_success != Some(false)
        && !b
            .modify_stats(mon, &[(Stat::Spa, 1)], None, StatReason::None)
            .is_empty()
    {
        _announce_and_consume_item(b, mon, true);
    }
    HR::cont(v)
}

/// `のろいのおふだ_modify_power_by_type` (`:1540`)。
pub fn のろいのおふだ_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Ghost, 4915)
}

/// `ノーマルジュエル_modify_power_by_type` (`:1544`): ノーマル技 ×1.3 して消費。
pub fn ノーマルジュエル_modify_power_by_type(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if c.mv.ty == Type::Normal {
        let v = apply_fixed_modifier(v as i64, 5325) as i32;
        _announce_and_consume_item(b, c.attacker, true);
        return HR::cont(v);
    }
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    #[test]
    fn ring_target_negates_immunity() {
        let mut b = battle1(Species::Pikachu, Species::Gengar);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            super::ねらいのまと_negate_immunity(&mut b, &mut c, 0).value,
            4096
        );
        let mut c = attack_ctx(&b, 0, Move::Earthquake);
        // ゲンガー (ゴースト/どく) にじめん: ×2
        assert_eq!(
            super::ねらいのまと_negate_immunity(&mut b, &mut c, 0).value,
            8192
        );
    }

    #[test]
    fn grip_claw_fixes_bind() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        let r = super::ねばりのかぎづめ_fix_bind_duration(
            &mut b,
            &mut c,
            (Volatile::PartiallyTrapped, 4),
        );
        assert_eq!(r.value.1, 7);
    }
}
