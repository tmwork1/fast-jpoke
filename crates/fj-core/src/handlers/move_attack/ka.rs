//! `handlers/move_attack.py`: 先頭が「ka」行の関数。

#[allow(unused_imports)]
use super::common::{_drain_hp, _recoil};
#[allow(unused_imports)]
use crate::handlers::prelude::*;

/// `かえんほうしゃ_apply_burn_to_defender` (`handlers/move_attack.py:636`, ON_DAMAGE_HIT): 10% やけど。
pub fn かえんほうしゃ_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.1)
}

use super::a::{
    break_screens, clear_spin_effects, crash_damage, fail_move, hp_low_to_power, is_rainy,
    is_sunny, pyval_i32, thaw_attacker, weight_to_power,
};

/// `last_physical_damage_received` (`model/pokemon.py:284`)。
fn last_physical_damage_received(b: &Battle, mon: MonRef) -> i32 {
    let (d, cat) = b.mon(mon).mem_turn.last_damage_taken;
    if cat == Some(MoveCategory::Physical) {
        d as i32
    } else {
        0
    }
}

/// `カウンター_can_use` (`handlers/move_attack.py:595`, ON_TRY_MOVE_1)。
pub fn カウンター_can_use(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if last_physical_damage_received(b, c.attacker) <= 0 {
        return fail_move(b, c, LogCode::MoveFailed, "カウンター");
    }
    HR::cont(v)
}

/// `カウンター_modify_damage` (`:609`, ON_MODIFY_MOVE_DAMAGE): 物理被弾 × 2。
pub fn カウンター_modify_damage(b: &mut Battle, c: &mut AttackCtx, _v: i32) -> HR<i32> {
    HR::cont(last_physical_damage_received(b, c.attacker) * 2)
}

/// `かえんぐるま_thaw_attacker` (`:618`, ON_TRY_ACTION)。
pub fn かえんぐるま_thaw_attacker(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    thaw_attacker(b, c, v)
}

/// `かえんボール_thaw_attacker` (`:644`, ON_TRY_ACTION)。
pub fn かえんボール_thaw_attacker(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    thaw_attacker(b, c, v)
}

/// `かかとおとし_apply_confusion` (`:658`, ON_DAMAGE_HIT): 30% で 3〜5 ターンのこんらん。
pub fn かかとおとし_apply_confusion(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if !roll_secondary(b, c, 0.3, AtkRole::Defender) {
        return HR::cont(v);
    }
    let count = b.rng().randint(3, 5) as i16;
    let init = VolatileInit {
        count: Some(count),
        source: Some(c.attacker),
        ..Default::default()
    };
    let def = c.defender.expect("かかとおとし: defender");
    HR::cont(PyVal::Bool(b.apply_volatile(
        def,
        Volatile::Confusion,
        init,
    )))
}

/// `かかとおとし_crash` (`:672`, ON_MISS): 最大 HP の 1/2 (self_cost)。
pub fn かかとおとし_crash(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    crash_damage(b, c, HpReason::SelfCost);
    HR::cont(v)
}

/// `かたきうち_calc_power` (`:688`, ON_CALC_POWER_MODIFIER)。
pub fn かたきうち_calc_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let seat = b.seat_of(c.attacker);
    if b.state(seat).ally_fainted_turn == Some(b.turn - 1) {
        return HR::cont(apply_fixed_modifier(v as i64, 8192) as i32);
    }
    HR::cont(v)
}

/// `かみなり_accuracy` (`:705`, ON_MODIFY_ACCURACY): あめ必中 / はれ 50。
pub fn かみなり_accuracy(b: &mut Battle, c: &mut AttackCtx, v: Option<i32>) -> HR<Option<i32>> {
    let def = c.defender.expect("かみなり: defender");
    if is_rainy(b.weather_for(def)) {
        return HR::cont(None);
    } else if is_sunny(b.weather_for(c.attacker)) {
        return HR::cont(Some(50));
    }
    HR::cont(v)
}

/// `かみなりあらし_accuracy` (`:726`, ON_MODIFY_ACCURACY)。
pub fn かみなりあらし_accuracy(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    let def = c.defender.expect("かみなりあらし: defender");
    if is_rainy(b.weather_for(def)) {
        return HR::cont(None);
    }
    HR::cont(v)
}

