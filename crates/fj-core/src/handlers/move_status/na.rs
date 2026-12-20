//! `handlers/move_status.py`: 先頭が「na」行の関数。

use crate::event::{effect_handlers, EffectRef, EventId};
#[allow(unused_imports)]
use crate::handlers::prelude::*;
use crate::state::Subject;

/// MOVE_FAILED (`FailureLogPayload(move=ctx.move.name, display_reason=reason)`) を attacker に出して `HR(False, stop)`。
fn fail(b: &mut Battle, c: &AttackCtx, reason: &'static str) -> HR<bool> {
    let p = Payload::Failure {
        mv: Some(c.mv.id),
        reason: ReasonStr::Static(reason),
    };
    b.log(LogSrc::Mon(c.attacker), LogCode::MoveFailed, p);
    HR::stop(false)
}

/// ON_STATUS_HIT 版の失敗 (値は PyVal)。
fn fail_hit(b: &mut Battle, c: &AttackCtx, reason: &'static str) -> HR<PyVal> {
    fail(b, c, reason);
    HR::stop(PyVal::Bool(false))
}

fn def(c: &AttackCtx) -> MonRef {
    c.defender.expect("defender が無い")
}

/// 技 `mv` 自身の `events` のハンドラを attacker から一時的に off/on する
/// (ねごと/まねっこ/ゆびをふる の `battle.events.off/on(event, h, ctx.attacker)`)。共通化候補。
fn toggle_move_handlers(b: &mut Battle, mv: Move, att: MonRef, events: &[EventId], on: bool) {
    let hs = effect_handlers(EffectRef::Move(mv));
    for &e in events {
        for &(ev, key) in hs.iter().filter(|(ev, _)| *ev == e) {
            if on {
                b.reg.on(ev, key, Subject::Mon(att));
            } else {
                b.reg.off(ev, key, Subject::Mon(att));
            }
        }
    }
}

/// `ないしょばなし_lower_defender_spa` (`handlers/move_status.py:1920`)。
pub fn ないしょばなし_lower_defender_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spa, -1)], 1.0)
}

/// `なかまづくり_can_apply` (`:1924`)。
pub fn なかまづくり_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let d = def(c);
    let att_ab = b.mon(c.attacker).ability.id;
    let def_ab = b.mon(d).ability.id;
    if def_ab == Ability::Truant
        || b.mon(d).ability.has_flag(AbilityFlag::Protected)
        || b.mon(c.attacker).ability.has_flag(AbilityFlag::Uncopyable)
        || att_ab == def_ab
        || b.is_ability_change_blocked(d)
    {
        return fail(b, c, "なかまづくり");
    }
    HR::cont(v)
}

/// `なかまづくり_change_defender_ability` (`:1952`)。
pub fn なかまづくり_change_defender_ability(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let a = b.mon(c.attacker).ability.id;
    b.change_ability(def(c), a);
    HR::cont(v)
}

/// `なかよくする_lower_defender_atk` (`:1959`)。
pub fn なかよくする_lower_defender_atk(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Atk, -1)], 1.0)
}

/// `なきごえ_lower_defender_atk` (`:1964`)。
pub fn なきごえ_lower_defender_atk(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Atk, -1)], 1.0)
}

/// `なまける_heal_self` (`:1969`)。HP 満タンなら失敗。
pub fn なまける_heal_self(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let m = b.mon(c.attacker);
    if m.hp == m.max_hp() {
        return HR::stop(PyVal::Bool(false));
    }
    b.modify_hp(c.attacker, HpDelta::Ratio(0.5), None, HpReason::None);
    HR::cont(v)
}

/// `なみだめ_lower_defender_atk_spa` (`:1978`)。
pub fn なみだめ_lower_defender_atk_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Atk, -1), (Stat::Spa, -1)], 1.0)
}

/// `なやみのタネ_can_apply` (`:1983`)。ふみん/なまけ は base_name で判定。
pub fn なやみのタネ_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let d = def(c);
    let ab = &b.mon(d).ability;
    let pre =
        ab.has_flag(AbilityFlag::Protected) || matches!(ab.id, Ability::Insomnia | Ability::Truant);
    if pre || b.is_ability_change_blocked(d) {
        return fail(b, c, "なやみのタネ");
    }
    HR::cont(v)
}

/// `なやみのタネ_change_ability` (`:2010`)。
pub fn なやみのタネ_change_ability(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    b.change_ability(def(c), Ability::Insomnia);
    HR::cont(v)
}

