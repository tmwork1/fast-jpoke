//! `handlers/move_attack.py`: 先頭が「ra」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

/// `ラスターカノン_lower_defender_spd` (`handlers/move_attack.py:3805`, ON_DAMAGE_HIT): 0.1 で defender の spd-1。
pub fn ラスターカノン_lower_defender_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spd, -1)], 0.1)
}

/// `ラスターパージ_lower_defender_spd` (`handlers/move_attack.py:3809`, ON_DAMAGE_HIT): 0.5 で defender の spd-1。
pub fn ラスターパージ_lower_defender_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spd, -1)], 0.5)
}

/// `リチャージ_apply` (`handlers/move_attack.py:3813`, ON_DAMAGE_HIT): 1.0 で attacker に リチャージ。
pub fn リチャージ_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_attacker(b, c, v, Volatile::Recharge, VolatileInit::default(), 1.0)
}

/// `りゅうせいぐん_sharply_lower_attacker_spa` (`handlers/move_attack.py:3822`, ON_HIT): 1.0 で attacker の spa-2。
pub fn りゅうせいぐん_sharply_lower_attacker_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spa, -2)], 1.0)
}

/// `りんごさん_lower_defender_spd` (`handlers/move_attack.py:3830`, ON_DAMAGE_HIT): 1.0 で defender の spd-1。
pub fn りんごさん_lower_defender_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spd, -1)], 1.0)
}

/// `リーフストーム_sharply_lower_attacker_spa` (`handlers/move_attack.py:3854`, ON_HIT): 1.0 で attacker の spa-2。
pub fn リーフストーム_sharply_lower_attacker_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spa, -2)], 1.0)
}

/// `ルミナコリジョン_sharply_lower_defender_spd` (`handlers/move_attack.py:3858`, ON_DAMAGE_HIT): 1.0 で defender の spd-2。
pub fn ルミナコリジョン_sharply_lower_defender_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spd, -2)], 1.0)
}

/// `れいとうパンチ_apply_freeze_to_defender` (`handlers/move_attack.py:3894`, ON_DAMAGE_HIT): 0.1 で こおり。
pub fn れいとうパンチ_apply_freeze_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Freeze, None, 0.1)
}

/// `れいとうビーム_apply_freeze_to_defender` (`handlers/move_attack.py:3898`, ON_DAMAGE_HIT): 0.1 で こおり。
pub fn れいとうビーム_apply_freeze_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Freeze, None, 0.1)
}

/// `れんごく_apply_burn_to_defender` (`handlers/move_attack.py:3902`, ON_DAMAGE_HIT): 1.0 で やけど。
pub fn れんごく_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 1.0)
}

/// `ローキック_lower_defender_spe` (`handlers/move_attack.py:3944`, ON_DAMAGE_HIT): 1.0 で defender の spe-1。
pub fn ローキック_lower_defender_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spe, -1)], 1.0)
}

/// `らいげき_apply_paralysis_to_defender` (`handlers/move_attack.py:3785`, ON_DAMAGE_HIT): 0.2 で まひ。
pub fn らいげき_apply_paralysis_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 0.2)
}

/// `らいめいげり_lower_defender_def` (`handlers/move_attack.py:3801`, ON_DAMAGE_HIT): 1.0 で defender の def-1。
pub fn らいめいげり_lower_defender_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Def, -1)], 1.0)
}

/// `りゅうのいぶき_apply_paralysis_to_defender` (`handlers/move_attack.py:3826`, ON_DAMAGE_HIT): 0.3 で まひ。
pub fn りゅうのいぶき_apply_paralysis_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 0.3)
}

/// `ロッククライム_apply_confusion_to_defender` (`handlers/move_attack.py:3939`, ON_DAMAGE_HIT): 0.2 でこんらん。
pub fn ロッククライム_apply_confusion_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_confusion_to_defender(b, c, v, 0.2)
}

/// `ライジングボルト_calc_power` (`handlers/move_attack.py:3789`, ON_MODIFY_BASE_POWER)。
pub fn ライジングボルト_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if b.terrain() == Terrain::ElectricTerrain && !b.is_floating(c.defender.unwrap()) {
        return HR::cont(v.map(|x| x * 2));
    }
    HR::cont(v)
}

/// `りんしょう_calc_power` (`handlers/move_attack.py:3834`, ON_MODIFY_BASE_POWER)。
pub fn りんしょう_calc_power(
    b: &mut Battle,
    _c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if b.round_used_turn == Some(b.turn) {
        return HR::cont(Some(120));
    }
    HR::cont(v)
}

