//! `handlers/move_attack.py`: 先頭が「ma」行の関数。

use super::ha::{ma2_delayed_charge, ma2_delayed_fail};
use super::na::ma2_fail;
#[allow(unused_imports)]
use crate::handlers::prelude::*;

/// `マジカルフレイム_lower_defender_spa` (`handlers/move_attack.py:3397`, ON_DAMAGE_HIT): 1.0 で defender の spa-1。
pub fn マジカルフレイム_lower_defender_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spa, -1)], 1.0)
}

/// `マッドショット_lower_defender_spe` (`handlers/move_attack.py:3402`, ON_DAMAGE_HIT): 1.0 で defender の spe-1。
pub fn マッドショット_lower_defender_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spe, -1)], 1.0)
}

/// `ミストボール_lower_defender_spa` (`handlers/move_attack.py:3426`, ON_DAMAGE_HIT): 0.5 で defender の spa-1。
pub fn ミストボール_lower_defender_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spa, -1)], 0.5)
}

/// `みずあめボム_apply_volatile_to_defender` (`handlers/move_attack.py:3430`, ON_DAMAGE_HIT): 1.0 で defender に あめまみれ (count=3)。
pub fn みずあめボム_apply_volatile_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_volatile_to_defender(
        b,
        c,
        v,
        Volatile::SyrupBomb,
        VolatileInit {
            count: Some(3),
            ..Default::default()
        },
        1.0,
    )
}

/// `みずのはどう_apply_confusion_to_defender` (`handlers/move_attack.py:3435`, ON_DAMAGE_HIT): 0.2 でこんらん。
pub fn みずのはどう_apply_confusion_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_confusion_to_defender(b, c, v, 0.2)
}

/// `むしのさざめき_lower_defender_spd` (`handlers/move_attack.py:3563`, ON_DAMAGE_HIT): 0.1 で defender の spd-1。
pub fn むしのさざめき_lower_defender_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spd, -1)], 0.1)
}

/// `むしのていこう_lower_defender_spa` (`handlers/move_attack.py:3567`, ON_DAMAGE_HIT): 1.0 で defender の spa-1。
pub fn むしのていこう_lower_defender_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spa, -1)], 1.0)
}

/// `ムーンフォース_lower_defender_spa` (`handlers/move_attack.py:3590`, ON_DAMAGE_HIT): 0.1 で defender の spa-1。
pub fn ムーンフォース_lower_defender_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spa, -1)], 0.1)
}

/// `もろはのずつき_recoil` (`handlers/move_attack.py:3732`, ON_HIT): 反動 1/2。
pub fn もろはのずつき_recoil(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    super::na::ma2_recoil(b, c, v, 1.0 / 2.0)
}

/// `マジカルアクセル_apply_confusion_to_defender` (`handlers/move_attack.py:3392`, ON_DAMAGE_HIT): 0.3 でこんらん。
pub fn マジカルアクセル_apply_confusion_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_confusion_to_defender(b, c, v, 0.3)
}

/// `ミラーショット_lower_defender_accuracy` (`handlers/move_attack.py:3520`, ON_DAMAGE_HIT): 0.3 で defender の accuracy-1。
pub fn ミラーショット_lower_defender_accuracy(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Accuracy, -1)], 0.3)
}

/// `メガドレイン_drain` (`handlers/move_attack.py:3599`, ON_HIT): 与ダメの 0.5 を回復。
pub fn メガドレイン_drain(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    super::na::ma2_drain(b, c, v, 0.5)
}

/// `メタルクロー_boost_attacker_atk` (`handlers/move_attack.py:3615`, ON_HIT): 0.1 で attacker の atk+1。
pub fn メタルクロー_boost_attacker_atk(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Atk, 1)], 0.1)
}

/// `もえあがるいかり_apply_flinch` (`handlers/move_attack.py:3691`, ON_DAMAGE_HIT): 0.2 で defender に ひるみ。
pub fn もえあがるいかり_apply_flinch(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.2)
}

// ---------------------------------------------------------------------------
// 手書き分
// ---------------------------------------------------------------------------

