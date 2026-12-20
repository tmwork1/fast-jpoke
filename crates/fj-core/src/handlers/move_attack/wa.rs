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

/// `ワイドブレイカー_lower_defender_atk` (`handlers/move_attack.py:3962`, ON_DAMAGE_HIT): 1.0 で defender の atk-1。
pub fn ワイドブレイカー_lower_defender_atk(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Atk, -1)], 1.0)
}

/// `ワイルドボルト_recoil` (`handlers/move_attack.py:3966`, ON_HIT): 反動 1/4。
pub fn ワイルドボルト_recoil(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    super::na::ma2_recoil(b, c, v, 1.0 / 4.0)
}

/// `ワンダースチーム_apply_confusion_to_defender` (`handlers/move_attack.py:3988`, ON_DAMAGE_HIT): 0.2 でこんらん。
pub fn ワンダースチーム_apply_confusion_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_confusion_to_defender(b, c, v, 0.2)
}

/// `ワイドフォース_calc_power` (`handlers/move_attack.py:3948`, ON_CALC_POWER_MODIFIER)。
pub fn ワイドフォース_calc_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if b.terrain() == Terrain::PsychicTerrain && !b.is_floating(c.attacker) {
        return HR::cont(apply_fixed_modifier(v as i64, 6144) as i32);
    }
    HR::cont(v)
}