/// `りんしょう_record_use` (`handlers/move_attack.py:3844`, ON_BEGIN_MOVE)。
pub fn りんしょう_record_use(b: &mut Battle, _c: &mut AttackCtx, v: ()) -> HR<()> {
    b.round_used_turn = Some(b.turn);
    HR::cont(v)
}

/// `レイジングブル_break_screens` (`handlers/move_attack.py:3862`, ON_HIT): 相手側の壁を解除。
pub fn レイジングブル_break_screens(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let seat = b.seat_of(c.defender.unwrap());
    for wall in [
        SideField::Reflect,
        SideField::LightScreen,
        SideField::AuroraVeil,
    ] {
        b.deactivate_side(seat, wall);
    }
    HR::cont(v)
}

/// `レイジングブル_modify_move_type` (`handlers/move_attack.py:3883`, ON_MODIFY_MOVE_TYPE)。
pub fn レイジングブル_modify_move_type(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Type,
) -> HR<Type> {
    let t = match b.mon(c.attacker).name() {
        Species::Tauros => Type::Normal,
        Species::TaurosPaldeaCombat => Type::Fighting,
        Species::TaurosPaldeaBlaze => Type::Fire,
        Species::TaurosPaldeaAqua => Type::Water,
        _ => v,
    };
    HR::cont(t)
}

/// `れんぞくぎり_apply_count` (`handlers/move_attack.py:3906`, ON_DAMAGE_HIT)。
pub fn れんぞくぎり_apply_count(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    if let Some(st) = b.mon_mut(c.attacker).get_volatile_mut(Volatile::FuryCutter) {
        if let Some(n) = st.count {
            st.count = Some((n + 1).min(3));
        }
        return HR::cont(v);
    }
    let init = VolatileInit {
        count: Some(1),
        ..Default::default()
    };
    apply_volatile_to_attacker(b, c, v, Volatile::FuryCutter, init, 1.0)
}

/// `れんぞくぎり_calc_power` (`handlers/move_attack.py:3921`, ON_MODIFY_BASE_POWER)。
pub fn れんぞくぎり_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if let Some(st) = b.mon(c.attacker).get_volatile(Volatile::FuryCutter) {
        let count = st.count.unwrap_or(0).min(2) as u32;
        return HR::cont(v.map(|x| x * 2i32.pow(count)));
    }
    HR::cont(v)
}

/// `れんぞくぎり_reset_on_miss` (`handlers/move_attack.py:3933`, ON_MISS)。
pub fn れんぞくぎり_reset_on_miss(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    b.remove_volatile(c.attacker, Volatile::FuryCutter, ReasonStr::Empty);
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    #[test]
    fn round_power_after_use() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::Round);
        assert_eq!(
            super::りんしょう_calc_power(&mut b, &mut c, Some(60)).value,
            Some(60)
        );
        super::りんしょう_record_use(&mut b, &mut c, ());
        assert_eq!(
            super::りんしょう_calc_power(&mut b, &mut c, Some(60)).value,
            Some(120)
        );
    }

    #[test]
    fn fury_cutter_counts_and_resets() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::FuryCutter);
        assert_eq!(
            super::れんぞくぎり_calc_power(&mut b, &mut c, Some(40)).value,
            Some(40)
        );
        for _ in 0..4 {
            super::れんぞくぎり_apply_count(&mut b, &mut c, PyVal::Int(1));
        }
        let st = b
            .mon(c.attacker)
            .get_volatile(Volatile::FuryCutter)
            .unwrap();
        assert_eq!(st.count, Some(3));
        assert_eq!(
            super::れんぞくぎり_calc_power(&mut b, &mut c, Some(40)).value,
            Some(160)
        );
        super::れんぞくぎり_reset_on_miss(&mut b, &mut c, ());
        assert!(!b.mon(c.attacker).has_volatile(Volatile::FuryCutter));
    }

    #[test]
    fn raging_bull_type_by_form_and_breaks_screens() {
        let mut b = battle1(Species::TaurosPaldeaBlaze, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::RagingBull);
        assert_eq!(
            super::レイジングブル_modify_move_type(&mut b, &mut c, Type::Normal).value,
            Type::Fire
        );
        b.activate_side(1, SideField::Reflect, 5);
        super::レイジングブル_break_screens(&mut b, &mut c, PyVal::Int(1));
        assert!(!b.sides[1].slots[SideField::Reflect as usize].is_active());
    }

    #[test]
    fn rising_voltage_needs_electric_terrain() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::RisingVoltage);
        assert_eq!(
            super::ライジングボルト_calc_power(&mut b, &mut c, Some(70)).value,
            Some(70)
        );
        b.set_terrain(Terrain::ElectricTerrain, 5);
        assert_eq!(
            super::ライジングボルト_calc_power(&mut b, &mut c, Some(70)).value,
            Some(140)
        );
    }
}
