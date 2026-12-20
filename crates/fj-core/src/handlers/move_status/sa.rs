//! `handlers/move_status.py`: 先頭が「sa」行の関数。

use crate::event::{effect_handlers, EffectRef, EventId};
use crate::handlers::prelude::*;
use crate::state::{BatonData, Interrupt, Subject};

/// 失敗ログ (MOVE_FAILED, display_reason) を出して `HandlerReturn(value=False, stop_event=True)`。
fn fail(b: &mut Battle, c: &AttackCtx, reason: &'static str) -> HR<bool> {
    let payload = Payload::Failure {
        mv: Some(c.mv.id),
        reason: ReasonStr::Static(reason),
    };
    b.log(LogSrc::Mon(c.attacker), LogCode::MoveFailed, payload);
    HR::stop(false)
}

fn def(c: &AttackCtx) -> MonRef {
    c.defender.expect("defender が無い")
}

/// `state.bench` (選出のうち active 以外) の MonRef。
fn bench(b: &Battle, seat: u8) -> impl Iterator<Item = MonRef> {
    b.state(seat)
        .bench()
        .into_iter()
        .map(move |i| MonRef::new(seat, i))
}

/// `_INSTRUCT_BLOCKED_MOVES` (`handlers/move_status.py:74`)。技データに無い名前も含むため文字列で持つ。
const _INSTRUCT_BLOCKED_MOVES: &[&str] = &[
    "さいはい",
    "オウムがえし",
    "さきどり",
    "しぜんのちから",
    "ねごと",
    "ねこのて",
    "まねっこ",
    "ゆびをふる",
    "スケッチ",
    "ものまね",
    "へんしん",
    "がんせきほう",
    "ギガインパクト",
    "スターアサルト",
    "ときのほうこう",
    "ハードプラント",
    "ハイドロカノン",
    "はかいこうせん",
    "ブラストバーン",
    "プリズムレーザー",
    "ムゲンダイビーム",
    "ソーラービーム",
    "ソーラーブレード",
    "そらをとぶ",
    "あなをほる",
    "ダイビング",
    "ゴーストダイブ",
    "シャドーダイブ",
    "ゴッドバード",
    "メテオビーム",
    "エレクトロビーム",
    "コールドフレア",
    "フリーズボルト",
    "ブラッドムーン",
    "デカハンマー",
    "あばれる",
    "げきりん",
    "はなびらのまい",
    "さわぐ",
    "アイスボール",
    "ころがる",
    "がまん",
    "きあいパンチ",
    "くちばしキャノン",
    "トラップシェル",
    "キングシールド",
    "ブロッキング",
    "ゲップ",
    "わるあがき",
    "ダイマックスほう",
    "おいわい",
    "てをつなぐ",
    "ダークアクセル",
    "バーンアクセル",
    "ファイトアクセル",
    "ポイズンアクセル",
    "マジカルアクセル",
];

/// `さいきのいのり_check` (`:944`): 控えにひんしが居なければ失敗。
pub fn さいきのいのり_check(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if !bench(b, c.attacker.seat()).any(|m| b.mon(m).fainted()) {
        return fail(b, c, "さいきのいのり_ひんしなし");
    }
    HR::cont(v)
}

/// `さいきのいのり_revive` (`:957`): 選出順で最初のひんしを最大 HP の 1/2 (最低 1) で復活。
pub fn さいきのいのり_revive(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let target = bench(b, c.attacker.seat())
        .find(|&m| b.mon(m).fainted())
        .expect("さいきのいのり_revive: ひんしの控えが無い");
    let heal = (b.mon(target).max_hp() as i32 / 2).max(1);
    b.modify_hp(
        target,
        HpDelta::Value(heal),
        Some(c.attacker),
        HpReason::None,
    );
    HR::cont(v)
}

/// `サイコフィールド_activate_terrain` (`:975`)。
pub fn サイコフィールド_activate_terrain(
    b: &mut Battle,
    _c: &mut AttackCtx,
    _v: PyVal,
) -> HR<PyVal> {
    HR::cont(PyVal::Bool(b.apply_terrain(
        Terrain::PsychicTerrain,
        5,
        None,
    )))
}

