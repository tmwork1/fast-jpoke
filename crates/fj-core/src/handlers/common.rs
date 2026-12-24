//! jpoke `handlers/move.py` (技ハンドラ共通関数。登録されているものは codegen が `handlers::common::<名>` で呼ぶ)
//! と、モジュールをまたぐ共通ユーティリティ。**指揮者のみ編集** (追加要望は依頼, DESIGN §8.2, docs/PHASE3.md)。
//!
//! 追加効果ヘルパ (`modify_*_stats` / `apply_*_to_*`) は jpoke と同じく `resolve_secondary_chance` → [R] `random()`
//! (chance < 1 のときのみ) → 適用、の順。値の扱いは jpoke の `isinstance(value, bool)` 分岐 (`:64-67`) どおり:
//! ON_STATUS_HIT (`PyVal::Bool`) では結果を値にし、ON_HIT / ON_DAMAGE_HIT (int) では値を素通しする。
//!
//! HandlerArg::Volatile 付きで登録されたハンドラは `fn(b, c, v, name: Volatile) -> HR<V>` (codegen が第 4 引数を渡す)。

use arrayvec::ArrayVec;

use crate::handlers::prelude::*;

/// 追加効果の発動判定 (`chance = resolve_secondary_chance(...)`; `chance < 1 and random() >= chance` なら不発)。
/// [R] chance < 1 のときだけ `random()` を 1 回引く。
#[inline]
pub fn roll_secondary(b: &mut Battle, c: &AttackCtx, chance: f64, target: AtkRole) -> bool {
    let chance = b.resolve_secondary_chance(c, chance, target);
    !(chance < 1.0 && b.rng().random() >= chance)
}

/// `modify_attacker_stats` (`handlers/move.py:52`)。自分への効果は `target="attacker"` (りんぷん等で防げない)。
pub fn modify_attacker_stats(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
    stats: &[(Stat, i8)],
    chance: f64,
) -> HR<PyVal> {
    if !roll_secondary(b, c, chance, AtkRole::Attacker) {
        return HR::cont(v);
    }
    let att = c.attacker;
    let result = b.modify_stats(att, stats, Some(att), StatReason::None);
    if v.is_bool() {
        return HR::cont(PyVal::Stats(result));
    }
    HR::cont(v)
}

/// `modify_defender_stats` (`handlers/move.py:77`)。防御側が瀕死なら適用しない (結果は空)。
pub fn modify_defender_stats(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
    stats: &[(Stat, i8)],
    chance: f64,
) -> HR<PyVal> {
    if !roll_secondary(b, c, chance, AtkRole::Defender) {
        return HR::cont(v);
    }
    let def = c.defender.expect("modify_defender_stats: defender が無い");
    let result = if b.mon(def).fainted() {
        StatDelta::new()
    } else {
        b.modify_stats(def, stats, Some(c.attacker), StatReason::None)
    };
    if v.is_bool() {
        return HR::cont(PyVal::Stats(result));
    }
    HR::cont(v)
}

/// `apply_ailment_to_defender` (`handlers/move.py:103`)。値は適用結果 (bool) に置き換わる (jpoke どおり)。
pub fn apply_ailment_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
    ailment: Ailment,
    count: Option<i8>,
    chance: f64,
) -> HR<PyVal> {
    if !roll_secondary(b, c, chance, AtkRole::Defender) {
        return HR::cont(v);
    }
    let def = c
        .defender
        .expect("apply_ailment_to_defender: defender が無い");
    let opts = AilmentOpts {
        count,
        source: Some(c.attacker),
        ..Default::default()
    };
    HR::cont(PyVal::Bool(b.apply_ailment(def, ailment, opts)))
}

