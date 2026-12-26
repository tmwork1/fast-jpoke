//! `handlers/move_status.py`: 先頭が「ta」行の関数。

use crate::handlers::prelude::*;
use crate::state::Interrupt;

/// 失敗ログ (MOVE_FAILED, display_reason) を出して `HandlerReturn(value=False, stop_event=True)`。
fn fail_r(b: &mut Battle, c: &AttackCtx, reason: ReasonStr) -> HR<bool> {
    let payload = Payload::Failure {
        mv: Some(c.mv.id),
        reason,
    };
    b.log(LogSrc::Mon(c.attacker), LogCode::MoveFailed, payload);
    HR::stop(false)
}

/// `たくわえる_apply` (`handlers/move_status.py:1500`): ぼうぎょ・とくぼう +1 → たくわえカウント +1。
pub fn たくわえる_apply(b: &mut Battle, c: &mut AttackCtx, _v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    let result = b.modify_stats(
        mon,
        &[(Stat::Def, 1), (Stat::Spd, 1)],
        Some(mon),
        StatReason::None,
    );
    if !b.mon(mon).has_volatile(Volatile::Stockpile) {
        let init = VolatileInit {
            count: Some(1),
            ..Default::default()
        };
        b.apply_volatile(mon, Volatile::Stockpile, init);
    } else {
        let v = b
            .mon_mut(mon)
            .get_volatile_mut(Volatile::Stockpile)
            .unwrap();
        v.count = Some(v.count.unwrap_or(0) + 1);
    }
    // 上限等で変わらなかった分は、はきだす・のみこむ で戻さない
    let missed = |s: Stat| u8::from(!result.iter().any(|&(x, _)| x == s));
    let (d, s) = (missed(Stat::Def), missed(Stat::Spd));
    if let Some(v) = b.mon_mut(mon).get_volatile_mut(Volatile::Stockpile) {
        v.missed_boosts[0] += d;
        v.missed_boosts[1] += s;
    }
    HR::cont(PyVal::Stats(result))
}

/// `たくわえる_check_can_use` (`:1513`, ON_TRY_MOVE_1)。
pub fn たくわえる_check_can_use(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let full = b
        .mon(c.attacker)
        .get_volatile(Volatile::Stockpile)
        .is_some_and(|x| x.count.unwrap_or(0) >= 3);
    if full {
        return fail(b, c, "たくわえる");
    }
    HR::cont(v)
}

/// `たてこもる_boost_attacker_def` (`:1525`)。
pub fn たてこもる_boost_attacker_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Def, 2)], 1.0)
}

/// `タマゴうみ_heal_self` (`:1530`)。
pub fn タマゴうみ_heal_self(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    if b.mon(mon).hp == b.mon(mon).max_hp() {
        return HR::stop(PyVal::Bool(false));
    }
    b.modify_hp(mon, HpDelta::Ratio(1.0 / 2.0), None, HpReason::None);
    HR::cont(v)
}

/// `たこがため_apply`: にげられない + たこがため。すでににげられない状態なら失敗。
pub fn たこがため_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = def(c);
    let init = VolatileInit {
        source: Some(c.attacker),
        ..Default::default()
    };
    if !b.apply_volatile(d, Volatile::Trapped, init) {
        return HR::cont(PyVal::Bool(false));
    }
    apply_volatile_to_defender(b, c, v, Volatile::Octolock, VolatileInit::default(), 1.0)
}

/// `たこがため_check_ghost` (ON_TRY_MOVE_2): ゴーストタイプには無効。
pub fn たこがため_check_ghost(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if b.has_type(def(c), Type::Ghost) {
        return fail(b, c, "たこがため");
    }
    HR::cont(v)
}

/// `タールショット_apply` (`:1539`)。
pub fn タールショット_apply(b: &mut Battle, c: &mut AttackCtx, _v: PyVal) -> HR<PyVal> {
    let d = def(c);
    let init = VolatileInit {
        source: Some(c.attacker),
        ..Default::default()
    };
    b.apply_volatile(d, Volatile::TarShot, init);
    let r = b.modify_stats(d, &[(Stat::Spe, -1)], Some(c.attacker), StatReason::None);
    HR::cont(PyVal::Stats(r))
}