/// 最後に PP を消費した技のスロット添字。
fn pp_consumed_slot(b: &Battle, mon: MonRef) -> Option<u8> {
    let m = b.mon(mon);
    m.pp_consumed_move.and_then(|mv| m.find_move(mv))
}

/// `さいはい_can_apply` (`:980`)。
pub fn さいはい_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let d = def(c);
    let ok = pp_consumed_slot(b, d).is_some_and(|i| {
        let s = &b.mon(d).moves[i as usize];
        !_INSTRUCT_BLOCKED_MOVES.contains(&s.id.name()) && s.pp > 0
    });
    if !ok {
        return fail(b, c, "さいはい");
    }
    HR::cont(v)
}

/// `さいはい_instruct` (`:1003`): 指示中はさいはい自身の ON_BEFORE_APPLY_MOVE / ON_STATUS_HIT を外し、
/// 相手に最後に PP を消費した技を run_move させる (終了後に登録し直す = 末尾に追加)。
pub fn さいはい_instruct(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = def(c);
    let idx = pp_consumed_slot(b, d).expect("さいはい_instruct: 技が無い");
    let suppressed = [EventId::OnBeforeApplyMove, EventId::OnStatusHit];
    let hs = effect_handlers(EffectRef::Move(c.mv.id));
    let subject = Subject::Mon(c.attacker);
    for ev in suppressed {
        for &(e, k) in hs.iter().filter(|(e, _)| *e == ev) {
            b.reg.off(e, k, subject);
        }
    }
    let am = ActiveMove::from_slot(d, idx, &b.mon(d).moves[idx as usize]);
    b.run_move(d, am);
    for ev in suppressed {
        for &(e, k) in hs.iter().filter(|(e, _)| *e == ev) {
            b.reg.on(e, k, subject);
        }
    }
    HR::cont(v)
}

/// `さいみんじゅつ_apply_ailment_to_defender` (`:1041`)。
pub fn さいみんじゅつ_apply_ailment_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Sleep, None, 1.0)
}

/// `さむいギャグ_activate_weather_and_pivot` (`:1046`)。
pub fn さむいギャグ_activate_weather_and_pivot(
    b: &mut Battle,
    c: &mut AttackCtx,
    _v: PyVal,
) -> HR<PyVal> {
    let weather_changed = b.apply_weather(Weather::Snow, 5, Some(c.attacker));
    let seat = c.attacker.seat();
    let can_switch = b.can_switch(seat);
    if can_switch {
        b.state_mut(seat).interrupt = Interrupt::Pivot;
    }
    if !weather_changed && !can_switch {
        return HR::stop(PyVal::Bool(false));
    }
    HR::cont(PyVal::Bool(true))
}

/// `しっぽきり_apply` (`:1066`): HP 消費 → みがわり → バトン流用で引き継ぎ → ピボット。
pub fn しっぽきり_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    let seat = mon.seat();
    let cost = (b.mon(mon).max_hp() as i32 + 1) / 2;
    b.modify_hp(mon, HpDelta::Value(-cost), None, HpReason::None);
    let hp = b.mon(mon).max_hp() / 4;
    let init = VolatileInit {
        hp,
        ..Default::default()
    };
    b.apply_volatile(mon, Volatile::Substitute, init.clone());
    let mut volatiles = arrayvec::ArrayVec::new();
    volatiles.push((Volatile::Substitute, init));
    let st = b.state_mut(seat);
    st.baton_pass = Some(BatonData {
        boosts: None,
        volatiles,
    });
    st.interrupt = Interrupt::Pivot;
    HR::cont(v)
}

/// `しっぽきり_check` (`:1093`)。
pub fn しっぽきり_check(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let mon = c.attacker;
    if b.mon(mon).has_volatile(Volatile::Substitute) {
        return fail(b, c, "しっぽきり_みがわり中");
    }
    let m = b.mon(mon);
    if m.hp as i32 <= (m.max_hp() as i32 + 1) / 2 {
        return fail(b, c, "しっぽきり_HP不足");
    }
    if !b.can_switch(mon.seat()) {
        return fail(b, c, "しっぽきり_交代不可");
    }
    HR::cont(v)
}