/// `apply_volatile_to_attacker` (`handlers/move.py:117`)。`init` は jpoke の `count` + `**kwargs`
/// (`source` は常に attacker で上書き)。値は適用結果 (bool)。
pub fn apply_volatile_to_attacker(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
    volatile: Volatile,
    init: VolatileInit,
    chance: f64,
) -> HR<PyVal> {
    if !roll_secondary(b, c, chance, AtkRole::Attacker) {
        return HR::cont(v);
    }
    let att = c.attacker;
    let init = VolatileInit {
        source: Some(att),
        ..init
    };
    HR::cont(PyVal::Bool(b.apply_volatile(att, volatile, init)))
}

/// `apply_volatile_to_defender` (`handlers/move.py:135`)。値は適用結果 (bool)。
pub fn apply_volatile_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
    volatile: Volatile,
    init: VolatileInit,
    chance: f64,
) -> HR<PyVal> {
    if !roll_secondary(b, c, chance, AtkRole::Defender) {
        return HR::cont(v);
    }
    let def = c
        .defender
        .expect("apply_volatile_to_defender: defender が無い");
    let init = VolatileInit {
        source: Some(c.attacker),
        ..init
    };
    HR::cont(PyVal::Bool(b.apply_volatile(def, volatile, init)))
}

/// jpoke `_apply_type_volatile_to_defender` (`handlers/move_status.py`): 相手のタイプを変える揮発状態を付与する。
/// 別のタイプ変化で上書きされて残った同名の揮発状態は、外してから付与する。
pub fn apply_type_volatile_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
    volatile: Volatile,
) -> HR<PyVal> {
    let def = c
        .defender
        .expect("apply_type_volatile_to_defender: defender が無い");
    if b.mon(def).has_volatile(volatile) {
        b.remove_volatile(def, volatile, ReasonStr::Empty);
    }
    apply_volatile_to_defender(b, c, v, volatile, VolatileInit::default(), 1.0)
}

/// `apply_confusion_to_defender` (`handlers/move.py:150`): [R] 発動後 `randint(2,5)` (apply_confusion 内)。
pub fn apply_confusion_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
    chance: f64,
) -> HR<PyVal> {
    if !roll_secondary(b, c, chance, AtkRole::Defender) {
        return HR::cont(v);
    }
    HR::cont(PyVal::Bool(b.apply_confusion(c.defender, Some(c.attacker))))
}

/// `get_forced_switch_commands_at` (`handlers/move.py:163`): 交代制限を無視した強制交代先 (控えの生存個体)。
/// 戻り値は team 添字 (= `Command::get_switch_command(i)` の i)、team 順。
pub fn get_forced_switch_commands_at(b: &Battle, seat: u8) -> ArrayVec<u8, 6> {
    let st = b.state(seat);
    let bench = st.bench();
    (0..st.team.len() as u8)
        .filter(|i| bench.contains(i) && st.team[*i as usize].alive())
        .collect()
}