/// `からげんき_double_power_when_ailment` (`:752`, ON_CALC_POWER_MODIFIER)。
pub fn からげんき_double_power_when_ailment(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if matches!(
        b.mon(c.attacker).ailment.name(),
        Ailment::Poison | Ailment::Toxic | Ailment::Paralysis | Ailment::Burn
    ) {
        return HR::cont(apply_fixed_modifier(v as i64, 8192) as i32);
    }
    HR::cont(v)
}

/// `からげんき_ignore_burn_modifier` (`:763`, ON_CALC_BURN_MODIFIER)。
pub fn からげんき_ignore_burn_modifier(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if b.mon(c.attacker).ailment.name() == Ailment::Burn {
        return HR::cont(4096);
    }
    HR::cont(v)
}

/// `かわらわり_break_screens` (`:778`, ON_BEFORE_APPLY_MOVE)。
pub fn かわらわり_break_screens(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    break_screens(b, c);
    HR::cont(v)
}

/// `がむしゃら_can_use` (`:791`, ON_TRY_MOVE_1): 相手 HP <= 自分 HP なら無効扱いで失敗。
pub fn がむしゃら_can_use(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let def = c.defender.expect("がむしゃら: defender");
    if b.mon(def).hp <= b.mon(c.attacker).hp {
        return fail_move(b, c, LogCode::MoveImmuned, "がむしゃら");
    }
    HR::cont(v)
}

/// `がむしゃら_modify_damage` (`:805`, ON_MODIFY_MOVE_DAMAGE)。
pub fn がむしゃら_modify_damage(b: &mut Battle, c: &mut AttackCtx, _v: i32) -> HR<i32> {
    let def = c.defender.expect("がむしゃら: defender");
    HR::cont((b.mon(def).hp as i32 - b.mon(c.attacker).hp as i32).max(0))
}

/// `がんせきアックス_set_stealth_rock` (`:820`, ON_HIT): 相手側にステルスロック (ちからずくなら無し)。
pub fn がんせきアックス_set_stealth_rock(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if is_sheer_force_blocked(b, c) {
        return HR::cont(v);
    }
    let seat = b.seat_of(c.defender.expect("がんせきアックス: defender"));
    b.activate_side(seat, SideField::StealthRock, 1);
    HR::cont(v)
}

/// `きあいパンチ_check_move` (`:842`, ON_TRY_MOVE_1)。
pub fn きあいパンチ_check_move(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if b.mon(c.attacker).mem_turn.hits_taken > 0 {
        return fail_move(b, c, LogCode::MoveFailed, "きあいパンチ");
    }
    HR::cont(v)
}

/// `きあいパンチ_suppress_pp_on_fail` (`:856`, ON_MODIFY_PP_CONSUMED)。
pub fn きあいパンチ_suppress_pp_on_fail(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if b.mon(c.attacker).mem_turn.hits_taken > 0 {
        return HR::cont(0);
    }
    HR::cont(v)
}

/// `きしかいせい_calc_power` (`:863`, ON_MODIFY_BASE_POWER)。
pub fn きしかいせい_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    _v: Option<i32>,
) -> HR<Option<i32>> {
    let m = b.mon(c.attacker);
    HR::cont(Some(hp_low_to_power(m.hp as i32, m.max_hp() as i32)))
}

/// `きまぐレーザー_maybe_double_power` (`:872`, ON_CALC_POWER_MODIFIER): [R] 30% で 2 倍。
pub fn きまぐレーザー_maybe_double_power(
    b: &mut Battle,
    _c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if b.rng().random() < 0.3 {
        return HR::cont(apply_fixed_modifier(v as i64, 8192) as i32);
    }
    HR::cont(v)
}

/// `キラースピン_clear_field` (`:918`, ON_HIT)。
pub fn キラースピン_clear_field(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    clear_spin_effects(b, c);
    HR::cont(v)
}

/// `くさむすび_calc_power` (`:987`, ON_MODIFY_BASE_POWER): 相手の体重。
pub fn くさむすび_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    _v: Option<i32>,
) -> HR<Option<i32>> {
    let w = b.mon(c.defender.expect("くさむすび: defender")).weight();
    HR::cont(Some(weight_to_power(w)))
}