/// `しっぽをふる_lower_defender_def` (`:1129`)。
pub fn しっぽをふる_lower_defender_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Def, -1)], 1.0)
}

/// `しびれごな_apply_ailment_to_defender` (`:1133`)。
pub fn しびれごな_apply_ailment_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 1.0)
}

/// `しょうりのまい_modify_attacker_stats` (`:1138`)。
pub fn しょうりのまい_modify_attacker_stats(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let s = [(Stat::Atk, 1), (Stat::Def, 1), (Stat::Spe, 1)];
    modify_attacker_stats(b, c, v, &s, 1.0)
}

/// `しろいきり_set_side_field` (`:1143`)。
pub fn しろいきり_set_side_field(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let a = c.attacker;
    if !b.apply_side(a.seat(), SideField::Mist, 5, Some(a)) {
        return HR::stop(PyVal::Bool(false));
    }
    HR::cont(v)
}

/// `しんぴのまもり_set_side_field` (`:1151`)。
pub fn しんぴのまもり_set_side_field(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if !b.activate_side(c.attacker.seat(), SideField::Safeguard, 5) {
        return HR::stop(PyVal::Bool(false));
    }
    HR::cont(v)
}

/// `シンプルビーム_can_apply` (`:1159`)。
pub fn シンプルビーム_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let d = def(c);
    let ab = b.mon(d).ability.id;
    if ab == Ability::Truant
        || b.mon(d).ability.has_flag(AbilityFlag::Protected)
        || ab == Ability::Simple
        || b.is_ability_change_blocked(d)
    {
        return fail(b, c, "シンプルビーム");
    }
    HR::cont(v)
}

/// `シンプルビーム_change_ability` (`:1184`)。
pub fn シンプルビーム_change_ability(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    b.change_ability(def(c), Ability::Simple);
    HR::cont(v)
}

/// ランクをコピーする能力 (`:1200`)。
const RANK_STATS: [Stat; 7] = [
    Stat::Atk,
    Stat::Def,
    Stat::Spa,
    Stat::Spd,
    Stat::Spe,
    Stat::Accuracy,
    Stat::Evasion,
];

/// `じこあんじ_copy_ranks` (`:1190`): ランク・急所ランクを直接コピー → しろいハーブ特例。
pub fn じこあんじ_copy_ranks(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let (a, d) = (c.attacker, def(c));
    let mut changed = StatDelta::new();
    for s in RANK_STATS {
        let (ra, rd) = (b.mon(a).boosts[s.idx()], b.mon(d).boosts[s.idx()]);
        if rd != ra {
            changed.push((s, rd - ra));
        }
    }
    for s in RANK_STATS {
        b.mon_mut(a).boosts[s.idx()] = b.mon(d).boosts[s.idx()];
    }
    if !changed.is_empty() {
        let payload = Payload::StatChange {
            stats: changed,
            source: None,
            reason: ReasonStr::Static("じこあんじ"),
        };
        b.log(LogSrc::Mon(a), LogCode::StatChanged, payload);
    }

    let dcr = b.mon(d).critical_rank();
    if b.mon(a).critical_rank() != dcr {
        if b.mon(a).has_volatile(Volatile::CritUp) {
            b.remove_volatile(a, Volatile::CritUp, ReasonStr::Empty);
        }
        if dcr > 0 {
            let init = VolatileInit {
                count: Some(dcr as i16),
                ..Default::default()
            };
            b.apply_volatile(a, Volatile::CritUp, init);
        }
    }

    if b.mon(a).item.name() == Item::WhiteHerb {
        let mut changed = StatDelta::new();
        for s in Stat::ALL {
            let x = b.mon(a).boosts[s.idx()];
            if x < 0 {
                changed.push((s, -x));
            }
        }
        if !changed.is_empty() {
            for &(s, _) in &changed {
                b.mon_mut(a).boosts[s.idx()] = 0;
            }
            let payload = Payload::StatChange {
                stats: changed,
                source: None,
                reason: ReasonStr::Static("しろいハーブ"),
            };
            b.log(LogSrc::Mon(a), LogCode::StatChanged, payload);
            let item = b.mon(a).item.name();
            let payload = Payload::Item {
                item,
                reason: ReasonStr::Empty,
            };
            b.log(LogSrc::Mon(a), LogCode::ItemTriggered, payload);
            b.mon_mut(a).item.revealed = true;
            b.consume_item(a, true);
        }
    }
    HR::cont(v)
}