/// `last_special_damage_received` (`model/pokemon.py:290`)。
pub(super) fn ma2_last_special_damage(b: &Battle, mon: MonRef) -> i32 {
    let (d, cat) = b.mon(mon).mem_turn.last_damage_taken;
    if cat == Some(MoveCategory::Special) {
        d as i32
    } else {
        0
    }
}

/// `last_physical_damage_received` (`model/pokemon.py:284`)。
pub(super) fn ma2_last_physical_damage(b: &Battle, mon: MonRef) -> i32 {
    let (d, cat) = b.mon(mon).mem_turn.last_damage_taken;
    if cat == Some(MoveCategory::Physical) {
        d as i32
    } else {
        0
    }
}

/// `ミストバースト_calc_power` (`handlers/move_attack.py:3406`, ON_CALC_POWER_MODIFIER)。
pub fn ミストバースト_calc_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if b.terrain() == Terrain::MistyTerrain && !b.is_floating(c.attacker) {
        return HR::cont(apply_fixed_modifier(v as i64, 6144) as i32);
    }
    HR::cont(v)
}

/// `ミストバースト_pay_hp` (`handlers/move_attack.py:3420`, ON_PAY_HP): 現在 HP を全消費。
pub fn ミストバースト_pay_hp(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    let att = c.attacker;
    let hp = b.mon(att).hp as i32;
    b.modify_hp(att, HpDelta::Value(-hp), Some(att), HpReason::SelfCost);
    HR::cont(v)
}

/// `みらいよち_charge` (`handlers/move_attack.py:3452`, ON_MOVE_CHARGE)。
pub fn みらいよち_charge(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    ma2_delayed_charge(b, c, v, SideField::FutureSight)
}

/// `みらいよち_fail_check` (`handlers/move_attack.py:3485`, ON_TRY_MOVE_1)。
pub fn みらいよち_fail_check(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    ma2_delayed_fail(b, c, v, SideField::FutureSight, "みらいよち")
}

/// `ミラーコート_check_can_use` (`handlers/move_attack.py:3501`, ON_TRY_MOVE_1)。
pub fn ミラーコート_check_can_use(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if ma2_last_special_damage(b, c.attacker) <= 0 {
        return ma2_fail(b, c, "ミラーコート");
    }
    HR::cont(v)
}

/// `ミラーコート_modify_damage` (`handlers/move_attack.py:3515`, ON_MODIFY_MOVE_DAMAGE): 特殊被弾 × 2。
pub fn ミラーコート_modify_damage(b: &mut Battle, c: &mut AttackCtx, _v: i32) -> HR<i32> {
    HR::cont(ma2_last_special_damage(b, c.attacker) * 2)
}

/// `みわくのボイス_apply_confusion_to_defender` (`handlers/move_attack.py:3524`, ON_DAMAGE_HIT)。
pub fn みわくのボイス_apply_confusion_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if !b.mon(c.defender.unwrap()).mem_turn.stat_raised {
        return HR::cont(v);
    }
    apply_confusion_to_defender(b, c, v, 1.0)
}

/// `むしくい_steal_and_use_berry` (`handlers/move_attack.py:3531`, ON_MODIFY_MOVE_DAMAGE)。
pub fn むしくい_steal_and_use_berry(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if c.substitute_damage > 0 {
        return HR::cont(v);
    }
    let def = c.defender.unwrap();
    let att = c.attacker;
    if !b.mon(def).has_item(None, false) || !b.mon(def).item.is_berry() {
        return HR::cont(v);
    }
    let will_faint = v >= b.mon(def).hp as i32;
    if !b.take_item(def, will_faint) {
        return HR::cont(v);
    }
    b.force_trigger_berry(att, false);
    HR::cont(v)
}

/// `むねんのつるぎ_drain` (`handlers/move_attack.py:3571`, ON_HIT): 与ダメの半分 (切り上げ) を回復。
pub fn むねんのつるぎ_drain(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let dmg = super::na::ma2_damage_of(&v);
    let damage = if dmg != 0 { dmg } else { c.substitute_damage };
    let heal = (damage + 1).div_euclid(2);
    let att = c.attacker;
    let heal = b.emit::<ev::OnCalcDrain>(&mut EventCtx::source(att), heal);
    b.modify_hp(att, HpDelta::Value(heal), None, HpReason::Drain);
    HR::cont(v)
}