/// `なりきり_can_apply` (`:2017`)。
pub fn なりきり_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let d = def(c);
    let aa = &b.mon(c.attacker).ability;
    let da = &b.mon(d).ability;
    let pre = da.has_flag(AbilityFlag::Uncopyable)
        || da.id == Ability::WonderGuard
        || aa.has_flag(AbilityFlag::Protected)
        || aa.id == da.id;
    if pre || b.is_ability_change_blocked(c.attacker) {
        return fail(b, c, "なりきり");
    }
    HR::cont(v)
}

/// `_ability_name_to_copy` (`:455`): とくせいなし状態なら `ability.name` (無効なら なし)、それ以外 base_name。
/// うつしえ (H-ms1) と共通 → 共通化候補。
fn ability_name_to_copy(b: &Battle, mon: MonRef) -> Ability {
    let m = b.mon(mon);
    if m.has_volatile(Volatile::NoAbility) {
        m.ability.name()
    } else {
        m.ability.id
    }
}

/// `なりきり_change_ability` (`:2046`)。
pub fn なりきり_change_ability(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let a = ability_name_to_copy(b, def(c));
    b.change_ability(c.attacker, a);
    HR::cont(v)
}

/// `にほんばれ_activate_weather` (`:2058`)。
pub fn にほんばれ_activate_weather(b: &mut Battle, c: &mut AttackCtx, _v: PyVal) -> HR<PyVal> {
    HR::cont(PyVal::Bool(b.apply_weather(
        Weather::Sun,
        5,
        Some(c.attacker),
    )))
}

/// `にらみつける_lower_defender_def` (`:2062`)。
pub fn にらみつける_lower_defender_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Def, -1)], 1.0)
}

/// `ニードルガード_apply` (`:2067`)。
pub fn ニードルガード_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_attacker(b, c, v, Volatile::SpikyShield, VolatileInit::default(), 1.0)
}

/// `ねがいごと_can_apply` (`:2072`)。
pub fn ねがいごと_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let seat = c.attacker.seat();
    if b.field_count(Field::Wish, Some(seat)) > 0 {
        return fail(b, c, "ねがいごと");
    }
    HR::cont(v)
}

/// `ねがいごと_set_side_field` (`:2084`): activate(2) 後に heal = 最大 HP // 2。
pub fn ねがいごと_set_side_field(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let seat = c.attacker.seat();
    b.activate_side(seat, SideField::Wish, 2);
    let heal = b.mon(c.attacker).max_hp() / 2;
    b.sides[seat as usize].slots[SideField::Wish as usize].heal = heal;
    HR::cont(v)
}

/// `ねごと_check_sleep` (`:2094`, ON_TRY_MOVE_1): ねむり扱い (ゆめうつつ含む) でなければ失敗。
pub fn ねごと_check_sleep(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if !b.mon(c.attacker).ailment.id.data().is_sleep {
        return fail(b, c, "ねごと_ねむり状態でない");
    }
    HR::cont(v)
}

/// `ねごと_select_and_execute` (`:2109`): non_negoto 以外のスロット技から [R] choice → run_move。
/// 実行中はねごと自身の ON_TRY_MOVE_1 / ON_STATUS_HIT を off。
pub fn ねごと_select_and_execute(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let att = c.attacker;
    let cands: arrayvec::ArrayVec<u8, 4> = b
        .mon(att)
        .moves
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.id.data().has_flag(MoveFlag::NonNegoto))
        .map(|(i, _)| i as u8)
        .collect();
    if cands.is_empty() {
        return fail_hit(b, c, "ねごと_候補技なし");
    }
    let i = cands[b.rng().choice_index(cands.len())];
    let chosen = ActiveMove::from_slot(att, i, &b.mon(att).moves[i as usize]);
    b.mon_mut(att).mem_turn.sleep_talk_active = true;
    let evs = [EventId::OnTryMove1, EventId::OnStatusHit];
    toggle_move_handlers(b, c.mv.id, att, &evs, false);
    b.run_move(att, chosen);
    toggle_move_handlers(b, c.mv.id, att, &evs, true);
    b.mon_mut(att).mem_turn.sleep_talk_active = false;
    HR::cont(v)
}

/// `ねごと_suppress_pp` (`:2164`)。
pub fn ねごと_suppress_pp(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if b.mon(c.attacker).mem_turn.sleep_talk_active {
        return HR::stop(0);
    }
    HR::cont(v)
}