/// HP 満タンなら失敗、それ以外は最大 HP × r 回復 (じこさいせい / タマゴうみ 等)。
fn heal_ratio(b: &mut Battle, mon: MonRef, r: f64, v: PyVal) -> HR<PyVal> {
    if b.mon(mon).hp == b.mon(mon).max_hp() {
        return HR::stop(PyVal::Bool(false));
    }
    b.modify_hp(mon, HpDelta::Ratio(r), None, HpReason::None);
    HR::cont(v)
}

/// `じこさいせい_heal_self` (`:1249`)。
pub fn じこさいせい_heal_self(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    heal_ratio(b, c.attacker, 1.0 / 2.0, v)
}

/// `じばそうさ_boost_attacker_def_spd` (`:1258`)。
pub fn じばそうさ_boost_attacker_def_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Def, 1), (Stat::Spd, 1)], 1.0)
}

/// `じばそうさ_can_apply` (`:1263`)。
pub fn じばそうさ_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if !matches!(
        b.mon(c.attacker).ability.name(),
        Ability::Plus | Ability::Minus
    ) {
        return fail(b, c, "じばそうさ");
    }
    HR::cont(v)
}

/// `ジャングルヒール_apply` (`:1274`)。
pub fn ジャングルヒール_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    let m = b.mon(mon);
    if m.hp == m.max_hp() && !m.ailment.is_active() {
        return HR::stop(PyVal::Bool(false));
    }
    b.modify_hp(mon, HpDelta::Ratio(1.0 / 4.0), None, HpReason::None);
    b.remove_ailment(mon);
    HR::cont(v)
}

/// `じゅうでん_apply` (`:1287`)。
pub fn じゅうでん_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    let init = VolatileInit {
        source: Some(mon),
        ..Default::default()
    };
    b.apply_volatile(mon, Volatile::Charge, init);
    b.modify_stats(mon, &[(Stat::Spd, 1)], Some(mon), StatReason::None);
    HR::cont(v)
}

/// `じゅうりょく_activate_global_field` (`:1295`)。
pub fn じゅうりょく_activate_global_field(
    b: &mut Battle,
    _c: &mut AttackCtx,
    _v: PyVal,
) -> HR<PyVal> {
    HR::cont(PyVal::Bool(b.activate_global(GlobalField::Gravity, 5)))
}

/// スキルスワップ/さまようたましいで交換できない特性 (`:1316`)。
const UNSWAPPABLE_ABILITIES: [Ability; 5] = [
    Ability::NeutralizingGas,
    Ability::QuarkDrive,
    Ability::Protosynthesis,
    Ability::PoisonPuppeteer,
    Ability::HungerSwitch,
];

/// `スキルスワップ_can_apply` (`:1299`)。
pub fn スキルスワップ_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let (a, d) = (c.attacker, def(c));
    let protected = |b: &Battle, m: MonRef| {
        let ab = &b.mon(m).ability;
        ab.has_flag(AbilityFlag::Protected) && ab.id != Ability::GulpMissile
    };
    if protected(b, a)
        || protected(b, d)
        || UNSWAPPABLE_ABILITIES.contains(&b.mon(a).ability.id)
        || UNSWAPPABLE_ABILITIES.contains(&b.mon(d).ability.id)
        || b.is_ability_change_blocked(a)
        || b.is_ability_change_blocked(d)
    {
        return fail(b, c, "スキルスワップ");
    }
    HR::cont(v)
}

/// `スキルスワップ_swap_ability` (`:1335`)。
pub fn スキルスワップ_swap_ability(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    b.swap_ability(c.attacker, def(c));
    HR::cont(v)
}