/// `ダークホール_apply_sleep` (`:1546`)。
pub fn ダークホール_apply_sleep(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Sleep, None, 1.0)
}

/// `ダークホール_check_species` (`:1551`, ON_TRY_MOVE_1): ダークライ以外は失敗。
pub fn ダークホール_check_species(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if b.mon(c.attacker).name() != Species::Darkrai {
        return fail_r(b, c, ReasonStr::Empty);
    }
    HR::cont(v)
}

/// `ちいさくなる_apply` (`:1567`)。
pub fn ちいさくなる_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    b.modify_stats(mon, &[(Stat::Evasion, 2)], Some(mon), StatReason::None);
    b.apply_volatile(mon, Volatile::Minimize, VolatileInit::default());
    HR::cont(v)
}

/// `ちからをすいとる_apply` (`:1575`): 相手のランク補正込みこうげき分を回復 (ON_CALC_DRAIN) → こうげき -1。
pub fn ちからをすいとる_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = def(c);
    let m = b.mon(d);
    // ranked_stats["atk"] = int(stats["atk"] * rank_modifier("atk"))
    let amount = (m.stats[Stat::Atk.idx()] as f64 * m.rank_modifier(Stat::Atk)) as i32;
    let amount = b.emit::<ev::OnCalcDrain>(&mut EventCtx::source(c.attacker), amount);
    b.modify_hp(c.attacker, HpDelta::Value(amount), None, HpReason::Drain);
    b.modify_stats(d, &[(Stat::Atk, -1)], Some(c.attacker), StatReason::None);
    HR::cont(v)
}

/// `ちからをすいとる_can_apply` (`:1596`)。
pub fn ちからをすいとる_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if b.mon(def(c)).boosts[Stat::Atk.idx()] == -6 {
        return fail(b, c, "こうげき最低");
    }
    HR::cont(v)
}

/// `ちょうおんぱ_apply` (`:1608`)。
pub fn ちょうおんぱ_apply(b: &mut Battle, c: &mut AttackCtx, _v: PyVal) -> HR<PyVal> {
    HR::cont(PyVal::Bool(b.apply_confusion(c.defender, Some(c.attacker))))
}

/// `ちょうのまい_modify_attacker_stats` (`:1615`)。
pub fn ちょうのまい_modify_attacker_stats(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let s = [(Stat::Spa, 1), (Stat::Spd, 1), (Stat::Spe, 1)];
    modify_attacker_stats(b, c, v, &s, 1.0)
}

/// `ちょうはつ_apply` (`:1620`): 3 ターン。
pub fn ちょうはつ_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let init = VolatileInit {
        count: Some(3),
        ..Default::default()
    };
    apply_volatile_to_defender(b, c, v, Volatile::Taunt, init, 1.0)
}

/// `つぶらなひとみ_lower_defender_atk` (`:1625`)。
pub fn つぶらなひとみ_lower_defender_atk(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Atk, -1)], 1.0)
}

/// `つぼをつく_modify_attacker_stats` (`:1630`): [R] +6 でない能力から choice。
pub fn つぼをつく_modify_attacker_stats(
    b: &mut Battle,
    c: &mut AttackCtx,
    _v: PyVal,
) -> HR<PyVal> {
    const STATS: [Stat; 7] = [
        Stat::Atk,
        Stat::Def,
        Stat::Spa,
        Stat::Spd,
        Stat::Spe,
        Stat::Accuracy,
        Stat::Evasion,
    ];
    let a = c.attacker;
    let candidates: arrayvec::ArrayVec<Stat, 7> = STATS
        .into_iter()
        .filter(|s| b.mon(a).boosts[s.idx()] < 6)
        .collect();
    if candidates.is_empty() {
        return HR::cont(PyVal::Bool(false));
    }
    let i = b.event_pick(crate::state::Event::Pick, a, candidates.len());
    let r = b.modify_stats(a, &[(candidates[i], 2)], Some(a), StatReason::None);
    HR::cont(PyVal::Stats(r))
}