/// `くちばしキャノン_start_heating` (`:1015`, ON_BEFORE_MOVE): 加熱 (揮発状態) を付与。
pub fn くちばしキャノン_start_heating(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let src = c.source.expect("くちばしキャノン: source");
    b.apply_volatile(src, Volatile::BeakBlast, VolatileInit::default());
    HR::cont(v)
}

/// `くらいつく_apply_no_escape` (`:1027`, ON_DAMAGE_HIT): 双方ににげられない (追加効果ではない)。
pub fn くらいつく_apply_no_escape(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let att = c.attacker;
    let def = c.defender.expect("くらいつく: defender");
    if b.has_type(att, Type::Ghost) || b.has_type(def, Type::Ghost) {
        return HR::cont(v);
    }
    if b.mon(att).has_volatile(Volatile::Trapped) || b.mon(def).has_volatile(Volatile::Trapped) {
        return HR::cont(v);
    }
    let init = VolatileInit {
        source: Some(att),
        ..Default::default()
    };
    b.apply_volatile(def, Volatile::Trapped, init);
    if !b.mon(def).fainted() {
        let init = VolatileInit {
            source: Some(def),
            ..Default::default()
        };
        b.apply_volatile(att, Volatile::Trapped, init);
    }
    HR::cont(v)
}

/// `クリアスモッグ_reset_defender_rank` (`:1047`, ON_DAMAGE_HIT): ランクを直接 0 に戻し STAT_CHANGED を記録。
pub fn クリアスモッグ_reset_defender_rank(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let def = c.defender.expect("クリアスモッグ: defender");
    let mut changed = StatDelta::new();
    for s in Stat::ALL {
        let x = b.mon(def).boosts[s.idx()];
        if x != 0 {
            changed.push((s, -x));
        }
    }
    if !changed.is_empty() {
        for &(s, _) in &changed {
            b.mon_mut(def).boosts[s.idx()] = 0;
        }
        let payload = Payload::StatChange {
            stats: changed,
            source: None,
            reason: ReasonStr::Static("クリアスモッグ"),
        };
        b.log(LogSrc::Mon(def), LogCode::StatChanged, payload);
    }
    HR::cont(v)
}

/// `クロスサンダー_calc_power` (`:1070`, ON_CALC_POWER_MODIFIER)。
pub fn クロスサンダー_calc_power(b: &mut Battle, _c: &mut AttackCtx, v: i32) -> HR<i32> {
    if b.fusion_flare_used_turn == Some(b.turn) {
        return HR::cont(apply_fixed_modifier(v as i64, 8192) as i32);
    }
    HR::cont(v)
}

/// `クロスサンダー_record_hit` (`:1082`, ON_HIT)。
pub fn クロスサンダー_record_hit(b: &mut Battle, _c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    b.fusion_bolt_used_turn = Some(b.turn);
    HR::cont(v)
}

/// `クロスフレイム_calc_power` (`:1088`, ON_CALC_POWER_MODIFIER)。
pub fn クロスフレイム_calc_power(b: &mut Battle, _c: &mut AttackCtx, v: i32) -> HR<i32> {
    if b.fusion_bolt_used_turn == Some(b.turn) {
        return HR::cont(apply_fixed_modifier(v as i64, 8192) as i32);
    }
    HR::cont(v)
}

/// `クロスフレイム_record_hit` (`:1098`, ON_HIT)。
pub fn クロスフレイム_record_hit(b: &mut Battle, _c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    b.fusion_flare_used_turn = Some(b.turn);
    HR::cont(v)
}

/// `クロスフレイム_thaw_attacker` (`:1104`, ON_TRY_ACTION)。
pub fn クロスフレイム_thaw_attacker(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    thaw_attacker(b, c, v)
}

/// `クロロブラスト_recoil` (`:1122`, ON_HIT): 最大 HP の 1/2 切り上げ (recoil)。
pub fn クロロブラスト_recoil(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let att = c.attacker;
    let cost = ((b.mon(att).max_hp() as i32 + 1) / 2).max(1);
    b.modify_hp(att, HpDelta::Value(-cost), Some(att), HpReason::Recoil);
    HR::cont(v)
}