/// `gravity_restricted_fail` (`handlers/move.py:186`, ON_TRY_MOVE_1)。
pub fn gravity_restricted_fail(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if b.global.slots[GlobalField::Gravity as usize].is_active() {
        let payload = Payload::Failure {
            mv: Some(c.mv.id),
            reason: ReasonStr::Static("じゅうりょく"),
        };
        b.log(LogSrc::Mon(c.attacker), LogCode::MoveFailed, payload);
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `charge_into_volatile` (`handlers/move.py:201`, ON_MOVE_CHARGE, jpoke lambda): ため 1 ターン目は揮発状態
/// (count=1, move_name=実際の技) を付与して停止。2 ターン目は素通し。
pub fn charge_into_volatile(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
    name: Volatile,
) -> HR<bool> {
    let att = c.attacker;
    if !b.mon(att).has_volatile(name) {
        let init = VolatileInit {
            count: Some(1),
            source: Some(att),
            move_name: Some(c.mv.id),
            ..Default::default()
        };
        b.apply_volatile(att, name, init);
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `suppress_pp_on_charge_continuation` (`handlers/move.py:228`, ON_MODIFY_PP_CONSUMED, jpoke lambda)。
pub fn suppress_pp_on_charge_continuation(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
    name: Volatile,
) -> HR<i32> {
    if b.mon(c.attacker).has_volatile(name) {
        return HR::stop(0);
    }
    HR::cont(v)
}

// ---------------------------------------------------------------------------
// モジュールをまたぐ小物 (jpoke の各所で同じ式が繰り返されるもの)
// ---------------------------------------------------------------------------

/// `ctx.attacker.ability.name == "ちからずく" and ctx.move.has_flag("secondary_effect")`
/// (`handlers/move_attack.py:924` `_is_sheer_force_blocked`。item.py 等にも同じ判定がある)。
pub fn is_sheer_force_blocked(b: &Battle, c: &AttackCtx) -> bool {
    b.mon(c.attacker).ability.name() == Ability::SheerForce
        && c.mv.has_flag(MoveFlag::SecondaryEffect)
}

/// `_crossed_half_hp` (`handlers/ability.py:156`, item.py にも同等): HP が 50% 超 → 50% 以下になったか。
pub fn crossed_half_hp(hp_before: i32, hp_after: i32, max_hp: i32) -> bool {
    hp_before * 2 > max_hp && hp_after * 2 <= max_hp
}

/// 能力変化 dict リテラル `{"atk": -1, ...}` を書きやすくする (順序保持)。
#[inline]
pub fn stats(xs: &[(Stat, i8)]) -> StatDelta {
    xs.iter().copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;

    #[test]
    fn crossed_half_hp_boundaries() {
        assert!(crossed_half_hp(51, 50, 100));
        assert!(!crossed_half_hp(50, 40, 100));
        assert!(!crossed_half_hp(80, 51, 100));
        assert!(crossed_half_hp(51, 50, 101) == (102 > 101 && 100 <= 101));
    }

    #[test]
    fn forced_switch_targets_skip_fainted_and_active() {
        let mut b = battle3(
            &[Species::Pikachu, Species::Magikarp, Species::Eevee],
            &[Species::Pikachu],
        );
        assert_eq!(get_forced_switch_commands_at(&b, 0).as_slice(), &[1, 2]);
        b.states[0].team[1].hp = 0;
        assert_eq!(get_forced_switch_commands_at(&b, 0).as_slice(), &[2]);
        assert!(get_forced_switch_commands_at(&b, 1).is_empty());
    }

    #[test]
    fn defender_stats_status_hit_returns_result_dict() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Growl);
        let r = modify_defender_stats(&mut b, &mut c, PyVal::Bool(true), &[(Stat::Atk, -1)], 1.0);
        assert_eq!(r.value, PyVal::Stats(stats(&[(Stat::Atk, -1)])));
        assert_eq!(b.mon(foe_of(&b, 0)).boosts[Stat::Atk as usize], -1);
        // ON_HIT (int) は値を素通し
        let r = modify_defender_stats(&mut b, &mut c, PyVal::Int(42), &[(Stat::Atk, -1)], 1.0);
        assert_eq!(r.value, PyVal::Int(42));
        assert_eq!(b.mon(foe_of(&b, 0)).boosts[Stat::Atk as usize], -2);
    }

    #[test]
    fn secondary_chance_zero_threshold_consumes_one_random() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Flamethrower);
        let mut ref_rng = b.clone();
        let expect_r = ref_rng.rng().random();
        let r = apply_ailment_to_defender(&mut b, &mut c, PyVal::Int(10), Ailment::Burn, None, 0.1);
        let burned = b.mon(foe_of(&b, 0)).ailment.id == Ailment::Burn;
        assert_eq!(burned, expect_r < 0.1);
        assert_eq!(
            r.value,
            if burned {
                PyVal::Bool(true)
            } else {
                PyVal::Int(10)
            }
        );
        // 乱数はちょうど 1 回進んでいる
        assert_eq!(b.rng().random(), ref_rng.rng().random());
    }

    #[test]
    fn charge_then_continue() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Fly);
        let r = charge_into_volatile(&mut b, &mut c, true, Volatile::Fly);
        assert_eq!(r, HR::stop(false));
        assert!(b.mon(c.attacker).has_volatile(Volatile::Fly));
        assert_eq!(
            suppress_pp_on_charge_continuation(&mut b, &mut c, 1, Volatile::Fly),
            HR::stop(0)
        );
        assert_eq!(
            charge_into_volatile(&mut b, &mut c, true, Volatile::Fly),
            HR::cont(true)
        );
    }

    #[test]
    fn gravity_fail() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Fly);
        assert_eq!(
            gravity_restricted_fail(&mut b, &mut c, true),
            HR::cont(true)
        );
        b.global.slots[GlobalField::Gravity as usize].count = 5;
        assert_eq!(
            gravity_restricted_fail(&mut b, &mut c, true),
            HR::stop(false)
        );
    }
}

