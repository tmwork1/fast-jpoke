//! emit の意味論 (DESIGN §2.4, `core/event_manager.py:131-258`)。所有: P2-B。

use super::ctx::EventCtx;
use super::registry::Entry;
use super::EventSig;
use crate::state::{Battle, MonRef, Subject};

impl Battle {
    /// `EventManager.emit(event, ctx, value)` (`core/event_manager.py:131-192`)。
    /// 0. `reg.ev_count[ev]==0` なら即 return (高速路)。
    /// 1. 該当エントリをスナップショット。Domain 以外で 2 件以上なら
    ///    安定ソート key=(priority, -calc_effective_speed(subject)) (`:205-223`)。RNG は使わない。
    /// 2. 各エントリ: valid → dispatch → once なら off → stop なら return。
    pub fn emit<E: EventSig>(&mut self, ctx: &mut E::Ctx, v: E::Val) -> E::Val {
        todo!("P2-B: core/event_manager.py:131 ({:?})", E::ID)
    }

    /// ctx なし emit: ハンドラごとに `build_ctx` (`:194-203`) で EventCtx を生成。
    /// `stop_if_winner`: ハンドラ実行後に winner 確定なら打ち切り (ON_TURN_END 用, `:185-189`)。
    pub fn emit_noctx<E: EventSig<Ctx = EventCtx>>(
        &mut self,
        v: E::Val,
        stop_if_winner: bool,
    ) -> E::Val {
        todo!(
            "P2-B: core/event_manager.py:131 ({:?} {stop_if_winner})",
            E::ID
        )
    }

    /// `_resolve_subject` / `RegisteredHandler.get_subject` (`core/handler.py:114-126`):
    /// Mon ならそれ、Seat(i) なら `states[i].active` (None なら jpoke は assert 失敗 = panic)。
    pub fn subject_mon(&self, s: Subject) -> MonRef {
        match s {
            Subject::Mon(m) => m,
            Subject::Seat(i) => self.active(i).expect("subject_mon: 席に active が無い"),
        }
    }

    /// `_build_context` (`core/event_manager.py:194-203`)。
    pub fn build_ctx(&self, e: &Entry) -> EventCtx {
        todo!("P2-B: core/event_manager.py:194 ({e:?})")
    }
}