/// `けたぐり_calc_power` (`:1138`, ON_MODIFY_BASE_POWER)。
pub fn けたぐり_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    _v: Option<i32>,
) -> HR<Option<i32>> {
    let w = b.mon(c.defender.expect("けたぐり: defender")).weight();
    HR::cont(Some(weight_to_power(w)))
}

/// `ゲップ_check_ate_berry` (`:1143`, ON_TRY_MOVE_1)。
pub fn ゲップ_check_ate_berry(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if !b.mon(c.attacker).mem_battle.ate_berry {
        return fail_move(b, c, LogCode::MoveFailed, "ゲップ_きのみ未食");
    }
    HR::cont(v)
}

/// `こうそくスピン_boost_attacker_spe` (`:1157`, ON_HIT): ちからずく以外ならすばやさ+1 (追加効果判定なし)。
pub fn こうそくスピン_boost_attacker_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if is_sheer_force_blocked(b, c) {
        return HR::cont(v);
    }
    let att = c.attacker;
    b.modify_stats(att, &[(Stat::Spe, 1)], Some(att), StatReason::None);
    HR::cont(v)
}

/// `こうそくスピン_clear_field` (`:1169`, ON_HIT)。
pub fn こうそくスピン_clear_field(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    clear_spin_effects(b, c);
    HR::cont(v)
}

/// `こがらしあらし_accuracy` (`:1196`, ON_MODIFY_ACCURACY)。
pub fn こがらしあらし_accuracy(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    let def = c.defender.expect("こがらしあらし: defender");
    if is_rainy(b.weather_for(def)) {
        return HR::cont(None);
    }
    HR::cont(v)
}

/// `ころがる_apply` (`:1226`, ON_HIT): 初回は count=1 で付与、継続中は +1 し 5 で解除。
pub fn ころがる_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let att = c.attacker;
    if let Some(vs) = b.mon_mut(att).get_volatile_mut(Volatile::Rollout) {
        let n = vs.count.unwrap_or(0) + 1;
        vs.count = Some(n);
        if n >= 5 {
            b.remove_volatile(att, Volatile::Rollout, ReasonStr::Empty);
        }
    } else {
        let init = VolatileInit {
            count: Some(1),
            source: Some(att),
            move_name: Some(c.mv.id),
            ..Default::default()
        };
        b.apply_volatile(att, Volatile::Rollout, init);
    }
    HR::cont(v)
}

// ---------------------------------------------------------------------------
// 単純ラッパ (modify_*_stats / apply_* / _recoil / _drain_hp)
// ---------------------------------------------------------------------------

/// `かえんボール_apply_burn_to_defender` (`handlers/move_attack.py:640`, ON_DAMAGE_HIT)
pub fn かえんボール_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.1)
}

/// `かげぬい_apply_no_escape` (`handlers/move_attack.py:678`, ON_DAMAGE_HIT): かげぬいの追加効果: 相手をにげられない状態にする。
pub fn かげぬい_apply_no_escape(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Trapped, VolatileInit::default(), 1.0)
}

/// `かみくだく_lower_defender_def` (`handlers/move_attack.py:697`, ON_DAMAGE_HIT)
pub fn かみくだく_lower_defender_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Def, -1)], 0.2)
}

/// `かみつく_apply_flinch` (`handlers/move_attack.py:701`, ON_DAMAGE_HIT)
pub fn かみつく_apply_flinch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.3)
}

/// `かみなり_apply_paralysis_to_defender` (`handlers/move_attack.py:722`, ON_DAMAGE_HIT)
pub fn かみなり_apply_paralysis_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 0.3)
}

/// `かみなりのキバ_apply_flinch` (`handlers/move_attack.py:740`, ON_DAMAGE_HIT)
pub fn かみなりのキバ_apply_flinch(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.1)
}

/// `かみなりのキバ_apply_paralysis_to_defender` (`handlers/move_attack.py:744`, ON_DAMAGE_HIT)
pub fn かみなりのキバ_apply_paralysis_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 0.1)
}

/// `かみなりパンチ_apply_paralysis_to_defender` (`handlers/move_attack.py:748`, ON_DAMAGE_HIT)
pub fn かみなりパンチ_apply_paralysis_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 0.1)
}

