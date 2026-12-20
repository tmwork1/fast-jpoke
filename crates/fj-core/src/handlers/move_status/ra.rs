//! `handlers/move_status.py`: 先頭が「ra」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

/// `リサイクル_can_apply` (`handlers/move_status.py:3324`): 持ち物あり or 失った道具なしで失敗。
pub fn リサイクル_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let m = b.mon(c.attacker);
    if m.has_item(None, false) || m.mem_battle.last_lost_item == Item::None {
        let p = Payload::Failure {
            mv: Some(c.mv.id),
            reason: ReasonStr::Static("リサイクル"),
        };
        b.log(LogSrc::Mon(c.attacker), LogCode::MoveFailed, p);
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `リサイクル_restore_item` (`:3341`)。
pub fn リサイクル_restore_item(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    let item = b.mon(mon).mem_battle.last_lost_item;
    b.gain_item(mon, item);
    HR::cont(v)
}

/// `リフレクター_set_side_field` (`:3348`)。
pub fn リフレクター_set_side_field(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let att = c.attacker;
    if !b.apply_side(att.seat(), SideField::Reflect, 5, Some(att)) {
        return HR::stop(PyVal::Bool(false));
    }
    HR::cont(v)
}

/// `りゅうのまい_boost_attacker_atk_spe` (`:3356`)。
pub fn りゅうのまい_boost_attacker_atk_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Atk, 1), (Stat::Spe, 1)], 1.0)
}

/// `ロックオン_apply` (`:3361`): count=2。
pub fn ロックオン_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let init = VolatileInit {
        count: Some(2),
        ..Default::default()
    };
    apply_volatile_to_attacker(b, c, v, Volatile::LockOn, init, 1.0)
}

/// `ロックカット_boost_attacker_spe` (`:3366`)。
pub fn ロックカット_boost_attacker_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spe, 2)], 1.0)
}
