//! `handlers/move_attack.py`: 先頭が「ha」行の関数。

use super::common::_is_sheer_force_blocked;
use super::na::{ma2_fail, ma2_rainy, ma2_sunny};
#[allow(unused_imports)]
use crate::handlers::prelude::*;

/// `はいよるいちげき_lower_defender_spa` (`handlers/move_attack.py:2636`, ON_DAMAGE_HIT): 1.0 で defender の spa-1。
pub fn はいよるいちげき_lower_defender_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spa, -1)], 1.0)
}

/// `はがねのつばさ_boost_attacker_def` (`handlers/move_attack.py:2640`, ON_HIT): 0.1 で attacker の def+1。
pub fn はがねのつばさ_boost_attacker_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Def, 1)], 0.1)
}

/// `はめつのひかり_recoil` (`handlers/move_attack.py:2785`, ON_HIT): 反動 1/2。
pub fn はめつのひかり_recoil(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    super::na::ma2_recoil(b, c, v, 1.0 / 2.0)
}

/// `はやてがえし_apply_flinch` (`handlers/move_attack.py:2789`, ON_DAMAGE_HIT): 1.0 で defender に ひるみ。
pub fn はやてがえし_apply_flinch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 1.0)
}

/// `ばかぢから_lower_attacker_atk_def` (`handlers/move_attack.py:2848`, ON_HIT): 1.0 で attacker の atk-1, def-1。
pub fn ばかぢから_lower_attacker_atk_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Atk, -1), (Stat::Def, -1)], 1.0)
}

/// `ばくれつパンチ_apply_confusion_to_defender` (`handlers/move_attack.py:2852`, ON_DAMAGE_HIT): 1.0 でこんらん。
pub fn ばくれつパンチ_apply_confusion_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_confusion_to_defender(b, c, v, 1.0)
}

/// `バリアーラッシュ_boost_attacker_def` (`handlers/move_attack.py:2861`, ON_HIT): 1.0 で attacker の def+1。
pub fn バリアーラッシュ_boost_attacker_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Def, 1)], 1.0)
}

/// `バークアウト_lower_defender_spa` (`handlers/move_attack.py:2866`, ON_DAMAGE_HIT): 1.0 で defender の spa-1。
pub fn バークアウト_lower_defender_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spa, -1)], 1.0)
}

/// `パラボラチャージ_drain` (`handlers/move_attack.py:2874`, ON_HIT): 与ダメの 0.5 を回復。
pub fn パラボラチャージ_drain(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    super::na::ma2_drain(b, c, v, 0.5)
}

/// `ひゃっきやこう_apply_burn_to_defender` (`handlers/move_attack.py:2922`, ON_DAMAGE_HIT): 0.3 で やけど。
pub fn ひゃっきやこう_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.3)
}

/// `ひやみず_lower_defender_atk` (`handlers/move_attack.py:2933`, ON_DAMAGE_HIT): 1.0 で defender の atk-1。
pub fn ひやみず_lower_defender_atk(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Atk, -1)], 1.0)
}

/// `ひょうざんおろし_apply_flinch` (`handlers/move_attack.py:2937`, ON_DAMAGE_HIT): 0.3 で defender に ひるみ。
pub fn ひょうざんおろし_apply_flinch(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.3)
}

/// `びりびりちくちく_apply_flinch` (`handlers/move_attack.py:2946`, ON_DAMAGE_HIT): 0.3 で defender に ひるみ。
pub fn びりびりちくちく_apply_flinch(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.3)
}

/// `ふぶき_apply_freeze_to_defender` (`handlers/move_attack.py:3091`, ON_DAMAGE_HIT): 0.1 で こおり。
pub fn ふぶき_apply_freeze_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Freeze, None, 0.1)
}

/// `フレアソング_boost_attacker_spa` (`handlers/move_attack.py:3129`, ON_HIT): 1.0 で attacker の spa+1。
pub fn フレアソング_boost_attacker_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spa, 1)], 1.0)
}

/// `フレアドライブ_apply_burn_to_defender` (`handlers/move_attack.py:3133`, ON_DAMAGE_HIT): 0.1 で やけど。
pub fn フレアドライブ_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.1)
}

/// `フレアドライブ_recoil` (`handlers/move_attack.py:3137`, ON_HIT): 反動 1/3。
pub fn フレアドライブ_recoil(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    super::na::ma2_recoil(b, c, v, 1.0 / 3.0)
}

/// `フレアドライブ_thaw_attacker` (`handlers/move_attack.py:3141`, ON_TRY_ACTION): こおりなら解凍。
pub fn フレアドライブ_thaw_attacker(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    super::na::ma2_thaw(b, c, v)
}

/// `ふんえん_apply_burn_to_defender` (`handlers/move_attack.py:3155`, ON_DAMAGE_HIT): 0.3 で やけど。
pub fn ふんえん_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.3)
}

/// `ぶちかまし_lower_attacker_def_spd` (`handlers/move_attack.py:3207`, ON_HIT): 1.0 で attacker の def-1, spd-1。
pub fn ぶちかまし_lower_attacker_def_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Def, -1), (Stat::Spd, -1)], 1.0)
}

