//! HP・ランク等の基本操作 (DESIGN §3.6, `core/status_manager.py`, `core/battle.py:1400-1520, 2003-2040`)。所有: P2-E。

use super::HpDelta;
use crate::event::{AttackCtx, StatDelta};
use crate::state::{AtkRole, Battle, HpReason, MonRef, Stat, StatReason};

impl Battle {
    /// `Battle.modify_hp(target, v|r, source, reason)` (`core/battle.py:1400-1438`) →
    /// `StatusManager.modify_hp` (`core/status_manager.py:49-134`)。実変化量 (回復正) を返す。
    pub fn modify_hp(
        &mut self,
        target: MonRef,
        d: HpDelta,
        source: Option<MonRef>,
        reason: HpReason,
    ) -> i32 {
        todo!("P2-E: core/status_manager.py:49 ({target:?} {d:?} {source:?} {reason:?})")
    }
    /// `faint` (`core/battle.py:1440`) = `modify_hp(v=-max_hp)`。
    pub fn faint(&mut self, target: MonRef, source: Option<MonRef>, reason: HpReason) {
        todo!("P2-E: core/battle.py:1440 ({target:?} {source:?} {reason:?})")
    }
    /// `modify_stats(target, stats, source, reason)` (`core/status_manager.py:136-192`)。
    /// stats は dict の順を保つ。戻り値は実変化のみ (空 = 偽)。
    pub fn modify_stats(
        &mut self,
        target: MonRef,
        stats: &[(Stat, i8)],
        source: Option<MonRef>,
        reason: StatReason,
    ) -> StatDelta {
        todo!("P2-E: core/status_manager.py:136 ({target:?} {stats:?} {source:?} {reason:?})")
    }
    /// `transform(source, target)` (`core/battle.py:1468-1517`, へんしん・かわりもの)。
    pub fn transform(&mut self, source: MonRef, target: MonRef) {
        todo!("P2-E: core/battle.py:1468 ({source:?} {target:?})")
    }
    /// `resolve_secondary_chance(ctx, chance, target)` (`core/battle.py:2003-2040`):
    /// `test.secondary_chance` 優先、`ctx.derive(secondary_effect_target=target)` で
    /// ON_MODIFY_SECONDARY_CHANCE、`effect_chance_threshold` 未満は 0.0。
    /// (jpoke は EventContext も受けるが ON_MODIFY_SECONDARY_CHANCE のハンドラは attacker/defender role のみ。
    /// EventContext 経路が必要になったら P2-E が別関数を追加する。)
    pub fn resolve_secondary_chance(
        &mut self,
        ctx: &AttackCtx,
        chance: f64,
        target: AtkRole,
    ) -> f64 {
        todo!(
            "P2-E: core/battle.py:2003 ({:?} {chance} {target:?})",
            ctx.attacker
        )
    }
}
