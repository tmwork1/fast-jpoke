//! `handlers/move_status.py`: 先頭が「wa」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

/// `ワイドガード_apply` (`handlers/move_status.py:3370`)。
pub fn ワイドガード_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_attacker(b, c, v, Volatile::WideGuard, VolatileInit::default(), 1.0)
}

/// `わたほうし_lower_defender_spe` (`:3380`)。
pub fn わたほうし_lower_defender_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spe, -2)], 1.0)
}

/// `わるだくみ_boost_attacker_spa` (`:3385`)。
pub fn わるだくみ_boost_attacker_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spa, 2)], 1.0)
}

/// `ワンダールーム_activate_global_field` (`:3389`): 有効なら解除、無効なら 5 ターン。
pub fn ワンダールーム_activate_global_field(
    b: &mut Battle,
    _c: &mut AttackCtx,
    _v: PyVal,
) -> HR<PyVal> {
    if b.field_count(Field::WonderRoom, None) > 0 {
        return HR::cont(PyVal::Bool(b.deactivate_global(GlobalField::WonderRoom)));
    }
    HR::cont(PyVal::Bool(b.activate_global(GlobalField::WonderRoom, 5)))
}