/// `つめとぎ_boost_attacker_atk_accuracy` (`:1643`)。
pub fn つめとぎ_boost_attacker_atk_accuracy(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Atk, 1), (Stat::Accuracy, 1)], 1.0)
}

/// `つるぎのまい_boost_attacker_atk` (`:1648`)。
pub fn つるぎのまい_boost_attacker_atk(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Atk, 2)], 1.0)
}

/// `last_move.type`: 技の実行後は必ず `Move.reset` されるのでデータ値。スロットは読まない
/// (観測では公開済みの技だけに絞られ、`LastMove.slot` の添字が指す先が変わる・無くなるため)。
fn last_move_type(b: &Battle, mon: MonRef) -> Option<(Move, Type)> {
    let lm = b.mon(mon).last_move?;
    Some((lm.id, lm.id.data().type_))
}

/// `テクスチャー2_取得_変更候補タイプ` (`:1709`): 相手の直前の技を半減以下にでき、今持っていないタイプ (TYPES 順)。
fn テクスチャー2_取得_変更候補タイプ(
    b: &Battle,
    attacker: MonRef,
    defender: MonRef,
) -> arrayvec::ArrayVec<Type, 20> {
    let mut out = arrayvec::ArrayVec::new();
    let Some((mv, ty)) = last_move_type(b, defender) else {
        return out;
    };
    // テクスチャー2_判定タイプ上書き (`:1702`)
    // (サウザンアローは技データに無いので名前で比較する)
    let move_type = match mv.name() {
        "フリーズドライ" => Type::Water,
        "フライングプレス" => Type::Bug,
        "サウザンアロー" => Type::Flying,
        _ => ty,
    };
    let current = b.mon(attacker).types();
    for t in Type::ALL {
        if t == Type::None || t == Type::Stellar {
            continue;
        }
        // TYPE_MODIFIER.get(move_type, {}).get(t, 1.0) (fj-data の表は欠損 1.0)。
        if move_type.effectiveness_against(t) < 1.0 && !current.contains(&t) {
            out.push(t);
        }
    }
    out
}

/// `テクスチャー2_apply` (`:1652`): [R] 候補から choice → 単タイプに (追加タイプはリセット)。
pub fn テクスチャー2_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let a = c.attacker;
    let candidates = テクスチャー2_取得_変更候補タイプ(b, a, def(c));
    let i = b.event_pick(crate::state::Event::Pick, a, candidates.len());
    let ms = &mut b.mon_mut(a).mem_switch;
    ms.clear_type_changes();
    ms.move_override_types = Some([candidates[i]].into_iter().collect());
    HR::cont(v)
}

/// `テクスチャー2_can_apply` (`:1667`)。
pub fn テクスチャー2_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let (a, d) = (c.attacker, def(c));
    if b.mon(a).is_terastallized {
        return fail(b, c, "テクスチャー2_テラスタル中");
    }
    if b.mon(d).last_move.is_none() {
        return fail(b, c, "テクスチャー2_相手未行動");
    }
    if テクスチャー2_取得_変更候補タイプ(b, a, d).is_empty() {
        return fail(b, c, "テクスチャー2_変更先タイプなし");
    }
    HR::cont(v)
}

/// `テクスチャー_apply` (`:1733`): 一番上の技のタイプの単タイプに。
pub fn テクスチャー_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let m = b.mon_mut(c.attacker);
    let top = m.moves[0].id.data().type_;
    m.mem_switch.clear_type_changes();
    m.mem_switch.move_override_types = Some([top].into_iter().collect());
    HR::cont(v)
}

/// `テクスチャー_can_apply` (`:1746`)。
pub fn テクスチャー_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let m = b.mon(c.attacker);
    if m.is_terastallized {
        return fail(b, c, "テクスチャー_テラスタル");
    }
    let top = m.moves[0].id.data().type_;
    if m.types().contains(&top) {
        return fail(b, c, "テクスチャー_タイプ同じ");
    }
    HR::cont(v)
}