/// `すてゼリフ_modify_defender_stats_and_pivot` (`:1342`): ランク低下が成功したときのみ交代
/// (とらわれ無視で控えの生存だけを見る)。
pub fn すてゼリフ_modify_defender_stats_and_pivot(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let result = modify_defender_stats(b, c, v.clone(), &[(Stat::Atk, -1), (Stat::Spa, -1)], 1.0);
    if !result.value.truthy() {
        return result;
    }
    let seat = c.attacker.seat();
    if bench(b, seat).any(|m| b.mon(m).alive()) {
        b.state_mut(seat).interrupt = Interrupt::Pivot;
    }
    HR::cont(v)
}

/// `ステルスロック_set_field` (`:1366`)。
pub fn ステルスロック_set_field(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    if !b.activate_side(def(c).seat(), SideField::StealthRock, 1) {
        return HR::stop(PyVal::Bool(false));
    }
    HR::cont(v)
}

/// `すなあつめ_heal_self` (`:1374`)。
pub fn すなあつめ_heal_self(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    let max = b.mon(mon).max_hp();
    if b.mon(mon).hp == max {
        return HR::stop(PyVal::Bool(false));
    }
    let heal = if b.weather_for(mon) == Weather::Sandstorm {
        round_half_down(max as f64 * 2732.0 / 4096.0)
    } else {
        round_half_down(max as f64 / 2.0)
    };
    b.modify_hp(mon, HpDelta::Value(heal as i32), None, HpReason::None);
    HR::cont(v)
}

/// `すなあらし_activate_weather` (`:1392`)。
pub fn すなあらし_activate_weather(b: &mut Battle, c: &mut AttackCtx, _v: PyVal) -> HR<PyVal> {
    HR::cont(PyVal::Bool(b.apply_weather(
        Weather::Sandstorm,
        5,
        Some(c.attacker),
    )))
}

/// `すなかけ_lower_defender_accuracy` (`:1396`)。
pub fn すなかけ_lower_defender_accuracy(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Accuracy, -1)], 1.0)
}

/// `スピードスワップ_swap_speed` (`:1400`)。
pub fn スピードスワップ_swap_speed(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let (a, d) = (c.attacker, def(c));
    let (sa, sd) = (b.mon(a).get_raw_stat(5), b.mon(d).get_raw_stat(5));
    b.mon_mut(a).set_raw_stat(5, sd);
    b.mon_mut(d).set_raw_stat(5, sa);
    HR::cont(v)
}

/// `すりかえ_release_choice_lock` (`:1413`, ON_MOVE_END priority 110)。
pub fn すりかえ_release_choice_lock(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    let mon = c.attacker;
    if b.mon(mon).has_volatile(Volatile::ChoiceLock) {
        b.remove_volatile(mon, Volatile::ChoiceLock, ReasonStr::Empty);
    }
    HR::cont(v)
}

/// `すりかえ_swap_items` (`:1430`)。
pub fn すりかえ_swap_items(b: &mut Battle, c: &mut AttackCtx, _v: PyVal) -> HR<PyVal> {
    HR::cont(PyVal::Bool(b.swap_items(Some(c.attacker), false)))
}

/// `スレッドトラップ_apply` (`:1441`)。
pub fn スレッドトラップ_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_attacker(b, c, v, Volatile::SilkTrap, VolatileInit::default(), 1.0)
}

/// `せいちょう_boost_attacker_atk_spa` (`:1445`): はれなら +2。
pub fn せいちょう_boost_attacker_atk_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let n = if matches!(
        b.weather_for(c.attacker),
        Weather::Sun | Weather::DesolateLand
    ) {
        2
    } else {
        1
    };
    modify_attacker_stats(b, c, v, &[(Stat::Atk, n), (Stat::Spa, n)], 1.0)
}

/// `そうでん_apply` (`:1453`)。
pub fn そうでん_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Electrify, VolatileInit::default(), 1.0)
}

/// `そうでん_try_move` (`:1458`, ON_TRY_MOVE_1): 相手が行動済みなら失敗。
pub fn そうでん_try_move(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if !b.state(def(c).seat()).command_reserved() {
        return fail(b, c, "そうでん");
    }
    HR::cont(v)
}

