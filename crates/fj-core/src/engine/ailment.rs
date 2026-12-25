//! 状態異常 (DESIGN §3.6, `core/ailment_manager.py`, `core/battle.py:1519-1551`)。所有: P2-E。
//!
//! jpoke の `Ailment.is_active` は `name != ""` (無効化中は偽) なので `AilmentState::name()` で判定する。

use fj_data::{Ability, Ailment, Type};

use super::AilmentOpts;
use crate::event::{ev, EffectRef, EventCtx};
use crate::log::{LogCode, LogSrc, Payload, ReasonStr};
use crate::state::{AilmentState, Battle, MonRef, Subject};

impl Battle {
    /// `AilmentManager.apply` (`core/ailment_manager.py:51-144`)。
    /// [R] ねむり (count=None) は**付与可否判定より前に** `random()<1/3 ? 2 : 3`。
    pub fn apply_ailment(&mut self, target: MonRef, a: Ailment, opts: AilmentOpts) -> bool {
        if self.mon(target).fainted() {
            return false;
        }
        let mut count = opts.count;
        if a == Ailment::Sleep && count.is_none() {
            count = Some(self.sleep_count(target, opts.elapsed_turns));
        }
        let cur = &self.mon(target).ailment;
        let cur_active = cur.name() != Ailment::None;
        if cur_active && !opts.overwrite {
            return false;
        }
        if cur_active && cur.id.data().uncurable {
            return false;
        }
        if a == cur.name() {
            return false;
        }
        let source = opts.source;
        let source_name = source.map(|s| self.mon(s).name());
        if !self.can_apply_ailment_by_type(target, a, &opts) {
            self.log(
                LogSrc::Mon(target),
                LogCode::AilmentPrevented,
                Payload::Ailment {
                    ailment: a,
                    source: source_name,
                    reason: ReasonStr::Static("タイプ無効"),
                },
            );
            return false;
        }

        let mut ctx = EventCtx {
            source,
            target: Some(target),
            ..Default::default()
        };
        let resolved = self.emit::<ev::OnBeforeApplyAilment>(&mut ctx, a);
        if resolved == Ailment::None {
            return false;
        }

        let cur = &self.mon(target).ailment;
        let (cur_name, cur_id) = (cur.name(), cur.id);
        if cur_name != Ailment::None {
            self.log(
                LogSrc::Mon(target),
                LogCode::AilmentRemoved,
                Payload::Ailment {
                    ailment: cur_name,
                    source: None,
                    reason: ReasonStr::Empty,
                },
            );
        }
        self.unregister_effect(EffectRef::Ailment(cur_id), Subject::Mon(target));

        self.log(
            LogSrc::Mon(target),
            LogCode::AilmentApplied,
            Payload::Ailment {
                ailment: resolved,
                source: source_name,
                reason: ReasonStr::Empty,
            },
        );
        let mut st = AilmentState::new(resolved, count);
        st.elapsed_turns = opts.elapsed_turns;
        let enabled = st.disabled.is_empty();
        self.mon_mut(target).ailment = st;
        self.register_effect(EffectRef::Ailment(resolved), enabled, Subject::Mon(target));

        self.emit::<ev::OnApplyAilment>(&mut ctx, resolved);
        true
    }

    /// jpoke `AilmentManager._sleep_count`: 付与時のカウント 2 (1/3) か 3 (2/3) から `elapsed` だけ減ってまだ眠っている
    /// ときの残り。[R] `elapsed` < 2 なら 1 回抽選する (呼び出し側が `elapsed` < 3 を保証する)。
    fn sleep_count(&mut self, target: MonRef, elapsed: u8) -> i8 {
        let elapsed = elapsed as i8;
        if elapsed >= 2 {
            return 3 - elapsed;
        }
        let total = if self.event_chance(crate::state::Event::SleepTurns, target, 1.0 / 3.0) {
            2
        } else {
            3
        };
        total - elapsed
    }

