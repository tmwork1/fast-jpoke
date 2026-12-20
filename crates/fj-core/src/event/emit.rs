//! emit の意味論 (DESIGN §2.4, `core/event_manager.py:131-258`)。所有: P2-B。
//!
//! 高速路: (1) そのイベントに登録可能なハンドラがデータ上 1 件も無い (`EventId::has_handlers`、
//! codegen の定数表なので monomorphize 後は分岐ごと消える)、(2) `reg.ev_count[ev] == 0`。
//! どちらも値をそのまま返す (jpoke と結果同値)。それ以外は `#[inline(never)]` の本体へ。

use arrayvec::ArrayVec;
use fj_data::{HandlerSource, Role, Side};

use super::ctx::{CtxRoles, EventCtx};
use super::gen_events::EventId;
use super::gen_handlers::HandlerKey;
use super::registry::Entry;
use super::value::HR;
use super::EventSig;
use crate::state::{Battle, MonRef, Subject};

/// emit 開始時点の該当エントリのコピー (Registry の容量と同じ上限)。
type Snapshot = ArrayVec<Entry, 128>;

impl Battle {
    /// `EventManager.emit(event, ctx, value)` (`core/event_manager.py:131-192`)。
    /// 0. `reg.ev_count[ev]==0` なら即 return (高速路)。
    /// 1. 該当エントリをスナップショット。Domain 以外で 2 件以上なら
    ///    安定ソート key=(priority, -calc_effective_speed(subject)) (`:205-223`)。RNG は使わない。
    /// 2. 各エントリ: valid → dispatch → once なら off → stop なら return。
    #[inline]
    pub fn emit<E: EventSig>(&mut self, ctx: &mut E::Ctx, v: E::Val) -> E::Val {
        if !E::ID.has_handlers() || !self.reg.has_any(E::ID) {
            return v;
        }
        self.emit_slow::<E>(ctx, v)
    }

    #[inline(never)]
    fn emit_slow<E: EventSig>(&mut self, ctx: &mut E::Ctx, v: E::Val) -> E::Val {
        #[cfg(feature = "prof")]
        let _g = crate::prof::guard(E::ID.name());
        self.emit_core::<E>(
            Some(ctx),
            v,
            false,
            E::dispatch,
            |_, _| unreachable!("ctx あり emit は build_ctx しない"),
            Battle::calc_effective_speed,
        )
    }

    /// ctx なし emit: ハンドラごとに `build_ctx` (`:194-203`) で EventCtx を生成。
    /// `stop_if_winner`: ハンドラ実行後に winner 確定なら打ち切り (ON_TURN_END 用, `:185-189`)。
    #[inline]
    pub fn emit_noctx<E: EventSig<Ctx = EventCtx>>(
        &mut self,
        v: E::Val,
        stop_if_winner: bool,
    ) -> E::Val {
        if !E::ID.has_handlers() || !self.reg.has_any(E::ID) {
            return v;
        }
        self.emit_noctx_slow::<E>(v, stop_if_winner)
    }

    #[inline(never)]
    fn emit_noctx_slow<E: EventSig<Ctx = EventCtx>>(
        &mut self,
        v: E::Val,
        stop_if_winner: bool,
    ) -> E::Val {
        #[cfg(feature = "prof")]
        let _g = crate::prof::guard(E::ID.name());
        self.emit_core::<E>(
            None,
            v,
            stop_if_winner,
            E::dispatch,
            Battle::build_ctx,
            Battle::calc_effective_speed,
        )
    }

    /// emit 本体。`dispatch` / `mk_ctx` / `speed` を引数に取るのは単体テストで合成ハンドラ・素の素早さを
    /// 差し込むため (本番は `E::dispatch` / `build_ctx` / `calc_effective_speed`、monomorphize で静的呼び出し)。
    pub(crate) fn emit_core<E: EventSig>(
        &mut self,
        mut ctx: Option<&mut E::Ctx>,
        mut v: E::Val,
        stop_if_winner: bool,
        mut dispatch: impl FnMut(HandlerKey, &mut Battle, &mut E::Ctx, E::Val) -> HR<E::Val>,
        mk_ctx: impl Fn(&Battle, &Entry) -> E::Ctx,
        speed: impl FnMut(&mut Battle, MonRef) -> i32,
    ) -> E::Val {
        let list = crate::prof!(
            "emit.snapshot_sorted",
            self.snapshot_sorted(E::ID, E::DOMAIN, speed)
        );
        for e in &list {
            let mut built;
            let c: &mut E::Ctx = match ctx.as_deref_mut() {
                Some(c) => c,
                None => {
                    built = mk_ctx(self, e);
                    &mut built
                }
            };
            if !self.handler_valid(e, &*c) {
                continue;
            }
            let r = dispatch(e.key, self, c, v);
            if e.key.meta().once {
                self.reg.off(E::ID, e.key, e.subject);
            }
            v = r.value;
            if r.stop {
                return v;
            }
            if stop_if_winner && self.winner.is_some() {
                break;
            }
        }
        v
    }