/// `てっぺき_boost_attacker_def` (`:1771`)。
pub fn てっぺき_boost_attacker_def(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Def, 2)], 1.0)
}

/// `テレポート_apply` (`:1775`)。
pub fn テレポート_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    b.state_mut(c.attacker.seat()).interrupt = Interrupt::Pivot;
    HR::cont(v)
}

/// `テレポート_check` (`:1785`, ON_TRY_MOVE_1): 控えの生存のみを見る (とらわれ無視)。
pub fn テレポート_check(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let seat = c.attacker.seat();
    let st = b.state(seat);
    if !st.bench().iter().any(|&i| st.team[i as usize].alive()) {
        return fail(b, c, "テレポート_交代不可");
    }
    HR::cont(v)
}

/// `てんしのキッス_apply` (`:1803`)。
pub fn てんしのキッス_apply(b: &mut Battle, c: &mut AttackCtx, _v: PyVal) -> HR<PyVal> {
    HR::cont(PyVal::Bool(b.apply_confusion(c.defender, Some(c.attacker))))
}

/// `デコレーション_boost_defender_atk_spa` (`:1810`)。
pub fn デコレーション_boost_defender_atk_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Atk, 2), (Stat::Spa, 2)], 1.0)
}

/// `でんじは_apply_ailment_to_defender` (`:1815`)。
pub fn でんじは_apply_ailment_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 1.0)
}

/// `でんじは_can_apply` (`:1819`): タイプ相性で無効なら MOVE_IMMUNED。
pub fn でんじは_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if b.calc_def_type_modifier(c) == 0 {
        let payload = Payload::Failure {
            mv: Some(c.mv.id),
            reason: ReasonStr::Static("タイプ無効"),
        };
        b.log(LogSrc::Mon(c.attacker), LogCode::MoveImmuned, payload);
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `でんじふゆう_apply` (`:1831`): 5 ターン。
pub fn でんじふゆう_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let init = VolatileInit {
        count: Some(5),
        ..Default::default()
    };
    apply_volatile_to_attacker(b, c, v, Volatile::MagnetRise, init, 1.0)
}

/// `でんじふゆう_check_can_use` (`:1836`, ON_TRY_MOVE_1)。
pub fn でんじふゆう_check_can_use(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let m = b.mon(c.attacker);
    if m.has_volatile(Volatile::Ingrain) || m.has_volatile(Volatile::SmackDown) {
        return fail(b, c, "でんじふゆう_接地状態");
    }
    HR::cont(v)
}

/// `とおせんぼう_apply` (`:1848`)。
pub fn とおせんぼう_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Trapped, VolatileInit::default(), 1.0)
}

/// `とおぼえ_boost_attacker_atk` (`:1853`)。
pub fn とおぼえ_boost_attacker_atk(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Atk, 1)], 1.0)
}

/// `とぐろをまく_modify_attacker_stats` (`:1858`)。
pub fn とぐろをまく_modify_attacker_stats(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let s = [(Stat::Atk, 1), (Stat::Def, 1), (Stat::Accuracy, 1)];
    modify_attacker_stats(b, c, v, &s, 1.0)
}

/// `とける_boost_attacker_def` (`:1862`)。
pub fn とける_boost_attacker_def(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Def, 2)], 1.0)
}

/// `トリックルーム_activate_global_field` (`:1866`): 発動中なら解除。
pub fn トリックルーム_activate_global_field(
    b: &mut Battle,
    _c: &mut AttackCtx,
    _v: PyVal,
) -> HR<PyVal> {
    if b.global.slots[GlobalField::TrickRoom as usize].is_active() {
        return HR::cont(PyVal::Bool(b.deactivate_global(GlobalField::TrickRoom)));
    }
    HR::cont(PyVal::Bool(b.activate_global(GlobalField::TrickRoom, 5)))
}