/// `ブレイククロー_lower_defender_def` (`handlers/move_attack.py:3221`, ON_DAMAGE_HIT): 0.5 で defender の def-1。
pub fn ブレイククロー_lower_defender_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Def, -1)], 0.5)
}

/// `ブレイズキック_apply_burn_to_defender` (`handlers/move_attack.py:3225`, ON_DAMAGE_HIT): 0.1 で やけど。
pub fn ブレイズキック_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.1)
}

/// `ブレイブバード_recoil` (`handlers/move_attack.py:3229`, ON_HIT): 反動 1/3。
pub fn ブレイブバード_recoil(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    super::na::ma2_recoil(b, c, v, 1.0 / 3.0)
}

/// `ヘドロウェーブ_apply_poison_to_defender` (`handlers/move_attack.py:3273`, ON_DAMAGE_HIT): 0.1 で どく。
pub fn ヘドロウェーブ_apply_poison_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Poison, None, 0.1)
}

/// `ヘドロばくだん_apply_poison_to_defender` (`handlers/move_attack.py:3281`, ON_DAMAGE_HIT): 0.3 で どく。
pub fn ヘドロばくだん_apply_poison_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Poison, None, 0.3)
}

/// `ほうでん_apply_paralysis_to_defender` (`handlers/move_attack.py:3301`, ON_DAMAGE_HIT): 0.3 で まひ。
pub fn ほうでん_apply_paralysis_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 0.3)
}

/// `ほっぺすりすり_apply_paralysis_to_defender` (`handlers/move_attack.py:3324`, ON_DAMAGE_HIT): 1.0 で まひ。
pub fn ほっぺすりすり_apply_paralysis_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 1.0)
}

/// `ほのおのキバ_apply_burn_to_defender` (`handlers/move_attack.py:3328`, ON_DAMAGE_HIT): 0.1 で やけど。
pub fn ほのおのキバ_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.1)
}

/// `ほのおのキバ_apply_flinch` (`handlers/move_attack.py:3332`, ON_DAMAGE_HIT): 0.1 で defender に ひるみ。
pub fn ほのおのキバ_apply_flinch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.1)
}

/// `ほのおのパンチ_apply_burn_to_defender` (`handlers/move_attack.py:3336`, ON_DAMAGE_HIT): 0.1 で やけど。
pub fn ほのおのパンチ_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.1)
}

/// `ほのおのまい_boost_attacker_spa` (`handlers/move_attack.py:3340`, ON_HIT): 0.5 で attacker の spa+1。
pub fn ほのおのまい_boost_attacker_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spa, 1)], 0.5)
}

/// `ほのおのムチ_lower_defender_def` (`handlers/move_attack.py:3344`, ON_DAMAGE_HIT): 1.0 で defender の def-1。
pub fn ほのおのムチ_lower_defender_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Def, -1)], 1.0)
}

/// `ぼうふう_apply_confusion_to_defender` (`handlers/move_attack.py:3360`, ON_DAMAGE_HIT): 0.3 でこんらん。
pub fn ぼうふう_apply_confusion_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_confusion_to_defender(b, c, v, 0.3)
}

/// `ボルテッカー_apply_paralysis_to_defender` (`handlers/move_attack.py:3365`, ON_DAMAGE_HIT): 0.1 で まひ。
pub fn ボルテッカー_apply_paralysis_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 0.1)
}

/// `ボルテッカー_recoil` (`handlers/move_attack.py:3369`, ON_HIT): 反動 1/3。
pub fn ボルテッカー_recoil(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    super::na::ma2_recoil(b, c, v, 1.0 / 3.0)
}

/// `ハイドロスチーム_thaw_attacker` (`handlers/move_attack.py:2622`, ON_TRY_ACTION): こおりなら解凍。
pub fn ハイドロスチーム_thaw_attacker(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    super::na::ma2_thaw(b, c, v)
}

/// `はっけい_apply_paralysis_to_defender` (`handlers/move_attack.py:2733`, ON_DAMAGE_HIT): 0.3 で まひ。
pub fn はっけい_apply_paralysis_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 0.3)
}

/// `はるのあらし_lower_defender_atk` (`handlers/move_attack.py:2835`, ON_DAMAGE_HIT): 0.3 で defender の atk-1。
pub fn はるのあらし_lower_defender_atk(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Atk, -1)], 0.3)
}

/// `バブルこうせん_lower_defender_spe` (`handlers/move_attack.py:2857`, ON_DAMAGE_HIT): 0.1 で defender の spe-1。
pub fn バブルこうせん_lower_defender_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spe, -1)], 0.1)
}

/// `バーンアクセル_apply_burn_to_defender` (`handlers/move_attack.py:2870`, ON_DAMAGE_HIT): 0.3 で やけど。
pub fn バーンアクセル_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.3)
}

/// `ひのこ_apply_burn_to_defender` (`handlers/move_attack.py:2918`, ON_DAMAGE_HIT): 0.1 で やけど。
pub fn ひのこ_apply_burn_to_defender(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.1)
}

