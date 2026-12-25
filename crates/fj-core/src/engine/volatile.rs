//! 揮発状態 (DESIGN §3.6, `core/volatile_manager.py`, `core/battle.py:1553-1571, 2077`)。所有: P2-E。

use arrayvec::ArrayVec;
use fj_data::Volatile;

use crate::event::{ev, EffectRef, EventCtx};
use crate::log::{LogCode, LogSrc, Payload, ReasonStr};
use crate::state::{Battle, MonRef, Subject, VolatileInit, VolatileState};

impl Battle {
    /// `VolatileManager.apply(target, name, count, source, **kwargs)` (`core/volatile_manager.py:51-119`)。
    /// 偽のとき直前ログが VOLATILE_PREVENTED でなければ VOLATILE_IMMUNE (`self.log.last_code`)。
    pub fn apply_volatile(&mut self, target: MonRef, v: Volatile, init: VolatileInit) -> bool {
        let m = self.mon(target);
        if m.fainted() || m.has_volatile(v) {
            return false;
        }
        let source = init.source;
        let mut ctx = EventCtx {
            source,
            target: Some(target),
            ..Default::default()
        };
        let seq_before = self.log.seq;
        let resolved = self.emit::<ev::OnBeforeApplyVolatile>(&mut ctx, v);
        if resolved == Volatile::None {
            let already_logged =
                self.log.seq > seq_before && self.log.last_code == Some(LogCode::VolatilePrevented);
            if !already_logged {
                self.log(
                    LogSrc::Mon(target),
                    LogCode::VolatileImmune,
                    Payload::Volatile {
                        volatile: v,
                        source: None,
                        reason: ReasonStr::Empty,
                    },
                );
            }
            return false;
        }

        self.log(
            LogSrc::Mon(target),
            LogCode::VolatileApplied,
            Payload::Volatile {
                volatile: resolved,
                source: source.map(|s| self.mon(s).name()),
                reason: ReasonStr::Empty,
            },
        );
        let st = VolatileState::new(resolved, &init);
        let enabled = st.disabled.is_empty();
        // dict 代入: 既存キーなら位置を保って上書き。
        let vs = &mut self.mon_mut(target).volatiles;
        if let Some(e) = vs.iter_mut().find(|x| x.id == resolved) {
            *e = st;
        } else {
            vs.push(st);
        }
        self.register_effect(EffectRef::Volatile(resolved), enabled, Subject::Mon(target));

        self.emit::<ev::OnVolatileStart>(&mut EventCtx::source(target), resolved);
        true
    }

    /// `remove(target, name, reason)` (`:121-162`)。
    pub fn remove_volatile(&mut self, target: MonRef, v: Volatile, reason: ReasonStr) -> bool {
        let vs = &mut self.mon_mut(target).volatiles;
        let Some(pos) = vs.iter().position(|x| x.id == v) else {
            return false;
        };
        vs.remove(pos);

        self.begin_deferred_winner_log();
        self.emit::<ev::OnVolatileEnd>(&mut EventCtx::source(target), v);
        self.unregister_effect(EffectRef::Volatile(v), Subject::Mon(target));
        self.log(
            LogSrc::Mon(target),
            LogCode::VolatileRemoved,
            Payload::Volatile {
                volatile: v,
                source: None,
                reason,
            },
        );
        self.end_deferred_winner_log();
        true
    }

    /// `remove_all` (`:164-171`, `Battle.remove_all_volatiles` `core/battle.py:2077`): 挿入順に remove。
    pub fn remove_all_volatiles(&mut self, target: MonRef) {
        let names: ArrayVec<Volatile, 12> =
            self.mon(target).volatiles.iter().map(|x| x.id).collect();
        for n in names {
            self.remove_volatile(target, n, ReasonStr::Empty);
        }
    }

    /// `apply_confusion` (`:173-180`): [R] `randint(2,5)`。
    pub fn apply_confusion(&mut self, target: Option<MonRef>, source: Option<MonRef>) -> bool {
        let Some(target) = target else {
            return false;
        };
        let count = self.event_int(crate::state::Event::ConfusionTurns, target, 2, 5) as i16;
        self.apply_volatile(
            target,
            Volatile::Confusion,
            VolatileInit {
                count: Some(count),
                source,
                ..Default::default()
            },
        )
    }

    /// `tick(target, name)` (`:182-`): count-1、0 で remove。
    pub fn tick_volatile(&mut self, target: MonRef, v: Volatile) -> bool {
        let Some(st) = self.mon_mut(target).get_volatile_mut(v) else {
            return false;
        };
        st.tick();
        if st.count == Some(0) {
            self.remove_volatile(target, v, ReasonStr::Empty);
        }
        true
    }

    /// `Battle.set_volatile(target, name, count, source)` (`core/battle.py:1553`)。
    pub fn set_volatile(
        &mut self,
        target: MonRef,
        v: Volatile,
        count: Option<i16>,
        source: Option<MonRef>,
    ) -> bool {
        self.apply_volatile(
            target,
            v,
            VolatileInit {
                count,
                source,
                ..Default::default()
            },
        )
    }
}