/// `ねばねばネット_set_side_field` (`:2171`)。
pub fn ねばねばネット_set_side_field(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let seat = def(c).seat();
    if !b.activate_side(seat, SideField::StickyWeb, 1) {
        return HR::stop(PyVal::Bool(false));
    }
    HR::cont(v)
}

/// `ねむりごな_apply_ailment_to_defender` (`:2179`)。
pub fn ねむりごな_apply_ailment_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Sleep, None, 1.0)
}

/// `ねむる_apply` (`:2183`): ねむり (count=3, overwrite) 付与に成功したときだけ全回復。
pub fn ねむる_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    let opts = AilmentOpts {
        count: Some(3),
        source: Some(mon),
        overwrite: true,
        ..Default::default()
    };
    if !b.apply_ailment(mon, Ailment::Sleep, opts) {
        return fail_hit(b, c, "ねむる");
    }
    let m = b.mon(mon);
    let heal = m.max_hp() as i32 - m.hp as i32;
    b.modify_hp(mon, HpDelta::Value(heal), None, HpReason::None);
    HR::cont(v)
}

/// `ねむる_check` (`:2209`, ON_TRY_MOVE_1)。
pub fn ねむる_check(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let mon = c.attacker;
    let m = b.mon(mon);
    if m.hp == m.max_hp() || m.has_ailment(&[Ailment::Sleep]) {
        return fail(b, c, "ねむる");
    }
    if b.terrain() == Terrain::ElectricTerrain && !b.is_floating(mon) {
        return fail(b, c, "エレキフィールド");
    }
    if b.terrain() == Terrain::MistyTerrain && !b.is_floating(mon) {
        return fail(b, c, "ミストフィールド");
    }
    let m = b.mon(mon);
    if m.has_volatile(Volatile::Uproar) || m.has_volatile(Volatile::UproarState) {
        return fail(b, c, "さわぐ");
    }
    HR::cont(v)
}

/// `ねむる_check_apply` (`:2261`, ON_BEFORE_APPLY_MOVE) = ねむる_check。
pub fn ねむる_check_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    ねむる_check(b, c, v)
}

/// `ねをはる_apply` (`:2269`)。
pub fn ねをはる_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_attacker(b, c, v, Volatile::Ingrain, VolatileInit::default(), 1.0)
}

/// `のみこむ_apply` (`:2274`): たくわえ回数に応じて回復 → ランクを戻す → たくわえる 解除。
pub fn のみこむ_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    let count = b
        .mon(mon)
        .get_volatile(Volatile::Stockpile)
        .expect("のみこむ: たくわえる が無い (jpoke KeyError)")
        .count
        .unwrap_or(0);
    let r = match count.min(3) {
        2 => 0.5,
        3 => 1.0,
        _ => 0.25,
    };
    b.modify_hp(mon, HpDelta::Ratio(r), None, HpReason::None);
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

/// `のみこむ_check_can_use` (`:2288`, ON_TRY_MOVE_1)。
pub fn のみこむ_check_can_use(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let st = b.mon(c.attacker).get_volatile(Volatile::Stockpile);
    if st.is_none() || st.unwrap().count == Some(0) {
        return fail(b, c, "のみこむ");
    }
    HR::cont(v)
}

/// `のろい_apply` (`:2303`): ゴーストなら HP 1/2 消費 + のろい、それ以外は A+1 B+1 S-1。
pub fn のろい_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    if b.has_type(mon, Type::Ghost) {
        let cost = (b.mon(mon).max_hp() / 2) as i32;
        b.modify_hp(mon, HpDelta::Value(-cost), Some(mon), HpReason::SelfCost);
        return apply_volatile_to_defender(b, c, v, Volatile::Curse, VolatileInit::default(), 1.0);
    }
    modify_attacker_stats(
        b,
        c,
        v,
        &[(Stat::Atk, 1), (Stat::Def, 1), (Stat::Spe, -1)],
        1.0,
    )
}

/// `のろい_can_apply` (`:2321`)。
pub fn のろい_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if !b.has_type(c.attacker, Type::Ghost) {
        return HR::cont(v);
    }
    if b.mon(def(c)).has_volatile(Volatile::Curse) {
        return fail(b, c, "のろい_すでに状態変化");
    }
    HR::cont(v)
}