/// `ふみつけ_apply_flinch` (`handlers/move_attack.py:3095`, ON_DAMAGE_HIT): 0.3 で defender に ひるみ。
pub fn ふみつけ_apply_flinch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.3)
}

/// `フリーズボルト_apply_paralysis_to_defender` (`handlers/move_attack.py:3121`, ON_DAMAGE_HIT): 0.3 で まひ。
pub fn フリーズボルト_apply_paralysis_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 0.3)
}

/// `フルールカノン_sharply_lower_attacker_spa` (`handlers/move_attack.py:3125`, ON_HIT): 1.0 で attacker の spa-2。
pub fn フルールカノン_sharply_lower_attacker_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spa, -2)], 1.0)
}

/// `Vジェネレート_lower_attacker_def_spd_spe` (`handlers/move_attack.py:3173`, ON_HIT): 1.0 で attacker の def-1, spd-1, spe-1。
pub fn Vジェネレート_lower_attacker_def_spd_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(
        b,
        c,
        v,
        &[(Stat::Def, -1), (Stat::Spd, -1), (Stat::Spe, -1)],
        1.0,
    )
}

/// `ヘドロこうげき_apply_poison_to_defender` (`handlers/move_attack.py:3277`, ON_DAMAGE_HIT): 0.3 で どく。
pub fn ヘドロこうげき_apply_poison_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Poison, None, 0.3)
}

/// `ホイールスピン_sharply_lower_attacker_spe` (`handlers/move_attack.py:3297`, ON_HIT): 1.0 で attacker の spe-2。
pub fn ホイールスピン_sharply_lower_attacker_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spe, -2)], 1.0)
}

/// `ポイズンアクセル_apply_poison_to_defender` (`handlers/move_attack.py:3373`, ON_DAMAGE_HIT): 0.3 で どく。
pub fn ポイズンアクセル_apply_poison_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Poison, None, 0.3)
}

/// `ポイズンテール_apply_poison_to_defender` (`handlers/move_attack.py:3377`, ON_DAMAGE_HIT): 0.1 で どく。
pub fn ポイズンテール_apply_poison_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Poison, None, 0.1)
}

// ---------------------------------------------------------------------------
// 手書き分
// ---------------------------------------------------------------------------

/// `はきだす_apply_after` (`handlers/move_attack.py:2644`, ON_END_MOVE): たくわえ分のランクを戻して解除。
pub fn はきだす_apply_after(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    if b.mx.action_success == Some(false) {
        return HR::cont(v);
    }
    let mon = c.attacker;
    let Some(st) = b.mon(mon).get_volatile(Volatile::Stockpile) else {
        return HR::cont(v);
    };
    let count = st.count.unwrap_or(0);
    if count == 0 {
        return HR::cont(v);
    }
    let n = -(count as i8);
    b.modify_stats(
        mon,
        &[(Stat::Def, n), (Stat::Spd, n)],
        Some(mon),
        StatReason::None,
    );
    b.remove_volatile(mon, Volatile::Stockpile, ReasonStr::Empty);
    HR::cont(v)
}

/// `はきだす_calc_power` (`handlers/move_attack.py:2668`, ON_MODIFY_BASE_POWER): たくわえ回数 × 100。
pub fn はきだす_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    _v: Option<i32>,
) -> HR<Option<i32>> {
    let count = b
        .mon(c.attacker)
        .get_volatile(Volatile::Stockpile)
        .map_or(0, |s| s.count.unwrap_or(0) as i32);
    HR::cont(Some(count * 100))
}

/// `はきだす_check_can_use` (`handlers/move_attack.py:2675`, ON_TRY_MOVE_1)。
pub fn はきだす_check_can_use(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let st = b.mon(c.attacker).get_volatile(Volatile::Stockpile);
    // jpoke: `volatiles["たくわえる"].count == 0` (None は 0 と等しくない)。
    if st.is_none_or(|s| s.count == Some(0)) {
        return ma2_fail(b, c, "はきだす");
    }
    HR::cont(v)
}

/// `はたきおとす_power` (`handlers/move_attack.py:2690`, ON_CALC_POWER_MODIFIER): 除去可能なアイテム持ちに 1.5 倍。
pub fn はたきおとす_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let def = c.defender.unwrap();
    if b.mon(def).has_item(None, false)
        && b.can_change_item(def, Some(c.attacker), true, false, false)
    {
        return HR::cont(apply_fixed_modifier(v as i64, 6144) as i32);
    }
    HR::cont(v)
}

/// `はたきおとす_remove_item` (`handlers/move_attack.py:2723`, ON_DAMAGE_HIT): track_loss=False で除去。
pub fn はたきおとす_remove_item(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    b.remove_item(c.defender.unwrap(), Some(c.attacker), false);
    HR::cont(v)
}

/// 相手が未行動なら (席, 予約コマンドの技) を返す (`_はやてがえし_can_apply` / `_ふいうち系_can_apply` 共通部)。
fn ma2_defender_reserved_move(b: &mut Battle, c: &AttackCtx) -> Option<ActiveMove> {
    let def = c.defender.unwrap();
    let seat = b.seat_of(def);
    if !b.state(seat).command_reserved() {
        return None;
    }
    let cmd = b.state(seat).next_command().unwrap();
    Some(b.resolve_move_at(seat, cmd))
}

