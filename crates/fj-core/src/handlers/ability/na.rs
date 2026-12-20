//! `handlers/ability.py`: 先頭が「na」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;
use crate::state::AbilityStateKind;

use super::a::ab1_shared::*;
use super::common::_announce_ability_triggered;

/// `ナイトメア_damage_sleeping_foe` (`handlers/ability.py:3040`)。
pub fn ナイトメア_damage_sleeping_foe(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    let foe = b.foe(mon);
    if b.mon(foe).ailment.id.data().is_sleep
        && b.modify_hp(foe, HpDelta::Ratio(-1.0 / 8.0), None, HpReason::None) != 0
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `なまけ_init` (`:3052`)。
pub fn なまけ_init(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    b.mon_mut(mon).ability.state = AbilityStateKind::CanAct;
    HR::cont(v)
}

/// `なまけ_try_action` (`:3058`)。
pub fn なまけ_try_action(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let mon = c.attacker;
    if b.mon(mon).ability.state == AbilityStateKind::SkipNext {
        b.mon_mut(mon).ability.state = AbilityStateKind::CanAct;
        log_failure(b, c, LogCode::ActionBlocked, ReasonStr::Static("なまけ"));
        return HR::stop(false);
    }
    b.mon_mut(mon).ability.state = AbilityStateKind::SkipNext;
    HR::cont(v)
}

/// `にげあし_ignore_trapped` (`:3072`)。
pub fn にげあし_ignore_trapped(_b: &mut Battle, _c: &mut EventCtx, _v: bool) -> HR<bool> {
    HR::stop(false)
}

/// `ぬめぬめ_lower_spd_on_contact` (`:3080`)。
pub fn ぬめぬめ_lower_spd_on_contact(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    if b.is_contact_reaction(c) {
        let def = c.defender.expect("defender が無い");
        if !b
            .modify_stats(c.attacker, &[(Stat::Spe, -1)], Some(def), StatReason::None)
            .is_empty()
        {
            _announce_ability_triggered(b, def);
        }
    }
    HR::cont(v)
}

/// `ねつこうかん_boost_atk_on_fire` (`:3092`)。
pub fn ねつこうかん_boost_atk_on_fire(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    if c.mv.ty != Type::Fire {
        return HR::cont(v);
    }
    let def = c.defender.expect("defender が無い");
    if b
        .modify_stats(def, &[(Stat::Atk, 1)], Some(c.attacker), StatReason::None)
        .is_empty()
    {
        return HR::cont(v);
    }
    _announce_ability_triggered(b, def);
    HR::cont(v)
}

/// `ねつこうかん_cure_burn_on_enable` (`:3109`)。
pub fn ねつこうかん_cure_burn_on_enable(b: &mut Battle, c: &mut EventCtx, _v: ()) -> HR<()> {
    _cure_ailment_on_enable(b, c, &[Ailment::Burn])
}

/// `ねつぼうそう_modify_power` (`:3117`)。
pub fn ねつぼうそう_modify_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if b.mon(c.attacker).has_ailment(&[Ailment::Burn]) && c.mv.category == MoveCategory::Special
    {
        v = apply_fixed_modifier(v as i64, 6144) as i32;
    }
    HR::cont(v)
}

/// `ねんちゃく_prevent_item_change` (`:3127`)。
pub fn ねんちゃく_prevent_item_change(b: &mut Battle, c: &mut EventCtx, v: bool) -> HR<bool> {
    if c.dry_run || c.ignore_sticky_hold {
        return HR::cont(v);
    }
    if c.source != c.target {
        _announce_ability_triggered(b, c.target.expect("target が無い"));
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `のろわれボディ_maybe_disable_move` (`:3143`): [R] 毎回 `random()`。
pub fn のろわれボディ_maybe_disable_move(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if b.rng().random() < 0.3 {
        let def = c.defender;
        let init = VolatileInit {
            source: def,
            move_name: Some(c.mv.id),
            ..Default::default()
        };
        if b.apply_volatile(c.attacker, Volatile::Disable, init) {
            _announce_ability_triggered(b, def.expect("defender が無い"));
        }
    }
    HR::cont(v)
}

/// `ノーガード_guarantee_hit` (`:3161`)。
pub fn ノーガード_guarantee_hit(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if v.is_some() {
        let def = c.defender.expect("defender が無い");
        if b.mon(c.attacker).ability.name() == Ability::NoGuard
            || b.mon(def).ability.name() == Ability::NoGuard
        {
            return HR::stop(None);
        }
    }
    HR::cont(v)
}

/// `ノーマルスキン_boost_power` (`:3177`)。
pub fn ノーマルスキン_boost_power(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if !matches!(
        c.mv.id.data().type_,
        Type::None | Type::Normal | Type::Stellar
    ) {
        v = apply_fixed_modifier(v as i64, 4915) as i32;
    }
    HR::cont(v)
}

/// `ノーマルスキン_modify_move_type` (`:3184`)。
pub fn ノーマルスキン_modify_move_type(_b: &mut Battle, _c: &mut AttackCtx, v: Type) -> HR<Type> {
    if !matches!(v, Type::None | Type::Normal | Type::Stellar) {
        return HR::cont(Type::Normal);
    }
    HR::cont(v)
}