// ---------------------------------------------------------------------------
// Phase 3 統合: 各ストリームが private に重複実装していた小物 (挙動は元実装と同一)。
// `pub fn` はハンドラ判定 (gen_core) に使われるので `pub(crate)`。
// ---------------------------------------------------------------------------

/// `ctx.defender` (必須)。
#[inline]
pub(crate) fn def(c: &AttackCtx) -> MonRef {
    c.defender.expect("defender が無い")
}

/// `Field.rainy` (`model/field.py:63`)。
#[inline]
pub(crate) fn is_rainy(w: Weather) -> bool {
    matches!(w, Weather::Rain | Weather::PrimordialSea)
}

/// `Field.sunny` (`model/field.py:58`)。
#[inline]
pub(crate) fn is_sunny(w: Weather) -> bool {
    matches!(w, Weather::Sun | Weather::DesolateLand)
}

/// attacker に `code` (MOVE_FAILED / MOVE_IMMUNED 等) を `FailureLogPayload(move, reason)` で出す。
pub(crate) fn log_move_failure(b: &mut Battle, c: &AttackCtx, code: LogCode, reason: ReasonStr) {
    let payload = Payload::Failure {
        mv: Some(c.mv.id),
        reason,
    };
    b.log(LogSrc::Mon(c.attacker), code, payload);
}

/// `add_event_log(attacker, <code>, FailureLogPayload(move, reason))` → `HandlerReturn(False, stop_event=True)`。
pub(crate) fn fail_move(
    b: &mut Battle,
    c: &AttackCtx,
    code: LogCode,
    reason: &'static str,
) -> HR<bool> {
    log_move_failure(b, c, code, ReasonStr::Static(reason));
    HR::stop(false)
}

/// MOVE_FAILED 版の [`fail_move`] (技ハンドラの失敗で最頻出)。
#[inline]
pub(crate) fn fail(b: &mut Battle, c: &AttackCtx, reason: &'static str) -> HR<bool> {
    fail_move(b, c, LogCode::MoveFailed, reason)
}

/// ON_HIT 等の値 (int / bool) を Python の int として読む (それ以外は 0)。
#[inline]
pub(crate) fn pyval_i32(v: &PyVal) -> i32 {
    v.as_int().unwrap_or(0) as i32
}

/// `mon.ranked_stats[s]` (`int(stats[s] * rank_modifier(s))`)。
#[inline]
pub(crate) fn ranked_stat(b: &Battle, mon: MonRef, s: Stat) -> i64 {
    let m = b.mon(mon);
    (m.stats[s.idx()] as f64 * m.rank_modifier(s)) as i64
}

/// `last_physical_damage_received` / `last_special_damage_received` (`model/pokemon.py:284`)。
pub(crate) fn last_damage_received(b: &Battle, mon: MonRef, cat: MoveCategory) -> i32 {
    let (d, c) = b.mon(mon).mem_turn.last_damage_taken;
    if c == Some(cat) {
        d as i32
    } else {
        0
    }
}