/// `がんせきふうじ_lower_defender_spe` (`handlers/move_attack.py:834`, ON_DAMAGE_HIT)
pub fn がんせきふうじ_lower_defender_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spe, -1)], 1.0)
}

/// `きあいだま_lower_defender_spd` (`handlers/move_attack.py:838`, ON_DAMAGE_HIT)
pub fn きあいだま_lower_defender_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spd, -1)], 0.1)
}

/// `きゅうけつ_drain` (`handlers/move_attack.py:900`, ON_HIT): きゅうけつの回復量を計算する。
pub fn きゅうけつ_drain(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = pyval_i32(&v);
    _drain_hp(b, c, d, 0.5);
    HR::cont(v)
}

/// `きょけんとつげき_apply_self_volatile` (`handlers/move_attack.py:906`, ON_HIT): きょけんとつげき成功時、自身に『きょけんとつげき』状態を付与する。
pub fn きょけんとつげき_apply_self_volatile(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_volatile_to_attacker(b, c, v, Volatile::GlaiveRush, VolatileInit::default(), 1.0)
}

/// `キラースピン_apply_poison_to_defender` (`handlers/move_attack.py:914`, ON_DAMAGE_HIT)
pub fn キラースピン_apply_poison_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Poison, None, 1.0)
}

/// `ギガドレイン_drain` (`handlers/move_attack.py:976`, ON_HIT): ギガドレインの回復量を計算する。
pub fn ギガドレイン_drain(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = pyval_i32(&v);
    _drain_hp(b, c, d, 0.5);
    HR::cont(v)
}

/// `くさわけ_boost_attacker_spe` (`handlers/move_attack.py:1011`, ON_HIT)
pub fn くさわけ_boost_attacker_spe(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spe, 1)], 1.0)
}

/// `クロスポイズン_apply_poison_to_defender` (`handlers/move_attack.py:1118`, ON_DAMAGE_HIT)
pub fn クロスポイズン_apply_poison_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Poison, None, 0.1)
}

/// `げんしのちから_boost_all_stats` (`handlers/move_attack.py:1153`, ON_HIT)
pub fn げんしのちから_boost_all_stats(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(
        b,
        c,
        v,
        &[
            (Stat::Atk, 1),
            (Stat::Def, 1),
            (Stat::Spa, 1),
            (Stat::Spd, 1),
            (Stat::Spe, 1),
        ],
        0.1,
    )
}

/// `こおりのキバ_apply_flinch` (`handlers/move_attack.py:1188`, ON_DAMAGE_HIT)
pub fn こおりのキバ_apply_flinch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.1)
}

/// `こおりのキバ_apply_freeze` (`handlers/move_attack.py:1192`, ON_DAMAGE_HIT)
pub fn こおりのキバ_apply_freeze(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Freeze, None, 0.1)
}

/// `こごえるかぜ_lower_defender_spe` (`handlers/move_attack.py:1210`, ON_DAMAGE_HIT)
pub fn こごえるかぜ_lower_defender_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spe, -1)], 1.0)
}

/// `コメットパンチ_boost_attacker_atk` (`handlers/move_attack.py:1222`, ON_HIT)
pub fn コメットパンチ_boost_attacker_atk(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Atk, 1)], 0.2)
}

/// `ゴッドバード_apply_flinch` (`handlers/move_attack.py:1249`, ON_DAMAGE_HIT)
pub fn ゴッドバード_apply_flinch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.3)
}

/// `ゴールドラッシュ_sharply_lower_attacker_spa` (`handlers/move_attack.py:1253`, ON_HIT)
pub fn ゴールドラッシュ_sharply_lower_attacker_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spa, -2)], 1.0)
}

/// `かえんぐるま_apply_burn_to_defender` (`handlers/move_attack.py:614`, ON_DAMAGE_HIT)
pub fn かえんぐるま_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.1)
}

/// `かえんだん_apply_burn_to_defender` (`handlers/move_attack.py:632`, ON_DAMAGE_HIT)
pub fn かえんだん_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.3)
}

/// `かみなりあらし_apply_paralysis_to_defender` (`handlers/move_attack.py:736`, ON_DAMAGE_HIT)
pub fn かみなりあらし_apply_paralysis_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 0.2)
}

/// `からみつく_lower_defender_spe` (`handlers/move_attack.py:774`, ON_DAMAGE_HIT)
pub fn からみつく_lower_defender_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spe, -1)], 0.1)
}

