//! `handlers/move_attack.py`: 先頭が「wa」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

/// `わるあがき_self_damage` (`handlers/move_attack.py:3970`): 最大 HP の 1/4 (五捨五超入、最低 1) を
/// reason="self_cost" で受ける。値は相手への実ダメージのまま返す。
pub fn わるあがき_self_damage(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let att = c.attacker;
    let recoil = round_half_down(b.mon(att).max_hp() as f64 / 4.0).max(1) as i32;
    b.modify_hp(att, HpDelta::Value(-recoil), Some(att), HpReason::SelfCost);
    HR::cont(v)
}