    /// 該当エントリのスナップショット (`list(self.handlers.get(event, []))`) と
    /// `_sort_handlers` (`:205-223`)。Domain は登録順のまま。2 件以上なら安定ソート。
    /// key は先頭から順に各要素 1 回ずつ計算 (Python `sorted` の仕様)。同一 subject の素早さは
    /// 1 回の emit 内でキャッシュする (DESIGN §2.4 の許可: ON_CALC_SPEED 系ハンドラは純粋)。
    fn snapshot_sorted(
        &mut self,
        ev: EventId,
        domain: bool,
        mut speed: impl FnMut(&mut Battle, MonRef) -> i32,
    ) -> Snapshot {
        let mut list: Snapshot = self
            .reg
            .entries
            .iter()
            .filter(|e| e.ev == ev)
            .copied()
            .collect();
        if domain || list.len() <= 1 {
            return list;
        }
        let mut keys: ArrayVec<(i16, i32), 128> = ArrayVec::new();
        let mut cache: ArrayVec<(MonRef, i32), 12> = ArrayVec::new();
        for e in &list {
            let m = self.subject_mon(e.subject);
            let s = match cache.iter().find(|(c, _)| *c == m) {
                Some(&(_, s)) => s,
                None => {
                    let s = speed(self, m);
                    cache.push((m, s));
                    s
                }
            };
            keys.push((e.key.meta().priority, -s));
        }
        // 安定挿入ソート (件数は小さい。ヒープ確保なし)。
        for i in 1..list.len() {
            let (k, x) = (keys[i], list[i]);
            let mut j = i;
            while j > 0 && keys[j - 1] > k {
                keys[j] = keys[j - 1];
                list[j] = list[j - 1];
                j -= 1;
            }
            keys[j] = k;
            list[j] = x;
        }
        list
    }

    /// `_check_handler_validity` (`:225-258`)。この順で判定する。
    fn handler_valid<C: CtxRoles>(&self, e: &Entry, c: &C) -> bool {
        let m = e.key.meta();
        let subject = self.subject_opt(e.subject);
        if !m.skip_subject_check || !m.allow_fainted_subject {
            let r = c.resolve_role(self, m.role, m.side);
            // 1. 主体照合
            if !m.skip_subject_check && subject != r {
                return false;
            }
            // 2. subject_spec の解決先が瀕死
            if !m.allow_fainted_subject {
                if let Some(rm) = r {
                    if self.mon(rm).fainted() {
                        return false;
                    }
                }
            }
        }
        // 3. 発生源の有効性 (jpoke は subject None で assert 失敗)
        match m.source {
            HandlerSource::Ability => self
                .mon(subject.expect("ability ハンドラの主体が無い"))
                .ability
                .disabled
                .empty_ignoring(m.ignored_reasons),
            HandlerSource::Item => self
                .mon(subject.expect("item ハンドラの主体が無い"))
                .item
                .disabled
                .empty_ignoring(m.ignored_reasons),
            HandlerSource::Ailment => self
                .mon(subject.expect("ailment ハンドラの主体が無い"))
                .ailment
                .is_active(),
            HandlerSource::Move | HandlerSource::Volatile | HandlerSource::Field => true,
        }
    }

    /// `_resolve_subject` / `RegisteredHandler.get_subject` (`core/handler.py:114-126`):
    /// Mon ならそれ、Seat(i) なら `states[i].active` (None なら jpoke は assert 失敗 = panic)。
    pub fn subject_mon(&self, s: Subject) -> MonRef {
        match s {
            Subject::Mon(m) => m,
            Subject::Seat(i) => self.active(i).expect("subject_mon: 席に active が無い"),
        }
    }

    /// `get_subject` そのもの (席が空なら None)。assert の無い箇所 (validity の主体照合) 用。
    #[inline]
    fn subject_opt(&self, s: Subject) -> Option<MonRef> {
        match s {
            Subject::Mon(m) => Some(m),
            Subject::Seat(i) => self.active(i),
        }
    }

    /// `_build_context` (`core/event_manager.py:194-203`)。
    pub fn build_ctx(&self, e: &Entry) -> EventCtx {
        let m = e.key.meta();
        let mut mon = self.subject_opt(e.subject);
        if m.side == Side::Foe {
            mon = Some(self.foe(mon.expect("build_ctx: foe 側だが主体が無い")));
        }
        if m.role == Role::Target {
            EventCtx {
                target: mon,
                ..Default::default()
            }
        } else {
            EventCtx {
                source: mon,
                ..Default::default()
            }
        }
    }
}

#[cfg(test)]
#[path = "emit_tests.rs"]
mod tests;