/// `ガリョウテンセイ_lower_attacker_def_spd` (`handlers/move_attack.py:811`, ON_HIT): ガリョウテンセイ: 命中時に確定で自分の『ぼうぎょ』『とくぼう』ランクが1段階ずつ下がる。
pub fn ガリョウテンセイ_lower_attacker_def_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Def, -1), (Stat::Spd, -1)], 1.0)
}

/// `ぎんいろのかぜ_boost_all_stats` (`handlers/move_attack.py:983`, ON_HIT)
pub fn ぎんいろのかぜ_boost_all_stats(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(
        b,
        c,
        v,
        &[
            (Stat::Atk, 1),
            (Stat::Def, 1),
            (Stat::Spa, 1),
            (Stat::Spd, 1),
            (Stat::Spe, 1),
        ],
        0.1,
    )
}

/// `グロウパンチ_boost_attacker_atk` (`handlers/move_attack.py:1134`, ON_HIT)
pub fn グロウパンチ_boost_attacker_atk(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Atk, 1)], 1.0)
}

/// `こがらしあらし_lower_defender_spe` (`handlers/move_attack.py:1206`, ON_DAMAGE_HIT)
pub fn こがらしあらし_lower_defender_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spe, -1)], 0.3)
}

/// `こごえるせかい_lower_defender_spe` (`handlers/move_attack.py:1214`, ON_DAMAGE_HIT)
pub fn こごえるせかい_lower_defender_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spe, -1)], 1.0)
}

/// `こなゆき_apply_freeze_to_defender` (`handlers/move_attack.py:1218`, ON_DAMAGE_HIT)
pub fn こなゆき_apply_freeze_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Freeze, None, 0.1)
}

