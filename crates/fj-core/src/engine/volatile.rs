//! 揮発状態 (DESIGN §3.6, `core/volatile_manager.py`, `core/battle.py:1553-1571, 2077`)。所有: P2-E。

use fj_data::Volatile;

use crate::log::ReasonStr;
use crate::state::{Battle, MonRef, VolatileInit};

impl Battle {
    /// `VolatileManager.apply(target, name, count, source, **kwargs)` (`core/volatile_manager.py:51-119`)。
    /// 偽のとき直前ログが VOLATILE_PREVENTED でなければ VOLATILE_IMMUNE (`self.log.last_code`)。
    pub fn apply_volatile(&mut self, target: MonRef, v: Volatile, init: VolatileInit) -> bool {
        todo!("P2-E: core/volatile_manager.py:51 ({target:?} {v:?} {init:?})")
    }
    /// `remove(target, name, reason)` (`:121-162`)。
    pub fn remove_volatile(&mut self, target: MonRef, v: Volatile, reason: ReasonStr) -> bool {
        todo!("P2-E: core/volatile_manager.py:121 ({target:?} {v:?} {reason:?})")
    }
    /// `remove_all` (`:164-171`, `Battle.remove_all_volatiles` `core/battle.py:2077`): 挿入順に remove。
    pub fn remove_all_volatiles(&mut self, target: MonRef) {
        todo!("P2-E: core/volatile_manager.py:164 ({target:?})")
    }
    /// `apply_confusion` (`:173-180`): [R] `randint(2,5)`。
    pub fn apply_confusion(&mut self, target: Option<MonRef>, source: Option<MonRef>) -> bool {
        todo!("P2-E: core/volatile_manager.py:173 ({target:?} {source:?})")
    }
    /// `tick(target, name)` (`:182-`): count-1、0 で remove。
    pub fn tick_volatile(&mut self, target: MonRef, v: Volatile) -> bool {
        todo!("P2-E: core/volatile_manager.py:182 ({target:?} {v:?})")
    }
    /// `Battle.set_volatile(target, name, count, source)` (`core/battle.py:1553`)。
    pub fn set_volatile(
        &mut self,
        target: MonRef,
        v: Volatile,
        count: Option<i16>,
        source: Option<MonRef>,
    ) -> bool {
        todo!("P2-E: core/battle.py:1553 ({target:?} {v:?} {count:?} {source:?})")
    }
}