/// `_はやてがえし_can_apply` (`handlers/move_attack.py:2793`)。
fn ma2_hayategaeshi_can_apply(b: &mut Battle, c: &AttackCtx) -> bool {
    let Some(mv) = ma2_defender_reserved_move(b, c) else {
        return false;
    };
    if !mv.is_attack() {
        return false;
    }
    let priority = b.calc_move_priority(c.defender.unwrap(), &mv);
    !(priority <= 0 || priority > c.mv.id.data().priority as i32)
}

/// `はやてがえし_try_move` (`handlers/move_attack.py:2821`, ON_TRY_MOVE_1)。
pub fn はやてがえし_try_move(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if !ma2_hayategaeshi_can_apply(b, c) {
        return ma2_fail(b, c, "はやてがえし");
    }
    HR::cont(v)
}

/// `ハードプレス_calc_power` (`handlers/move_attack.py:2839`): `max(1, 100*hp//max_hp)`。
pub fn ハードプレス_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    _v: Option<i32>,
) -> HR<Option<i32>> {
    let d = b.mon(c.defender.unwrap());
    HR::cont(Some((100 * d.hp as i32 / d.max_hp() as i32).max(1)))
}

/// `ひけんちえなみ_set_spikes` (`handlers/move_attack.py:2880`, ON_HIT): 相手陣営にまきびし 1 層。
pub fn ひけんちえなみ_set_spikes(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    if _is_sheer_force_blocked(b, c) {
        return HR::cont(v);
    }
    let seat = b.seat_of(c.defender.unwrap());
    b.activate_side(seat, SideField::Spikes, 1);
    HR::cont(v)
}

/// `_weight_ratio_to_power` (`handlers/move_attack.py:2896`)。
fn ma2_weight_ratio_to_power(aw: f64, dw: f64) -> i32 {
    if dw <= 0.0 {
        return 40;
    }
    let r = aw / dw;
    if r >= 5.0 {
        120
    } else if r >= 4.0 {
        100
    } else if r >= 3.0 {
        80
    } else if r >= 2.0 {
        60
    } else {
        40
    }
}

/// `ひゃっきやこう_double_power_when_ailment` (`handlers/move_attack.py:2926`): 相手が状態異常なら 2 倍。
pub fn ひゃっきやこう_double_power_when_ailment(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if b.mon(c.defender.unwrap()).ailment.is_active() {
        return HR::cont(v.map(|x| x * 2));
    }
    HR::cont(v)
}

/// `ヒートスタンプ_calc_power` (`handlers/move_attack.py:2941`): 体重比。
pub fn ヒートスタンプ_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    _v: Option<i32>,
) -> HR<Option<i32>> {
    let aw = b.mon(c.attacker).weight();
    let dw = b.mon(c.defender.unwrap()).weight();
    HR::cont(Some(ma2_weight_ratio_to_power(aw, dw)))
}

/// `ヘビーボンバー_calc_power` (`handlers/move_attack.py:3285`): 体重比。
pub fn ヘビーボンバー_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    _v: Option<i32>,
) -> HR<Option<i32>> {
    let aw = b.mon(c.attacker).weight();
    let dw = b.mon(c.defender.unwrap()).weight();
    HR::cont(Some(ma2_weight_ratio_to_power(aw, dw)))
}

/// `ふいうち_try_move` (`handlers/move_attack.py:2972`, ON_TRY_MOVE_1)。
pub fn ふいうち_try_move(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let ok = ma2_defender_reserved_move(b, c).is_some_and(|m| m.is_attack());
    if !ok {
        return ma2_fail(b, c, "ふいうち");
    }
    HR::cont(v)
}

/// `フェイタルクロー_apply_ailment_to_defender` (`handlers/move_attack.py:2987`, ON_DAMAGE_HIT): 単一乱数で どく/まひ/ねむり。
pub fn フェイタルクロー_apply_ailment_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let base = b.resolve_secondary_chance(c, 0.3, AtkRole::Defender);
    let r = b.rng().random();
    let a = if r < base / 3.0 {
        Ailment::Poison
    } else if r < base * 2.0 / 3.0 {
        Ailment::Paralysis
    } else if r < base {
        Ailment::Sleep
    } else {
        return HR::cont(v);
    };
    let opts = AilmentOpts {
        source: Some(c.attacker),
        ..Default::default()
    };
    HR::cont(PyVal::Bool(b.apply_ailment(c.defender.unwrap(), a, opts)))
}

/// `_FAINT_REMOVE_VOLATILES` (`handlers/move_attack.py:3006`)。みきり は揮発状態として存在しない (has_volatile 常に偽) ため除外。
const _FAINT_REMOVE_VOLATILES: [Volatile; 8] = [
    Volatile::Protect,
    Volatile::BanefulBunker,
    Volatile::KingsShield,
    Volatile::SpikyShield,
    Volatile::SilkTrap,
    Volatile::BurningBulwark,
    Volatile::QuickGuard,
    Volatile::WideGuard,
];