    /// jpoke `AilmentManager.force` (= `Battle.set_ailment(force=True)`): 無効化の判定・イベント・ログなしで差し替える
    /// (盤面の再現用)。`Ailment::None` で解除。
    /// [R] ねむり (count=None) は `apply_ailment` と同じ抽選。
    /// 同じ状態異常の指定は、`count` か `elapsed` (経過ターン) を渡したときだけ値を入れ直す。
    pub fn force_ailment(
        &mut self,
        target: MonRef,
        a: Ailment,
        count: Option<i8>,
        elapsed: Option<u8>,
    ) -> bool {
        let m = self.mon(target);
        if m.fainted() || (a == m.ailment.name() && count.is_none() && elapsed.is_none()) {
            return false;
        }
        let old = m.ailment.id;
        let elapsed = elapsed.unwrap_or(0);
        let mut count = count;
        if a == Ailment::Sleep && count.is_none() {
            count = Some(self.sleep_count(target, elapsed));
        }
        self.unregister_effect(EffectRef::Ailment(old), Subject::Mon(target));
        let mut st = AilmentState::new(a, count);
        st.elapsed_turns = elapsed;
        let enabled = st.disabled.is_empty();
        self.mon_mut(target).ailment = st;
        if a != Ailment::None {
            self.register_effect(EffectRef::Ailment(a), enabled, Subject::Mon(target));
        }
        true
    }

    /// `_can_apply_by_type` (`:146-165`)。ふしょく例外。
    /// 付与元は `opts.allow_type_immunity_bypass` が偽なら無視する (`apply` の `type_immunity_source`)。
    pub fn can_apply_ailment_by_type(
        &mut self,
        target: MonRef,
        a: Ailment,
        opts: &AilmentOpts,
    ) -> bool {
        let source = opts.source.filter(|_| opts.allow_type_immunity_bypass);
        let t = self.mon(target);
        match a {
            Ailment::Poison | Ailment::Toxic => {
                if let Some(s) = source {
                    if self.mon(s).ability.name() == Ability::Corrosion {
                        return true;
                    }
                }
                !(t.has_type(Type::Poison) || t.has_type(Type::Steel))
            }
            Ailment::Burn => !t.has_type(Type::Fire),
            Ailment::Paralysis => !t.has_type(Type::Electric),
            Ailment::Freeze => !t.has_type(Type::Ice),
            _ => true,
        }
    }

    /// `remove` (`:167-190`)。
    pub fn remove_ailment(&mut self, target: MonRef) -> bool {
        let cur = &self.mon(target).ailment;
        let (name, id) = (cur.name(), cur.id);
        if name == Ailment::None {
            return false;
        }
        if id.data().uncurable {
            return false;
        }
        self.log(
            LogSrc::Mon(target),
            LogCode::AilmentRemoved,
            Payload::Ailment {
                ailment: name,
                source: None,
                reason: ReasonStr::Empty,
            },
        );
        self.unregister_effect(EffectRef::Ailment(id), Subject::Mon(target));
        self.mon_mut(target).ailment = AilmentState::new(Ailment::None, None);
        true
    }

    /// `tick` (`:192-`)。
    pub fn tick_ailment(&mut self, target: MonRef) {
        if self.mon(target).ailment.name() == Ailment::None {
            return;
        }
        self.mon_mut(target).ailment.tick();
        if self.mon(target).ailment.count == Some(0) {
            self.remove_ailment(target);
        }
    }

    /// `Battle.set_ailment(target, name, count, source, overwrite=True)` (`core/battle.py:1519`)。
    pub fn set_ailment(
        &mut self,
        target: MonRef,
        a: Ailment,
        count: Option<i8>,
        source: Option<MonRef>,
        overwrite: bool,
    ) -> bool {
        self.apply_ailment(
            target,
            a,
            AilmentOpts {
                count,
                source,
                overwrite,
                ..Default::default()
            },
        )
    }
}
