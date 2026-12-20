//! 状態異常 (DESIGN §3.6, `core/ailment_manager.py`, `core/battle.py:1519-1551`)。所有: P2-E。

use fj_data::Ailment;

use super::AilmentOpts;
use crate::state::{Battle, MonRef};

impl Battle {
    /// `AilmentManager.apply` (`core/ailment_manager.py:51-144`)。
    /// [R] ねむり (count=None) は**付与可否判定より前に** `random()<1/3 ? 2 : 3`。
    pub fn apply_ailment(&mut self, target: MonRef, a: Ailment, opts: AilmentOpts) -> bool {
        todo!("P2-E: core/ailment_manager.py:51 ({target:?} {a:?} {opts:?})")
    }
    /// `_can_apply_by_type` (`:146-165`)。ふしょく例外。
    pub fn can_apply_ailment_by_type(
        &mut self,
        target: MonRef,
        a: Ailment,
        opts: &AilmentOpts,
    ) -> bool {
        todo!("P2-E: core/ailment_manager.py:146 ({target:?} {a:?} {opts:?})")
    }
    /// `remove` (`:167-190`)。
    pub fn remove_ailment(&mut self, target: MonRef) -> bool {
        todo!("P2-E: core/ailment_manager.py:167 ({target:?})")
    }
    /// `tick` (`:192-`)。
    pub fn tick_ailment(&mut self, target: MonRef) {
        todo!("P2-E: core/ailment_manager.py:192 ({target:?})")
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
        todo!("P2-E: core/battle.py:1519 ({target:?} {a:?} {count:?} {source:?} {overwrite})")
    }
}