/// `フェイント_remove_protect` (`handlers/move_attack.py:3013`, ON_HIT)。
pub fn フェイント_remove_protect(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let def = c.defender.unwrap();
    for vol in _FAINT_REMOVE_VOLATILES {
        if b.mon(def).has_volatile(vol) {
            b.remove_volatile(def, vol, ReasonStr::Empty);
            let p = Payload::Volatile {
                volatile: vol,
                source: None,
                reason: ReasonStr::Static("フェイント"),
            };
            b.log(LogSrc::Mon(def), LogCode::VolatileRemoved, p);
        }
    }
    HR::cont(v)
}

/// `フォトンゲイザー_disable_defender_ability` (`handlers/move_attack.py:3027`, ON_SETUP_MOVE)。
pub fn フォトンゲイザー_disable_defender_ability(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: (),
) -> HR<()> {
    let mon = c.defender.unwrap();
    if b.mon(mon)
        .ability
        .has_flag(AbilityFlag::MoldBreakerIgnorable)
    {
        b.add_ability_disabled_reason(mon, DisableReason::PhotonGeyser);
    }
    HR::cont(v)
}

/// `フォトンゲイザー_modify_move_category` (`handlers/move_attack.py:3035`): ランク補正込み A > C なら物理。
pub fn フォトンゲイザー_modify_move_category(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: MoveCategory,
) -> HR<MoveCategory> {
    let m = b.mon(c.attacker);
    let ranked = |s: Stat| (m.stats[s as usize] as f64 * m.rank_modifier(s)) as i64;
    if ranked(Stat::Atk) > ranked(Stat::Spa) {
        return HR::cont(MoveCategory::Physical);
    }
    HR::cont(v)
}

/// `フォトンゲイザー_restore_defender_ability` (`handlers/move_attack.py:3043`, ON_TEARDOWN_MOVE)。
pub fn フォトンゲイザー_restore_defender_ability(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: (),
) -> HR<()> {
    b.remove_ability_disabled_reason(c.defender.unwrap(), DisableReason::PhotonGeyser);
    HR::cont(v)
}

/// ふくろだたき: 選出のうち生存かつ状態異常でない個体 (team 添字)。
fn ma2_beat_up_participants(b: &Battle, att: MonRef) -> arrayvec::ArrayVec<u8, 6> {
    let st = b.state(b.seat_of(att));
    st.selection()
        .iter()
        .copied()
        .filter(|&i| {
            let m = &st.team[i as usize];
            m.alive() && !m.ailment.is_active()
        })
        .collect()
}

/// `ふくろだたき_calc_power` (`handlers/move_attack.py:3049`, ON_MODIFY_BASE_POWER): 参加者の A 種族値 // 10 + 5。
pub fn ふくろだたき_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    _v: Option<i32>,
) -> HR<Option<i32>> {
    let att = c.attacker;
    let ps = ma2_beat_up_participants(b, att);
    let mon = if ps.is_empty() {
        b.mon(att)
    } else {
        let i = (c.hit_index as usize - 1).min(ps.len() - 1);
        &b.state(b.seat_of(att)).team[ps[i] as usize]
    };
    let base_atk = if matches!(mon.name(), Species::Wishiwashi | Species::WishiwashiSchool) {
        Species::Wishiwashi.data().base[1] as i32
    } else {
        mon.base[1] as i32
    };
    HR::cont(Some(base_atk / 10 + 5))
}

/// `ふくろだたき_hit_count` (`handlers/move_attack.py:3073`, ON_MODIFY_HIT_COUNT)。
pub fn ふくろだたき_hit_count(b: &mut Battle, c: &mut AttackCtx, _v: i32) -> HR<i32> {
    HR::cont((ma2_beat_up_participants(b, c.attacker).len() as i32).max(1))
}

/// `ふぶき_accuracy` (`handlers/move_attack.py:3081`, ON_MODIFY_ACCURACY): ゆきなら必中。
pub fn ふぶき_accuracy(b: &mut Battle, c: &mut AttackCtx, v: Option<i32>) -> HR<Option<i32>> {
    if b.weather_for(c.defender.unwrap()) == Weather::Snow {
        return HR::cont(None);
    }
    HR::cont(v)
}

/// `フライングプレス_add_flying_type` (`handlers/move_attack.py:3099`, ON_CALC_DEF_TYPE_MODIFIER)。
pub fn フライングプレス_add_flying_type(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    let mut v = v;
    for t in b.mon(c.defender.unwrap()).types() {
        let rate = Type::Flying.effectiveness_against(t);
        v = (v as f64 * rate) as i32;
    }
    HR::cont(v)
}

/// `フリーズドライ_water_effectiveness` (`handlers/move_attack.py:3112`): みずタイプに 4 倍補正。
pub fn フリーズドライ_water_effectiveness(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if b.mon(c.defender.unwrap()).types().contains(&Type::Water) {
        return HR::cont(apply_fixed_modifier(v as i64, 16384) as i32);
    }
    HR::cont(v)
}