/// `コールドフレア_apply_burn_to_defender` (`handlers/move_attack.py:1245`, ON_DAMAGE_HIT)
pub fn コールドフレア_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    #[test]
    fn flamethrower_burns_when_chance_forced() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        b.test.secondary_chance = Some(1.0);
        let mut c = attack_ctx(&b, 0, Move::Flamethrower);
        let r = super::かえんほうしゃ_apply_burn_to_defender(&mut b, &mut c, PyVal::Int(30));
        assert_eq!(r.value, PyVal::Bool(true));
        assert_eq!(b.mon(foe_of(&b, 0)).ailment.id, Ailment::Burn);
        b.test.secondary_chance = Some(0.0);
        let r = super::かえんほうしゃ_apply_burn_to_defender(&mut b, &mut c, PyVal::Int(30));
        assert_eq!(r.value, PyVal::Int(30));
    }

    #[test]
    fn counter_needs_physical_damage() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Counter);
        assert_eq!(カウンター_can_use(&mut b, &mut c, true), HR::stop(false));
        b.mon_mut(c.attacker).mem_turn.last_damage_taken = (30, Some(MoveCategory::Special));
        assert_eq!(カウンター_can_use(&mut b, &mut c, true), HR::stop(false));
        b.mon_mut(c.attacker).mem_turn.last_damage_taken = (30, Some(MoveCategory::Physical));
        assert_eq!(カウンター_can_use(&mut b, &mut c, true), HR::cont(true));
        assert_eq!(カウンター_modify_damage(&mut b, &mut c, 0).value, 60);
    }

    #[test]
    fn high_jump_style_crash_is_half_max_hp() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::HighJumpKick);
        let att = c.attacker;
        let max = b.mon(att).max_hp() as i32;
        かかとおとし_crash(&mut b, &mut c, ());
        assert_eq!(b.mon(att).hp as i32, max - max / 2);
    }

    #[test]
    fn thunder_accuracy_by_weather() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Thunder);
        assert_eq!(かみなり_accuracy(&mut b, &mut c, Some(70)).value, Some(70));
        b.set_weather(Weather::Rain, 5);
        assert_eq!(かみなり_accuracy(&mut b, &mut c, Some(70)).value, None);
        b.set_weather(Weather::Sun, 5);
        assert_eq!(かみなり_accuracy(&mut b, &mut c, Some(70)).value, Some(50));
    }

    #[test]
    fn facade_doubles_and_ignores_burn() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Facade);
        assert_eq!(
            からげんき_double_power_when_ailment(&mut b, &mut c, 4096).value,
            4096
        );
        assert_eq!(
            からげんき_ignore_burn_modifier(&mut b, &mut c, 2048).value,
            2048
        );
        b.mon_mut(c.attacker).ailment = crate::state::AilmentState::new(Ailment::Burn, None);
        assert_eq!(
            からげんき_double_power_when_ailment(&mut b, &mut c, 4096).value,
            8192
        );
        assert_eq!(
            からげんき_ignore_burn_modifier(&mut b, &mut c, 2048).value,
            4096
        );
    }

    #[test]
    fn brick_break_removes_foe_screens() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        b.activate_side_field(1, SideField::Reflect, 5);
        b.activate_side_field(1, SideField::LightScreen, 5);
        let mut c = attack_ctx(&b, 0, Move::BrickBreak);
        かわらわり_break_screens(&mut b, &mut c, true);
        assert_eq!(b.field_count(SideField::Reflect.field(), Some(1)), 0);
        assert_eq!(b.field_count(SideField::LightScreen.field(), Some(1)), 0);
    }

    #[test]
    fn endeavor_condition_and_damage() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::Endeavor);
        assert_eq!(がむしゃら_can_use(&mut b, &mut c, true), HR::stop(false));
        assert_eq!(*log_codes(&b).last().unwrap(), LogCode::MoveImmuned);
        b.mon_mut(c.attacker).hp = 10;
        let dhp = b.mon(c.defender.unwrap()).hp as i32;
        assert_eq!(がむしゃら_can_use(&mut b, &mut c, true), HR::cont(true));
        assert_eq!(がむしゃら_modify_damage(&mut b, &mut c, 0).value, dhp - 10);
    }

    #[test]
    fn stone_axe_sets_stealth_rock_on_foe_side() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::StoneAxe);
        がんせきアックス_set_stealth_rock(&mut b, &mut c, PyVal::Int(10));
        assert!(b.field_count(SideField::StealthRock.field(), Some(1)) > 0);
        assert_eq!(b.field_count(SideField::StealthRock.field(), Some(0)), 0);
    }

    #[test]
    fn grass_knot_uses_defender_weight() {
        let mut b = battle1(Species::Pikachu, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::GrassKnot);
        assert_eq!(くさむすび_calc_power(&mut b, &mut c, None).value, Some(120));
    }

    #[test]
    fn clear_smog_resets_and_logs() {
        let mut b = battle1(Species::Pikachu, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::ClearSmog);
        let def = c.defender.unwrap();
        b.mon_mut(def).boosts[Stat::Atk.idx()] = 2;
        b.mon_mut(def).boosts[Stat::Spe.idx()] = -1;
        クリアスモッグ_reset_defender_rank(&mut b, &mut c, PyVal::Int(5));
        assert!(b.mon(def).boosts.iter().all(|&x| x == 0));
        assert_eq!(*log_codes(&b).last().unwrap(), LogCode::StatChanged);
    }

    #[test]
    fn rapid_spin_clears_own_hazards_and_boosts() {
        let mut b = battle1(Species::Pikachu, Species::Snorlax);
        b.activate_side_field(0, SideField::Spikes, 1);
        let mut c = attack_ctx(&b, 0, Move::RapidSpin);
        こうそくスピン_clear_field(&mut b, &mut c, PyVal::Int(5));
        こうそくスピン_boost_attacker_spe(&mut b, &mut c, PyVal::Int(5));
        assert_eq!(b.field_count(SideField::Spikes.field(), Some(0)), 0);
        assert_eq!(b.mon(c.attacker).boosts[Stat::Spe.idx()], 1);
    }

    #[test]
    fn rollout_counts_up_to_five() {
        let mut b = battle1(Species::Pikachu, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::Rollout);
        let att = c.attacker;
        for i in 1..=4 {
            ころがる_apply(&mut b, &mut c, PyVal::Int(5));
            assert_eq!(
                b.mon(att).get_volatile(Volatile::Rollout).unwrap().count,
                Some(i)
            );
        }
        ころがる_apply(&mut b, &mut c, PyVal::Int(5));
        assert!(!b.mon(att).has_volatile(Volatile::Rollout));
    }
}