/// `メタルバースト_check_can_use` (`handlers/move_attack.py:3619`, ON_TRY_MOVE_1)。
pub fn メタルバースト_check_can_use(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if b.mon(c.attacker).mem_turn.last_damage_taken.0 == 0 {
        return ma2_fail(b, c, "メタルバースト");
    }
    HR::cont(v)
}

/// `メタルバースト_modify_damage` (`handlers/move_attack.py:3633`): `int(last_damage_received * 1.5)`。
pub fn メタルバースト_modify_damage(b: &mut Battle, c: &mut AttackCtx, _v: i32) -> HR<i32> {
    let d = b.mon(c.attacker).mem_turn.last_damage_taken.0;
    HR::cont((d as f64 * 1.5) as i32)
}

/// `メテオビーム_boost_spa` (`handlers/move_attack.py:3652`, ON_MOVE_CHARGE): 1 ターン目に とくこう +1。
pub fn メテオビーム_boost_spa(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let att = c.attacker;
    if !b.mon(att).has_volatile(Volatile::MeteorBeam) {
        b.modify_stats(att, &[(Stat::Spa, 1)], Some(att), StatReason::None);
    }
    HR::cont(v)
}

/// `メテオビーム_charge` (`handlers/move_attack.py:3669`, ON_MOVE_CHARGE)。
pub fn メテオビーム_charge(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    charge_into_volatile(b, c, v, Volatile::MeteorBeam)
}

/// `もえつきる_fail_if_no_fire_type` (`handlers/move_attack.py:3695`, ON_TRY_ACTION)。
pub fn もえつきる_fail_if_no_fire_type(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    if !b.mon(c.attacker).has_type(Type::Fire) {
        return ma2_fail(b, c, "もえつきる_ほのおタイプなし");
    }
    HR::cont(v)
}

/// `もえつきる_remove_fire_type` (`handlers/move_attack.py:3706`, ON_DAMAGE_HIT)。
pub fn もえつきる_remove_fire_type(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let rt = &mut b.mon_mut(c.attacker).mem_switch.removed_types;
    if !rt.contains(&Type::Fire) {
        rt.push(Type::Fire);
    }
    HR::cont(v)
}

/// `もえつきる_thaw_attacker` (`handlers/move_attack.py:3717`, ON_TRY_ACTION): ほのおタイプのときだけ解凍。
pub fn もえつきる_thaw_attacker(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let mon = c.attacker;
    if b.mon(mon).ailment.name() == Ailment::Freeze && b.mon(mon).has_type(Type::Fire) {
        b.remove_ailment(mon);
    }
    HR::cont(v)
}

/// `みねうち_modify_damage` (`handlers/move_attack.py:3440`, ON_MODIFY_MOVE_DAMAGE): HP を 1 残す。
pub fn みねうち_modify_damage(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let def = c.defender.unwrap();
    let hp = b.mon(def).hp as i32;
    if hp <= 1 {
        b.mon_mut(def).mem_turn.hits_taken += 1;
        return HR::cont(0);
    }
    HR::cont(v.min(hp - 1))
}

/// `めざめるダンス_modify_type` (`handlers/move_attack.py:3604`, ON_MODIFY_MOVE_TYPE): 使用者のタイプ 1。
pub fn めざめるダンス_modify_type(b: &mut Battle, c: &mut AttackCtx, v: Type) -> HR<Type> {
    match b.mon(c.attacker).types().first() {
        Some(&t) => HR::cont(t),
        None => HR::cont(v),
    }
}

/// `メテオドライブ_disable_defender_ability` (`handlers/move_attack.py:3638`, ON_SETUP_MOVE)。
pub fn メテオドライブ_disable_defender_ability(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: (),
) -> HR<()> {
    let mon = c.defender.unwrap();
    if b.mon(mon)
        .ability
        .has_flag(AbilityFlag::MoldBreakerIgnorable)
    {
        b.add_ability_disabled_reason(mon, DisableReason::SunsteelStrike);
    }
    HR::cont(v)
}

