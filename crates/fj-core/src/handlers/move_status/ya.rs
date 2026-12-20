//! `handlers/move_status.py`: 先頭が「ya」行の関数。

use crate::event::{effect_handlers, EffectRef, EventId};
#[allow(unused_imports)]
use crate::handlers::prelude::*;
use crate::state::Subject;

/// attacker に MOVE_FAILED (`FailureLogPayload(move=ctx.move.name, display_reason=reason)`) を出して `HR(False, stop)`。
fn fail(b: &mut Battle, c: &AttackCtx, reason: &'static str) -> HR<bool> {
    let p = Payload::Failure {
        mv: Some(c.mv.id),
        reason: ReasonStr::Static(reason),
    };
    b.log(LogSrc::Mon(c.attacker), LogCode::MoveFailed, p);
    HR::stop(false)
}

fn def(c: &AttackCtx) -> MonRef {
    c.defender.expect("defender が無い")
}

/// 技 `mv` 自身の `events` のハンドラを attacker から一時的に off/on する (共通化候補, na.rs と同じ)。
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

/// `やどりぎのタネ_apply` (`handlers/move_status.py:3211`)。
pub fn やどりぎのタネ_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::LeechSeed, VolatileInit::default(), 1.0)
}

/// `やどりぎのタネ_can_apply` (`:3216`)。
pub fn やどりぎのタネ_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if b.has_type(def(c), Type::Grass) {
        return fail(b, c, "やどりぎのタネ");
    }
    HR::cont(v)
}

/// `ゆきげしき_activate_weather` (`:3227`)。
pub fn ゆきげしき_activate_weather(b: &mut Battle, c: &mut AttackCtx, _v: PyVal) -> HR<PyVal> {
    HR::cont(PyVal::Bool(b.apply_weather(
        Weather::Snow,
        5,
        Some(c.attacker),
    )))
}

/// `_METRONOME_EXCLUDED_MOVES` (`:3236`)。データに無い名前も jpoke どおり含める。
const _METRONOME_EXCLUDED_MOVES: [&str; 21] = [
    "ゆびをふる",
    "オウムがえし",
    "さきどり",
    "しぜんのちから",
    "ねごと",
    "ねこのて",
    "まねっこ",
    "へんしん",
    "ものまね",
    "スケッチ",
    "きあいパンチ",
    "カウンター",
    "ミラーコート",
    "みちづれ",
    "このゆびとまれ",
    "でんこうそうげき",
    "フェイント",
    "だいばくはつ",
    "じばく",
    "こらえる",
    "わるあがき",
];

/// `ゆびをふる_select_and_execute` (`:3250`): MOVES (定義順) から除外技・protect 技を除いて [R] choice → run_move。
/// 実行中はゆびをふる自身の ON_STATUS_HIT を off。
pub fn ゆびをふる_select_and_execute(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let att = c.attacker;
    let cands: Vec<Move> = Move::ALL
        .iter()
        .copied()
        .filter(|m| {
            !_METRONOME_EXCLUDED_MOVES.contains(&m.name()) && !m.data().has_flag(MoveFlag::Protect)
        })
        .collect();
    let chosen = cands[b.rng().choice_index(cands.len())];
    b.mon_mut(att).mem_turn.metronome_active = true;
    let evs = [EventId::OnStatusHit];
    toggle_move_handlers(b, c.mv.id, att, &evs, false);
    b.run_move(att, ActiveMove::temp(chosen, false));
    toggle_move_handlers(b, c.mv.id, att, &evs, true);
    b.mon_mut(att).mem_turn.metronome_active = false;
    HR::cont(v)
}

/// `ゆびをふる_suppress_pp` (`:3302`)。
pub fn ゆびをふる_suppress_pp(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if b.mon(c.attacker).mem_turn.metronome_active {
        return HR::stop(0);
    }
    HR::cont(v)
}

/// `ゆめくい_check_sleep` (`:3309`, ON_BEFORE_APPLY_MOVE): 相手がねむり扱いでなければ失敗。
pub fn ゆめくい_check_sleep(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if !b.mon(def(c)).ailment.id.data().is_sleep {
        return fail(b, c, "ゆめくい_ねむり状態でない");
    }
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;

    #[test]
    fn leech_seed_fails_on_grass() {
        let mut b = battle1(Species::Snorlax, Species::Bulbasaur);
        let mut c = attack_ctx(&b, 0, Move::LeechSeed);
        assert_eq!(
            やどりぎのタネ_can_apply(&mut b, &mut c, true),
            HR::stop(false)
        );
        let mut c = attack_ctx(&b, 1, Move::LeechSeed);
        assert_eq!(
            やどりぎのタネ_can_apply(&mut b, &mut c, true),
            HR::cont(true)
        );
    }

    #[test]
    fn dream_eater_needs_sleeping_target() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::DreamEater);
        assert_eq!(ゆめくい_check_sleep(&mut b, &mut c, true), HR::stop(false));
        b.apply_ailment(c.defender.unwrap(), Ailment::Sleep, AilmentOpts::default());
        assert_eq!(ゆめくい_check_sleep(&mut b, &mut c, true), HR::cont(true));
    }

    #[test]
    fn metronome_candidates_exclude_listed_and_protect() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Metronome);
        let n = Move::ALL
            .iter()
            .filter(|m| {
                !_METRONOME_EXCLUDED_MOVES.contains(&m.name())
                    && !m.data().has_flag(MoveFlag::Protect)
            })
            .count();
        assert!(n > 600 && n < Move::ALL.len());
        ゆびをふる_select_and_execute(&mut b, &mut c, PyVal::Bool(true));
        assert!(!b.mon(c.attacker).mem_turn.metronome_active);
    }
}