/// `トーチカ_apply` (`:1873`)。
pub fn トーチカ_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_attacker(
        b,
        c,
        v,
        Volatile::BanefulBunker,
        VolatileInit::default(),
        1.0,
    )
}

/// `どくガス_apply_ailment_to_defender` (`:1877`)。
pub fn どくガス_apply_ailment_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Poison, None, 1.0)
}

/// `どくどく_accuracy` (`:1881`, ON_MODIFY_ACCURACY): どくタイプが使うと必中 (None)。
pub fn どくどく_accuracy(b: &mut Battle, c: &mut AttackCtx, v: Option<i32>) -> HR<Option<i32>> {
    if b.mon(c.attacker).types().contains(&Type::Poison) {
        return HR::cont(None);
    }
    HR::cont(v)
}

/// `どくどく_apply_ailment_to_defender` (`:1888`)。
pub fn どくどく_apply_ailment_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Toxic, None, 1.0)
}

/// `どくのいと_apply` (`:1892`): すばやさ -2 と どく は独立 (どちらかが成功すれば成功)。
pub fn どくのいと_apply(b: &mut Battle, c: &mut AttackCtx, _v: PyVal) -> HR<PyVal> {
    let d = def(c);
    let stat_changed = !b
        .modify_stats(d, &[(Stat::Spe, -2)], Some(c.attacker), StatReason::None)
        .is_empty();
    let opts = AilmentOpts {
        source: Some(c.attacker),
        ..Default::default()
    };
    let ailment_applied = b.apply_ailment(d, Ailment::Poison, opts);
    HR::cont(PyVal::Bool(stat_changed || ailment_applied))
}

/// `どくのこな_apply_ailment_to_defender` (`:1904`)。
pub fn どくのこな_apply_ailment_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Poison, None, 1.0)
}

/// `どくびし_set_field` (`:1908`): 最大 2 層。
pub fn どくびし_set_field(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    if !b.activate_side(def(c).seat(), SideField::ToxicSpikes, 1) {
        return HR::stop(PyVal::Bool(false));
    }
    HR::cont(v)
}