/// `ふんか_calc_power` (`handlers/move_attack.py:3159`): `max(1, 150*hp//max_hp)`。
pub fn ふんか_calc_power(b: &mut Battle, c: &mut AttackCtx, _v: Option<i32>) -> HR<Option<i32>> {
    let a = b.mon(c.attacker);
    HR::cont(Some((150 * a.hp as i32 / a.max_hp() as i32).max(1)))
}

/// `ふんどのこぶし_calc_power` (`handlers/move_attack.py:3165`, ON_CALC_POWER_MODIFIER): 瀕死の選出数だけ倍率加算。
pub fn ふんどのこぶし_calc_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let st = b.state(b.seat_of(c.attacker));
    let fainted = st
        .selection()
        .iter()
        .filter(|&&i| !st.team[i as usize].alive())
        .count() as i32;
    HR::cont(v * (1 + fainted))
}

/// `ぶきみなじゅもん_reduce_defender_pp` (`handlers/move_attack.py:3177`, ON_DAMAGE_HIT): 最後に PP を消費した技の PP -3。
pub fn ぶきみなじゅもん_reduce_defender_pp(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if _is_sheer_force_blocked(b, c) {
        return HR::cont(v);
    }
    let mon = c.defender.unwrap();
    let m = b.mon(mon);
    let Some(i) = m.pp_consumed_move.and_then(|mv| m.find_move(mv)) else {
        return HR::cont(v);
    };
    let slot = &mut b.mon_mut(mon).moves[i as usize];
    let maxpp = slot.id.data().pp as i64;
    slot.pp = (slot.pp as i64 - 3).clamp(0, maxpp) as u8;
    let pp = slot.pp as i32;
    let am = ActiveMove::from_slot(mon, i, &b.mon(mon).moves[i as usize]);
    let mut ctx = c.derive();
    ctx.attacker = mon;
    ctx.defender = Some(b.foe(mon));
    ctx.mv = am;
    b.emit::<ev::OnPpConsumed>(&mut ctx, pp);
    HR::cont(v)
}

/// `ベノムショック_double_power_when_poisoned` (`handlers/move_attack.py:3290`, ON_CALC_POWER_MODIFIER)。
pub fn ベノムショック_double_power_when_poisoned(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if matches!(
        b.mon(c.defender.unwrap()).ailment.name(),
        Ailment::Poison | Ailment::Toxic
    ) {
        return HR::cont(apply_fixed_modifier(v as i64, 8192) as i32);
    }
    HR::cont(v)
}

/// `ほうふく_check_can_use` (`handlers/move_attack.py:3305`, ON_TRY_MOVE_1)。
pub fn ほうふく_check_can_use(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if b.mon(c.attacker).mem_turn.last_damage_taken.0 == 0 {
        return ma2_fail(b, c, "ほうふく");
    }
    HR::cont(v)
}

/// `ほうふく_modify_damage` (`handlers/move_attack.py:3319`, ON_MODIFY_MOVE_DAMAGE): `int(last_damage_received * 1.5)`。
pub fn ほうふく_modify_damage(b: &mut Battle, c: &mut AttackCtx, _v: i32) -> HR<i32> {
    let d = b.mon(c.attacker).mem_turn.last_damage_taken.0;
    HR::cont((d as f64 * 1.5) as i32)
}

/// `ぼうふう_accuracy` (`handlers/move_attack.py:3348`, ON_MODIFY_ACCURACY): 雨: 必中、晴れ: 50。
pub fn ぼうふう_accuracy(b: &mut Battle, c: &mut AttackCtx, v: Option<i32>) -> HR<Option<i32>> {
    if ma2_rainy(b.weather_for(c.defender.unwrap())) {
        return HR::cont(None);
    } else if ma2_sunny(b.weather_for(c.attacker)) {
        return HR::cont(Some(50));
    }
    HR::cont(v)
}

/// `ポルターガイスト_check_item` (`handlers/move_attack.py:3381`, ON_BEFORE_APPLY_MOVE)。
pub fn ポルターガイスト_check_item(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if !b.mon(c.defender.unwrap()).has_item(None, false) {
        return ma2_fail(b, c, "ポルターガイスト_アイテムなし");
    }
    HR::cont(v)
}

/// `ハイドロスチーム_power_modifier` (`handlers/move_attack.py:2597`, ON_CALC_POWER_MODIFIER)。
pub fn ハイドロスチーム_power_modifier(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if !ma2_sunny(b.weather_for(c.attacker)) {
        return HR::cont(v);
    }
    let m = if !ma2_sunny(b.weather_for(c.defender.unwrap())) {
        6144
    } else {
        12288
    };
    HR::cont(apply_fixed_modifier(v as i64, m) as i32)
}

/// みらいよち・はめつのねがい の ON_MOVE_CHARGE 共通 (`handlers/move_attack.py:2737, 3452`)。
pub(super) fn ma2_delayed_charge(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
    f: SideField,
) -> HR<bool> {
    let def = c.defender.unwrap();
    let seat = b.seat_of(def);
    if !b.sides[seat as usize].slots[f as usize].is_active() {
        let damage = b.roll_damage(c.attacker, def, &c.mv, false);
        b.activate_side(seat, f, 3);
        b.sides[seat as usize].slots[f as usize].damage = damage as u16;
        return HR::stop(false);
    }
    HR::cont(v)
}