/// 技 `mv` 自身の `events` のハンドラを attacker から一時的に off/on する
/// (ねごと/まねっこ/ゆびをふる/さいはい の `battle.events.off/on(event, h, ctx.attacker)`)。
pub(crate) fn toggle_move_handlers(
    b: &mut Battle,
    mv: Move,
    att: MonRef,
    events: &[crate::event::EventId],
    on: bool,
) {
    use crate::event::{effect_handlers, EffectRef};
    use crate::state::Subject;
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

/// 最後に PP を消費した技 (`pp_consumed_move`) のスロット添字。
/// jpoke `mon.find_move(mon.pp_consumed_move_name)`: へんしん前の技リストも探す (`Pokemon::find_move_slot`)。
/// `ActiveMove::from_slot(mon, i, slot)` はへんしん前の技でも `active_slot` が元のスロットへ解決する。
pub(crate) fn pp_consumed_slot(b: &Battle, mon: MonRef) -> Option<(u8, bool)> {
    let m = b.mon(mon);
    m.pp_consumed_move.and_then(|mv| m.find_move_slot(mv))
}

/// `_ability_name_to_copy` (`handlers/move_status.py`): かがくへんかガス無効中は name、それ以外は base。
pub(crate) fn ability_name_to_copy(b: &Battle, mon: MonRef) -> Ability {
    let m = b.mon(mon);
    if m.has_volatile(Volatile::NoAbility) {
        m.ability.name()
    } else {
        m.ability.id
    }
}

/// HP 満タンなら `HR(False, stop)`、それ以外は最大 HP の `r` 回復 (じこさいせい・なまける 等)。
pub(crate) fn heal_ratio(b: &mut Battle, mon: MonRef, r: f64, v: PyVal) -> HR<PyVal> {
    if b.mon(mon).hp == b.mon(mon).max_hp() {
        return HR::stop(PyVal::Bool(false));
    }
    b.modify_hp(mon, HpDelta::Ratio(r), None, HpReason::None);
    HR::cont(v)
}

/// self_thaw 技 (`*_thaw_attacker`, ON_TRY_ACTION): こおりなら治す。
pub(crate) fn thaw_attacker(b: &mut Battle, c: &AttackCtx, v: bool) -> HR<bool> {
    let mon = c.attacker;
    if b.mon(mon).ailment.name() == Ailment::Freeze {
        b.remove_ailment(mon);
    }
    HR::cont(v)
}

// ---- きのみ (jpoke `handlers/item.py`。なげつける・ついばむ 等の技側からも使う) ----

/// `is_ripen` (`handlers/item.py:201`): じゅくせい。
pub(crate) fn is_ripen(b: &Battle, mon: MonRef) -> bool {
    b.mon(mon).ability.name() == Ability::Ripen
}

/// きのみの回復量指定 (`berry_heal_amount` の r / v)。
#[derive(Clone, Copy)]
pub(crate) enum BerryHeal {
    Ratio(f64),
    Value(i32),
}

/// `berry_heal_amount` (`handlers/item.py:213`)。
pub(crate) fn berry_heal_amount(b: &Battle, mon: MonRef, h: BerryHeal) -> i32 {
    let mut amount = match h {
        BerryHeal::Ratio(r) => ((b.mon(mon).max_hp() as f64 * r) as i32).max(1),
        BerryHeal::Value(v) => v,
    };
    if is_ripen(b, mon) {
        amount *= 2;
    }
    amount
}

/// `himeri_pp_restore_cap` (`handlers/item.py:1650`)。
pub(crate) fn himeri_pp_restore_cap(b: &Battle, mon: MonRef) -> u32 {
    if is_ripen(b, mon) {
        20
    } else {
        10
    }
}

/// `himeri_select_move_to_restore` (`handlers/item.py:1659`): (スロット添字, へんしん前か)。
pub(crate) fn himeri_select_move_to_restore(b: &Battle, mon: MonRef) -> Option<(u8, bool)> {
    let m = b.mon(mon);
    if let Some(r) = pp_consumed_slot(b, mon) {
        if m.move_slot(r).pp == 0 {
            return Some(r);
        }
    }
    m.moves
        .iter()
        .position(|s| s.pp == 0)
        .map(|i| (i as u8, false))
}