/// `ドわすれ_boost_attacker_spd` (`:1916`)。
pub fn ドわすれ_boost_attacker_spd(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spd, 2)], 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;

    fn sh(
        b: &mut Battle,
        f: fn(&mut Battle, &mut AttackCtx, PyVal) -> HR<PyVal>,
        mv: Move,
    ) -> HR<PyVal> {
        let mut c = attack_ctx(b, 0, mv);
        f(b, &mut c, PyVal::Bool(true))
    }

    #[test]
    fn stockpile_counts_to_three() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Stockpile);
        for _ in 0..3 {
            assert_eq!(
                たくわえる_check_can_use(&mut b, &mut c, true),
                HR::cont(true)
            );
            たくわえる_apply(&mut b, &mut c, PyVal::Bool(true));
        }
        let a = active(&b, 0);
        assert_eq!(
            b.mon(a).get_volatile(Volatile::Stockpile).unwrap().count,
            Some(3)
        );
        assert_eq!(b.mon(a).boosts[Stat::Def.idx()], 3);
        assert_eq!(
            たくわえる_check_can_use(&mut b, &mut c, true),
            HR::stop(false)
        );
    }

    #[test]
    fn strength_sap_heals_by_ranked_atk() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let (a, d) = (active(&b, 0), foe_of(&b, 0));
        b.mon_mut(a).hp = 1;
        b.mon_mut(d).boosts[Stat::Atk.idx()] = 1;
        let atk = (b.mon(d).stats[1] as f64 * 1.5) as u16;
        sh(&mut b, ちからをすいとる_apply, Move::StrengthSap);
        assert_eq!(b.mon(a).hp, (1 + atk).min(b.mon(a).max_hp()));
        assert_eq!(b.mon(d).boosts[Stat::Atk.idx()], 0);
        let mut c = attack_ctx(&b, 0, Move::StrengthSap);
        b.mon_mut(d).boosts[Stat::Atk.idx()] = -6;
        assert_eq!(
            ちからをすいとる_can_apply(&mut b, &mut c, true),
            HR::stop(false)
        );
    }

    #[test]
    fn acupressure_random_stat() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let r = sh(&mut b, つぼをつく_modify_attacker_stats, Move::Acupressure);
        let PyVal::Stats(s) = r.value else { panic!() };
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].1, 2);
        let a = active(&b, 0);
        b.mon_mut(a).boosts = [0, 6, 6, 6, 6, 6, 6, 6];
        assert_eq!(
            sh(&mut b, つぼをつく_modify_attacker_stats, Move::Acupressure),
            HR::cont(PyVal::Bool(false))
        );
    }

    #[test]
    fn conversion_changes_type() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let a = active(&b, 0);
        b.mon_mut(a).set_moves(&[Move::Flamethrower]);
        let mut c = attack_ctx(&b, 0, Move::Conversion);
        assert_eq!(テクスチャー_can_apply(&mut b, &mut c, true), HR::cont(true));
        テクスチャー_apply(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.mon(a).types().as_slice(), &[Type::Fire]);
        assert_eq!(
            テクスチャー_can_apply(&mut b, &mut c, true),
            HR::stop(false)
        );
    }

    #[test]
    fn conversion2_candidates() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let (a, d) = (active(&b, 0), foe_of(&b, 0));
        let mut c = attack_ctx(&b, 0, Move::Conversion2);
        assert_eq!(
            テクスチャー2_can_apply(&mut b, &mut c, true),
            HR::stop(false)
        );
        b.mon_mut(d).last_move = Some(crate::state::LastMove {
            id: Move::Tackle,
            slot: None,
        });
        // ノーマル技を半減以下: いわ・ゴースト・はがね
        let cands = テクスチャー2_取得_変更候補タイプ(&b, a, d);
        assert_eq!(cands.as_slice(), &[Type::Rock, Type::Ghost, Type::Steel]);
        テクスチャー2_apply(&mut b, &mut c, PyVal::Bool(true));
        assert!(cands.contains(&b.mon(a).types()[0]));
    }

    #[test]
    fn thunder_wave_ground_immune() {
        let mut b = battle1(Species::Pikachu, Species::Sandshrew);
        let mut c = attack_ctx(&b, 0, Move::ThunderWave);
        assert_eq!(でんじは_can_apply(&mut b, &mut c, true), HR::stop(false));
        assert_eq!(log_codes(&b).last(), Some(&LogCode::MoveImmuned));
    }

    #[test]
    fn trick_room_toggles() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        sh(
            &mut b,
            トリックルーム_activate_global_field,
            Move::TrickRoom,
        );
        assert!(b.global.slots[GlobalField::TrickRoom as usize].is_active());
        sh(
            &mut b,
            トリックルーム_activate_global_field,
            Move::TrickRoom,
        );
        assert!(!b.global.slots[GlobalField::TrickRoom as usize].is_active());
    }

    #[test]
    fn toxic_accuracy_and_toxic_thread() {
        let mut b = battle1(Species::Ekans, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Toxic);
        assert_eq!(どくどく_accuracy(&mut b, &mut c, Some(90)), HR::cont(None));
        let r = sh(&mut b, どくのいと_apply, Move::ToxicThread);
        assert_eq!(r.value, PyVal::Bool(true));
        let d = foe_of(&b, 0);
        assert_eq!(b.mon(d).boosts[Stat::Spe.idx()], -2);
        assert_eq!(b.mon(d).ailment.id, Ailment::Poison);
    }

    #[test]
    fn toxic_spikes_two_layers() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        for _ in 0..2 {
            assert_eq!(
                sh(&mut b, どくびし_set_field, Move::ToxicSpikes),
                HR::cont(PyVal::Bool(true))
            );
        }
        assert_eq!(
            sh(&mut b, どくびし_set_field, Move::ToxicSpikes),
            HR::stop(PyVal::Bool(false))
        );
    }

    #[test]
    fn teleport_needs_bench() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Teleport);
        assert_eq!(テレポート_check(&mut b, &mut c, true), HR::stop(false));
    }
}