/// みらいよち・はめつのねがい の ON_TRY_MOVE_1 共通。
pub(super) fn ma2_delayed_fail(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
    f: SideField,
    reason: &'static str,
) -> HR<bool> {
    let seat = b.seat_of(c.defender.unwrap());
    if b.sides[seat as usize].slots[f as usize].is_active() {
        return ma2_fail(b, c, reason);
    }
    HR::cont(v)
}

/// `はめつのねがい_charge` (`handlers/move_attack.py:2737`, ON_MOVE_CHARGE)。
pub fn はめつのねがい_charge(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    ma2_delayed_charge(b, c, v, SideField::DoomDesire)
}

/// `はめつのねがい_fail_check` (`handlers/move_attack.py:2769`, ON_TRY_MOVE_1)。
pub fn はめつのねがい_fail_check(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    ma2_delayed_fail(b, c, v, SideField::DoomDesire, "はめつのねがい")
}

/// `ブラッドムーン_apply_reuse_block` (`handlers/move_attack.py:3211`, ON_TRY_MOVE_1): 値は付与結果 (bool)。
pub fn ブラッドムーン_apply_reuse_block(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    let init = VolatileInit {
        count: Some(2),
        ..Default::default()
    };
    let r = apply_volatile_to_attacker(b, c, PyVal::Bool(v), Volatile::BloodMoon, init, 1.0);
    HR {
        value: r.value.truthy(),
        stop: r.stop,
    }
}

/// `プレゼント_apply_heal` (`handlers/move_attack.py:3233`, ON_MODIFY_MOVE_DAMAGE)。
pub fn プレゼント_apply_heal(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if c.mv.base_power.is_some_and(|p| p != 0) {
        return HR::cont(v);
    }
    b.modify_hp(
        c.defender.unwrap(),
        HpDelta::Ratio(0.25),
        None,
        HpReason::None,
    );
    HR::cont(0)
}

/// `プレゼント_check_heal_full` (`handlers/move_attack.py:3241`, ON_BEFORE_APPLY_MOVE)。
pub fn プレゼント_check_heal_full(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if c.mv.base_power.is_some_and(|p| p != 0) {
        return HR::cont(v);
    }
    let d = b.mon(c.defender.unwrap());
    if d.hp >= d.max_hp() {
        return ma2_fail(b, c, "プレゼント_HP満タン");
    }
    HR::cont(v)
}

