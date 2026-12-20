//! `handlers/item.py`: 先頭が「ya」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

use super::common::*;

/// `ヤタピのみ_boost_spatk` (`handlers/item.py:2047`)。
pub fn ヤタピのみ_boost_spatk(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    _boost_on_quarter_hp(b, c, v, Stat::Spa, 1)
}

/// `ヤチェのみ_modify_super_effective_damage` (`:2052`)。
pub fn ヤチェのみ_modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_super_effective_damage(b, c, v, Type::Ice, 0.5, true)
}

/// `やわらかいすな_modify_power_by_type` (`:2056`)。
pub fn やわらかいすな_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Ground, 4915)
}

/// `ゆきだま_boost_attack_on_ice_hit` (`:2060`)。
pub fn ゆきだま_boost_attack_on_ice_hit(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    _boost_stat_on_type_hit(b, c, v, Type::Ice, &[(Stat::Atk, 1)])
}

/// `ようせいのハネ_modify_power_by_type` (`:2065`)。
pub fn ようせいのハネ_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Fairy, 4915)
}

/// `ヨプのみ_modify_super_effective_damage` (`:2069`)。
pub fn ヨプのみ_modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_super_effective_damage(b, c, v, Type::Fighting, 0.5, true)
}

/// `ヨロギのみ_modify_super_effective_damage` (`:2073`)。
pub fn ヨロギのみ_modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_super_effective_damage(b, c, v, Type::Rock, 0.5, true)
}
