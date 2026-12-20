//! 特性管理 (DESIGN §3.6, `core/ability_manager.py`, `core/battle.py:1348, 1904-1911`)。所有: P2-E。

use fj_data::{Ability, DisableReason};

use crate::state::{Battle, MonRef};

impl Battle {
    /// `_register_ability_handlers` (`core/ability_manager.py:44-50`)。
    pub fn register_ability_handlers(&mut self, mon: MonRef) {
        todo!("P2-E: core/ability_manager.py:44 ({mon:?})")
    }
    /// `_unregister_ability_handlers` (`:52-58`)。
    pub fn unregister_ability_handlers(&mut self, mon: MonRef) {
        todo!("P2-E: core/ability_manager.py:52 ({mon:?})")
    }
    /// `is_change_blocked` (`:60-70`)。
    pub fn is_ability_change_blocked(&mut self, mon: MonRef) -> bool {
        todo!("P2-E: core/ability_manager.py:60 ({mon:?})")
    }
    /// `change_ability` (`:72-101`, `core/battle.py:1348`): DISABLED→unregister→差替→register→ENABLED。
    pub fn change_ability(&mut self, mon: MonRef, a: Ability) {
        todo!("P2-E: core/ability_manager.py:72 ({mon:?} {a:?})")
    }
    /// `swap_ability` (`:103-128`)。
    pub fn swap_ability(&mut self, m1: MonRef, m2: MonRef) {
        todo!("P2-E: core/ability_manager.py:103 ({m1:?} {m2:?})")
    }
    /// `add_disabled_reason` (`:130-149`)。
    pub fn add_ability_disabled_reason(&mut self, mon: MonRef, r: DisableReason) -> bool {
        todo!("P2-E: core/ability_manager.py:130 ({mon:?} {r:?})")
    }
    /// `remove_disabled_reason` (`:151-`)。
    pub fn remove_ability_disabled_reason(&mut self, mon: MonRef, r: DisableReason) -> bool {
        todo!("P2-E: core/ability_manager.py:151 ({mon:?} {r:?})")
    }
}