/// `プレゼント_roll_outcome` (`handlers/move_attack.py:3254`, ON_TRY_MOVE_1): [R] 1 回で威力決定。
pub fn プレゼント_roll_outcome(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let roll = b.rng().random();
    let bp = if roll < 0.40 {
        Some(40)
    } else if roll < 0.70 {
        Some(80)
    } else if roll < 0.80 {
        Some(120)
    } else {
        None
    };
    if let Some(p) = bp {
        b.set_active_move_base_power(&mut c.mv, Some(p));
    }
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use super::super::na::ma2_run;
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    #[test]
    fn spit_up_uses_stockpile() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::SpitUp);
        assert_eq!(
            super::はきだす_check_can_use(&mut b, &mut c, true),
            HR::stop(false)
        );
        let att = c.attacker;
        let init = VolatileInit {
            count: Some(2),
            ..Default::default()
        };
        b.apply_volatile(att, Volatile::Stockpile, init);
        assert_eq!(
            super::はきだす_check_can_use(&mut b, &mut c, true),
            HR::cont(true)
        );
        assert_eq!(
            super::はきだす_calc_power(&mut b, &mut c, None).value,
            Some(200)
        );
        super::はきだす_apply_after(&mut b, &mut c, ());
        assert_eq!(b.mon(att).boosts[Stat::Def as usize], -2);
        assert_eq!(b.mon(att).boosts[Stat::Spd as usize], -2);
        assert!(!b.mon(att).has_volatile(Volatile::Stockpile));
    }

    #[test]
    fn sucker_punch_needs_reserved_attack() {
        let mut b = battle_with(
            mon(Species::Snorlax, Move::SuckerPunch),
            mon(Species::Snorlax, Move::Tackle),
        );
        let mut c = attack_ctx(&b, 0, Move::SuckerPunch);
        assert_eq!(
            super::ふいうち_try_move(&mut b, &mut c, true),
            HR::stop(false)
        );
        b.state_mut(1).reserve_command(Command::Move(0));
        assert_eq!(
            super::ふいうち_try_move(&mut b, &mut c, true),
            HR::cont(true)
        );
    }

    #[test]
    fn upper_hand_needs_priority_attack() {
        let mut b = battle_with(
            mon(Species::Snorlax, Move::UpperHand),
            mon(Species::Snorlax, Move::Tackle),
        );
        let mut c = attack_ctx(&b, 0, Move::UpperHand);
        b.state_mut(1).reserve_command(Command::Move(0));
        assert_eq!(
            super::はやてがえし_try_move(&mut b, &mut c, true),
            HR::stop(false)
        );
        let mut b = battle_with(
            mon(Species::Snorlax, Move::UpperHand),
            mon(Species::Snorlax, Move::QuickAttack),
        );
        b.state_mut(1).reserve_command(Command::Move(0));
        assert_eq!(
            super::はやてがえし_try_move(&mut b, &mut c, true),
            HR::cont(true)
        );
    }

    #[test]
    fn hp_based_powers() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::HardPress);
        assert_eq!(
            super::ハードプレス_calc_power(&mut b, &mut c, None).value,
            Some(100)
        );
        assert_eq!(
            super::ふんか_calc_power(&mut b, &mut c, None).value,
            Some(150)
        );
        let att = c.attacker;
        b.mon_mut(att).hp = 1;
        assert_eq!(
            super::ふんか_calc_power(&mut b, &mut c, None).value,
            Some(1)
        );
    }

    #[test]
    fn flying_press_and_freeze_dry_type_modifiers() {
        let mut b = battle1(Species::Snorlax, Species::Bulbasaur);
        let mut c = attack_ctx(&b, 0, Move::FlyingPress);
        // フシギダネ (くさ/どく): ひこうは くさ 2 倍・どく 1 倍
        assert_eq!(
            super::フライングプレス_add_flying_type(&mut b, &mut c, 4096).value,
            8192
        );
        assert_eq!(
            super::フリーズドライ_water_effectiveness(&mut b, &mut c, 4096).value,
            4096
        );
    }

    #[test]
    fn beat_up_counts_healthy_selection() {
        let mut b = battle3(
            &[Species::Snorlax, Species::Pikachu, Species::Gengar],
            &[Species::Snorlax],
        );
        let mut c = attack_ctx(&b, 0, Move::BeatUp);
        assert_eq!(super::ふくろだたき_hit_count(&mut b, &mut c, 1).value, 3);
        b.states[0].team[1].hp = 0;
        assert_eq!(super::ふくろだたき_hit_count(&mut b, &mut c, 1).value, 2);
        // カビゴン A 種族値 110 → 110//10+5 = 16
        assert_eq!(
            super::ふくろだたき_calc_power(&mut b, &mut c, None).value,
            Some(16)
        );
    }

    #[test]
    fn dire_claw_applies_one_of_three() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        b.test.secondary_chance = Some(1.0);
        let mut c = attack_ctx(&b, 0, Move::DireClaw);
        let r = super::フェイタルクロー_apply_ailment_to_defender(
            &mut b,
            &mut c,
            PyVal::Int(10),
        );
        assert_eq!(r.value, PyVal::Bool(true));
        let a = b.mon(foe_of(&b, 0)).ailment.id;
        assert!(matches!(
            a,
            Ailment::Poison | Ailment::Paralysis | Ailment::Sleep
        ));
    }

    #[test]
    fn brave_bird_recoil_third() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::BraveBird);
        let att = c.attacker;
        let hp = b.mon(att).hp;
        let r = super::ブレイブバード_recoil(&mut b, &mut c, PyVal::Int(90));
        assert_eq!(r.value, PyVal::Int(90));
        assert_eq!(b.mon(att).hp, hp - 30);
    }

    #[test]
    fn parabolic_charge_drains_half() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::ParabolicCharge);
        let att = c.attacker;
        b.mon_mut(att).hp = 10;
        super::パラボラチャージ_drain(&mut b, &mut c, PyVal::Int(21));
        assert_eq!(b.mon(att).hp, 21);
    }

    #[test]
    fn knock_off_power_and_remove() {
        let mut p1 = mon(Species::Snorlax, Move::Tackle);
        p1.item = Item::OranBerry;
        let mut b = battle_with(mon(Species::Snorlax, Move::KnockOff), p1);
        let mut c = attack_ctx(&b, 0, Move::KnockOff);
        assert_eq!(super::はたきおとす_power(&mut b, &mut c, 4096).value, 6144);
        super::はたきおとす_remove_item(&mut b, &mut c, PyVal::Int(1));
        let def = foe_of(&b, 0);
        assert!(!b.mon(def).has_item(None, false));
        // track_loss=False
        assert_eq!(b.mon(def).mem_battle.last_lost_item, Item::None);
        assert_eq!(super::はたきおとす_power(&mut b, &mut c, 4096).value, 4096);
    }

    #[test]
    fn feint_removes_protect() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let def = foe_of(&b, 0);
        b.apply_volatile(def, Volatile::Protect, VolatileInit::default());
        let mut c = attack_ctx(&b, 0, Move::Feint);
        super::フェイント_remove_protect(&mut b, &mut c, PyVal::Int(1));
        assert!(!b.mon(def).has_volatile(Volatile::Protect));
    }

    #[test]
    fn ice_fang_like_run_move_burns() {
        // ブレイズキック相当の追加効果を run_move 経由で (確率 1.0)
        let mut b = battle_with(
            mon(Species::Charizard, Move::BlazeKick),
            mon(Species::Snorlax, Move::Tackle),
        );
        b.test.accuracy = Some(100);
        b.test.secondary_chance = Some(1.0);
        ma2_run(&mut b, 0);
        assert_eq!(b.mon(foe_of(&b, 0)).ailment.id, Ailment::Burn);
    }
}