/// `メテオドライブ_restore_defender_ability` (`handlers/move_attack.py:3646`, ON_TEARDOWN_MOVE)。
pub fn メテオドライブ_restore_defender_ability(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: (),
) -> HR<()> {
    b.remove_ability_disabled_reason(c.defender.unwrap(), DisableReason::SunsteelStrike);
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    #[test]
    fn mirror_coat_reflects_special_damage() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::MirrorCoat);
        assert_eq!(
            super::ミラーコート_check_can_use(&mut b, &mut c, true),
            HR::stop(false)
        );
        b.mon_mut(c.attacker).mem_turn.last_damage_taken = (30, Some(MoveCategory::Physical));
        assert_eq!(
            super::ミラーコート_check_can_use(&mut b, &mut c, true),
            HR::stop(false)
        );
        assert_eq!(
            super::メタルバースト_modify_damage(&mut b, &mut c, 0).value,
            45
        );
        b.mon_mut(c.attacker).mem_turn.last_damage_taken = (30, Some(MoveCategory::Special));
        assert_eq!(
            super::ミラーコート_check_can_use(&mut b, &mut c, true),
            HR::cont(true)
        );
        assert_eq!(
            super::ミラーコート_modify_damage(&mut b, &mut c, 0).value,
            60
        );
    }

    #[test]
    fn false_swipe_leaves_one_hp() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::FalseSwipe);
        let def = c.defender.unwrap();
        b.mon_mut(def).hp = 10;
        assert_eq!(super::みねうち_modify_damage(&mut b, &mut c, 50).value, 9);
        b.mon_mut(def).hp = 1;
        assert_eq!(super::みねうち_modify_damage(&mut b, &mut c, 50).value, 0);
        assert_eq!(b.mon(def).mem_turn.hits_taken, 1);
    }

    #[test]
    fn burn_up_requires_and_removes_fire() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::BurnUp);
        assert_eq!(
            super::もえつきる_fail_if_no_fire_type(&mut b, &mut c, true),
            HR::stop(false)
        );
        let mut b = battle1(Species::Charizard, Species::Snorlax);
        assert_eq!(
            super::もえつきる_fail_if_no_fire_type(&mut b, &mut c, true),
            HR::cont(true)
        );
        super::もえつきる_remove_fire_type(&mut b, &mut c, PyVal::Int(1));
        assert!(!b.mon(c.attacker).has_type(Type::Fire));
        assert!(b.mon(c.attacker).has_type(Type::Flying));
    }

    #[test]
    fn meteor_beam_boosts_then_charges() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::MeteorBeam);
        assert_eq!(
            super::メテオビーム_boost_spa(&mut b, &mut c, true),
            HR::cont(true)
        );
        assert_eq!(
            super::メテオビーム_charge(&mut b, &mut c, true),
            HR::stop(false)
        );
        assert_eq!(b.mon(c.attacker).boosts[Stat::Spa as usize], 1);
        // 2 ターン目: 上昇なし・通過
        super::メテオビーム_boost_spa(&mut b, &mut c, true);
        assert_eq!(
            super::メテオビーム_charge(&mut b, &mut c, true),
            HR::cont(true)
        );
        assert_eq!(b.mon(c.attacker).boosts[Stat::Spa as usize], 1);
    }

    #[test]
    fn misty_explosion_pays_all_hp() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::MistyExplosion);
        super::ミストバースト_pay_hp(&mut b, &mut c, ());
        assert_eq!(b.mon(c.attacker).hp, 0);
    }

    #[test]
    fn future_sight_charges_then_fails() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        b.opt.damage_roll = crate::state::DamageRoll::Max;
        let mut c = attack_ctx(&b, 0, Move::FutureSight);
        assert_eq!(
            super::みらいよち_charge(&mut b, &mut c, true),
            HR::stop(false)
        );
        let slot = b.sides[1].slots[SideField::FutureSight as usize];
        assert_eq!(slot.count, 3);
        assert!(slot.damage > 0);
        assert_eq!(
            super::みらいよち_charge(&mut b, &mut c, true),
            HR::cont(true)
        );
        assert_eq!(
            super::みらいよち_fail_check(&mut b, &mut c, true),
            HR::stop(false)
        );
    }

    #[test]
    fn mystical_fire_like_drain_rounds_up() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::BitterBlade);
        let att = c.attacker;
        b.mon_mut(att).hp = 10;
        super::むねんのつるぎ_drain(&mut b, &mut c, PyVal::Int(5));
        assert_eq!(b.mon(att).hp, 13);
    }
}
