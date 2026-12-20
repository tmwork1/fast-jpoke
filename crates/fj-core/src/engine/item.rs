//! 道具管理 (DESIGN §3.6, `core/item_manager.py`, `core/battle.py:1663, 1912-2001`)。所有: P2-E。
//! disabled 理由の追加は登録を外さない (有効性判定で弾かれる)。

use fj_data::{DisableReason, Item};

use crate::state::{Battle, MonRef};

impl Battle {
    /// `add_disabled_reason` (`core/item_manager.py:50-68`)。
    pub fn add_item_disabled_reason(&mut self, mon: MonRef, r: DisableReason) -> bool {
        todo!("P2-E: core/item_manager.py:50 ({mon:?} {r:?})")
    }
    /// `remove_disabled_reason` (`:70-88`)。
    pub fn remove_item_disabled_reason(&mut self, mon: MonRef, r: DisableReason) -> bool {
        todo!("P2-E: core/item_manager.py:70 ({mon:?} {r:?})")
    }
    /// `can_change_item(target, source, *, dry_run, ignore_sticky_hold, is_exchange)` (`:90-122`)。
    pub fn can_change_item(
        &mut self,
        target: MonRef,
        source: Option<MonRef>,
        dry_run: bool,
        ignore_sticky_hold: bool,
        is_exchange: bool,
    ) -> bool {
        todo!("P2-E: core/item_manager.py:90 ({target:?} {source:?} {dry_run} {ignore_sticky_hold} {is_exchange})")
    }
    /// `_change_item(mon, name, *, track_loss)` (`:124-170`)。
    pub fn change_item(&mut self, mon: MonRef, item: Item, track_loss: bool) {
        todo!("P2-E: core/item_manager.py:124 ({mon:?} {item:?} {track_loss})")
    }
    /// `gain_item` (`:172-186`)。
    pub fn gain_item(&mut self, target: MonRef, item: Item) -> bool {
        todo!("P2-E: core/item_manager.py:172 ({target:?} {item:?})")
    }
    /// `remove_item(target, source, *, track_loss)` (`:188-215`)。
    pub fn remove_item(
        &mut self,
        target: MonRef,
        source: Option<MonRef>,
        track_loss: bool,
    ) -> bool {
        todo!("P2-E: core/item_manager.py:188 ({target:?} {source:?} {track_loss})")
    }
    /// `set_item(target, name, source)` (`:217-246`, `core/battle.py:1663`)。
    pub fn set_item(&mut self, target: MonRef, item: Item, source: Option<MonRef>) -> bool {
        todo!("P2-E: core/item_manager.py:217 ({target:?} {item:?} {source:?})")
    }
    /// `swap_items(*, source, ignore_sticky_hold)` (`:248-287`)。
    pub fn swap_items(&mut self, source: Option<MonRef>, ignore_sticky_hold: bool) -> bool {
        todo!("P2-E: core/item_manager.py:248 ({source:?} {ignore_sticky_hold})")
    }
    /// `take_item(target, *, ignore_sticky_hold)` (`:289-311`)。
    pub fn take_item(&mut self, target: MonRef, ignore_sticky_hold: bool) -> bool {
        todo!("P2-E: core/item_manager.py:289 ({target:?} {ignore_sticky_hold})")
    }
    /// `consume_item(target, *, track_loss)` (`:313-334`)。
    pub fn consume_item(&mut self, target: MonRef, track_loss: bool) -> bool {
        todo!("P2-E: core/item_manager.py:313 ({target:?} {track_loss})")
    }
    /// `force_trigger_berry(mon, *, track_loss)` (`:336-`)。
    pub fn force_trigger_berry(&mut self, mon: MonRef, track_loss: bool) -> bool {
        todo!("P2-E: core/item_manager.py:336 ({mon:?} {track_loss})")
    }
}