/// `ソウルビート_check` (`:1474`)。
pub fn ソウルビート_check(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let m = b.mon(c.attacker);
    let maxed = [Stat::Atk, Stat::Def, Stat::Spa, Stat::Spd, Stat::Spe]
        .iter()
        .all(|s| m.boosts[s.idx()] >= 6);
    if m.hp <= m.max_hp() / 3 || maxed {
        return fail(b, c, "ソウルビート");
    }
    HR::cont(v)
}

/// `ソウルビート_pay_hp_and_boost_all_stats` (`:1490`)。
pub fn ソウルビート_pay_hp_and_boost_all_stats(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let mon = c.attacker;
    b.modify_hp(
        mon,
        HpDelta::Ratio(-1.0 / 3.0),
        Some(mon),
        HpReason::SelfCost,
    );
    let s = [
        (Stat::Atk, 1),
        (Stat::Def, 1),
        (Stat::Spa, 1),
        (Stat::Spd, 1),
        (Stat::Spe, 1),
    ];
    modify_attacker_stats(b, c, v, &s, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;
    use crate::state::PokemonBuild;

    fn sh(
        b: &mut Battle,
        f: fn(&mut Battle, &mut AttackCtx, PyVal) -> HR<PyVal>,
        mv: Move,
    ) -> HR<PyVal> {
        let mut c = attack_ctx(b, 0, mv);
        f(b, &mut c, PyVal::Bool(true))
    }

    #[test]
    fn instruct_list_len() {
        assert_eq!(_INSTRUCT_BLOCKED_MOVES.len(), 57);
    }

    #[test]
    fn revival_blessing() {
        let mut b = battle3(&[Species::Pikachu, Species::Eevee], &[Species::Magikarp]);
        let mut c = attack_ctx(&b, 0, Move::RevivalBlessing);
        assert_eq!(さいきのいのり_check(&mut b, &mut c, true), HR::stop(false));
        b.states[0].team[1].hp = 0;
        assert_eq!(さいきのいのり_check(&mut b, &mut c, true), HR::cont(true));
        さいきのいのり_revive(&mut b, &mut c, PyVal::Bool(true));
        let m = &b.states[0].team[1];
        assert_eq!(m.hp, m.max_hp() / 2);
    }

    #[test]
    fn shed_tail_sets_baton_and_pivot() {
        let mut b = battle3(&[Species::Pikachu, Species::Eevee], &[Species::Magikarp]);
        let mut c = attack_ctx(&b, 0, Move::ShedTail);
        assert_eq!(しっぽきり_check(&mut b, &mut c, true), HR::cont(true));
        let a = active(&b, 0);
        let max = b.mon(a).max_hp();
        しっぽきり_apply(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.mon(a).hp, max - max.div_ceil(2));
        assert_eq!(b.mon(a).sub_hp(), max / 4);
        assert_eq!(b.states[0].interrupt, Interrupt::Pivot);
        assert!(b.states[0].baton_pass.is_some());
        assert_eq!(しっぽきり_check(&mut b, &mut c, true), HR::stop(false));
    }

    #[test]
    fn psych_up_copies_and_logs() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let d = foe_of(&b, 0);
        b.mon_mut(d).boosts[Stat::Atk.idx()] = 2;
        b.mon_mut(d).boosts[Stat::Def.idx()] = -1;
        b.mon_mut(d).set_critical_rank(2);
        sh(&mut b, じこあんじ_copy_ranks, Move::PsychUp);
        let a = active(&b, 0);
        assert_eq!(b.mon(a).boosts[Stat::Atk.idx()], 2);
        assert_eq!(b.mon(a).boosts[Stat::Def.idx()], -1);
        assert_eq!(b.mon(a).critical_rank(), 2);
    }

    #[test]
    fn psych_up_white_herb() {
        let mut p = PokemonBuild::new(Species::Pikachu);
        p.item = Item::WhiteHerb;
        let mut b = battle_with(p, PokemonBuild::new(Species::Magikarp));
        let d = foe_of(&b, 0);
        b.mon_mut(d).boosts[Stat::Def.idx()] = -1;
        b.mon_mut(d).boosts[Stat::Atk.idx()] = 1;
        sh(&mut b, じこあんじ_copy_ranks, Move::PsychUp);
        let a = active(&b, 0);
        assert_eq!(b.mon(a).boosts[Stat::Def.idx()], 0);
        assert_eq!(b.mon(a).boosts[Stat::Atk.idx()], 1);
        assert_eq!(b.mon(a).item.name(), Item::None);
    }

    #[test]
    fn recover_full_fails() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        assert_eq!(
            sh(&mut b, じこさいせい_heal_self, Move::Recover),
            HR::stop(PyVal::Bool(false))
        );
        let a = active(&b, 0);
        b.mon_mut(a).hp = 1;
        sh(&mut b, じこさいせい_heal_self, Move::Recover);
        assert_eq!(b.mon(a).hp, 1 + b.mon(a).max_hp() / 2);
    }

    #[test]
    fn parting_shot_pivots_only_if_lowered() {
        let mut b = battle3(&[Species::Pikachu, Species::Eevee], &[Species::Magikarp]);
        sh(
            &mut b,
            すてゼリフ_modify_defender_stats_and_pivot,
            Move::PartingShot,
        );
        assert_eq!(b.states[0].interrupt, Interrupt::Pivot);
        b.states[0].interrupt = Interrupt::None;
        let d = foe_of(&b, 0);
        b.mon_mut(d).boosts[Stat::Atk.idx()] = -6;
        b.mon_mut(d).boosts[Stat::Spa.idx()] = -6;
        let r = sh(
            &mut b,
            すてゼリフ_modify_defender_stats_and_pivot,
            Move::PartingShot,
        );
        assert!(!r.value.truthy());
        assert_eq!(b.states[0].interrupt, Interrupt::None);
    }

    #[test]
    fn simple_beam_and_skill_swap() {
        let mut p = PokemonBuild::new(Species::Pikachu);
        p.ability = Ability::Static;
        let mut q = PokemonBuild::new(Species::Magikarp);
        q.ability = Ability::SwiftSwim;
        let mut b = battle_with(p, q);
        let mut c = attack_ctx(&b, 0, Move::SkillSwap);
        assert_eq!(
            スキルスワップ_can_apply(&mut b, &mut c, true),
            HR::cont(true)
        );
        スキルスワップ_swap_ability(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.mon(active(&b, 0)).ability.id, Ability::SwiftSwim);
        assert_eq!(b.mon(foe_of(&b, 0)).ability.id, Ability::Static);
        assert_eq!(
            シンプルビーム_can_apply(&mut b, &mut c, true),
            HR::cont(true)
        );
        シンプルビーム_change_ability(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.mon(foe_of(&b, 0)).ability.id, Ability::Simple);
        assert_eq!(
            シンプルビーム_can_apply(&mut b, &mut c, true),
            HR::stop(false)
        );
    }

    #[test]
    fn speed_swap_and_snowscape_pivot() {
        let mut b = battle3(&[Species::Pikachu, Species::Eevee], &[Species::Magikarp]);
        let (a, d) = (active(&b, 0), foe_of(&b, 0));
        let (sa, sd) = (b.mon(a).stats[5], b.mon(d).stats[5]);
        sh(&mut b, スピードスワップ_swap_speed, Move::SpeedSwap);
        assert_eq!((b.mon(a).stats[5], b.mon(d).stats[5]), (sd, sa));
        let r = sh(
            &mut b,
            さむいギャグ_activate_weather_and_pivot,
            Move::ChillyReception,
        );
        assert_eq!(r, HR::cont(PyVal::Bool(true)));
        assert_eq!(b.raw_weather(), Weather::Snow);
        assert_eq!(b.states[0].interrupt, Interrupt::Pivot);
    }

    #[test]
    fn clangorous_soul_checks() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::ClangorousSoul);
        assert_eq!(ソウルビート_check(&mut b, &mut c, true), HR::cont(true));
        let a = active(&b, 0);
        let max = b.mon(a).max_hp();
        ソウルビート_pay_hp_and_boost_all_stats(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.mon(a).hp, max - (max as f64 / 3.0) as u16);
        assert_eq!(b.mon(a).boosts[Stat::Spe.idx()], 1);
        b.mon_mut(a).hp = max / 3;
        assert_eq!(ソウルビート_check(&mut b, &mut c, true), HR::stop(false));
    }
}
