//! 道具管理 (DESIGN §3.6, `core/item_manager.py`, `core/battle.py:1663, 1912-2001`)。所有: P2-E。
//! disabled 理由の追加は登録を外さない (有効性判定で弾かれる)。

use arrayvec::ArrayVec;
use fj_data::{DisableReason, Item, Volatile};

use crate::event::{ev, EffectRef, EventCtx};
use crate::log::{LogCode, LogSrc, Payload, ReasonStr};
use crate::state::{Battle, ItemState, MonRef, Subject};

impl Battle {
    /// `add_disabled_reason` (`core/item_manager.py:50-68`)。
    pub fn add_item_disabled_reason(&mut self, mon: MonRef, r: DisableReason) -> bool {
        let it = &mut self.mon_mut(mon).item;
        let was = it.enabled();
        it.disabled.insert(r);
        let is = it.enabled();
        if was && !is {
            self.emit::<ev::OnItemDisabled>(&mut EventCtx::source(mon), ());
            return true;
        }
        false
    }

    /// `remove_disabled_reason` (`:70-88`)。
    pub fn remove_item_disabled_reason(&mut self, mon: MonRef, r: DisableReason) -> bool {
        let it = &mut self.mon_mut(mon).item;
        let was = it.enabled();
        it.disabled.remove(r);
        let is = it.enabled();
        if !was && is {
            self.emit::<ev::OnItemEnabled>(&mut EventCtx::source(mon), ());
            return true;
        }
        false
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
        let mut ctx = EventCtx {
            target: Some(target),
            source,
            dry_run,
            ignore_sticky_hold,
            is_exchange,
            ..Default::default()
        };
        self.emit::<ev::OnCheckItemChange>(&mut ctx, true)
    }

    /// `_change_item(mon, name, *, track_loss)` (`:124-170`)。
    pub fn change_item(&mut self, mon: MonRef, item: Item, track_loss: bool) {
        let is_active = self.is_active(mon);
        let mut ctx = EventCtx::source(mon);
        let had = self.mon(mon).has_item(None, false);
        let old = self.mon(mon).item.id;
        let lost = if had { old } else { Item::None };

        if had {
            if item == Item::None && track_loss {
                let turn = self.turn;
                let m = self.mon_mut(mon);
                m.mem_battle.last_lost_item = lost;
                m.mem_battle.last_lost_item_turn = turn;
            }
            self.emit::<ev::OnItemLost>(&mut ctx, ());
            self.unregister_effect(EffectRef::Item(old), Subject::Mon(mon));
        }

        let mut st = ItemState::new(item);
        st.revealed = true;
        let (name, enabled) = (st.name(), st.enabled());
        self.mon_mut(mon).item = st;

        if name != Item::None {
            self.log(
                LogSrc::Mon(mon),
                LogCode::ItemGained,
                Payload::Item {
                    item: name,
                    reason: ReasonStr::Empty,
                },
            );
        } else {
            self.log(
                LogSrc::Mon(mon),
                LogCode::ItemLost,
                Payload::Item {
                    item: lost,
                    reason: ReasonStr::Empty,
                },
            );
        }

        // こだわりによる技の固定は、持ち物がこだわり系でなくなった時点で解ける
        if !self.mon(mon).item.is_choice() {
            self.remove_volatile(mon, Volatile::ChoiceLock, ReasonStr::Empty);
        }

        if is_active && item != Item::None {
            self.register_effect(EffectRef::Item(item), enabled, Subject::Mon(mon));
            self.emit::<ev::OnItemGained>(&mut ctx, ());
        }
    }

    /// `gain_item` (`:172-186`)。
    pub fn gain_item(&mut self, target: MonRef, item: Item) -> bool {
        if self.mon(target).has_item(None, false) {
            return false;
        }
        self.change_item(target, item, true);
        true
    }

    /// `remove_item(target, source, *, track_loss)` (`:188-215`)。
    pub fn remove_item(
        &mut self,
        target: MonRef,
        source: Option<MonRef>,
        track_loss: bool,
    ) -> bool {
        if !self.mon(target).has_item(None, false) {
            return false;
        }
        if !self.can_change_item(target, source, false, false, false) {
            return false;
        }
        self.change_item(target, Item::None, track_loss);
        true
    }

    /// `set_item(target, name, source)` (`:217-246`, `core/battle.py:1663`)。
    pub fn set_item(&mut self, target: MonRef, item: Item, source: Option<MonRef>) -> bool {
        if self.mon(target).has_item(Some(item), false) {
            return true;
        }
        if !self.mon(target).has_item(None, false) {
            return self.gain_item(target, item);
        }
        if item == Item::None {
            return self.remove_item(target, source, true);
        }
        if !self.can_change_item(target, source, false, false, false) {
            return false;
        }
        self.change_item(target, item, true);
        true
    }

    /// `swap_items(*, source, ignore_sticky_hold)` (`:248-287`)。
    pub fn swap_items(&mut self, source: Option<MonRef>, ignore_sticky_hold: bool) -> bool {
        let mons = self.actives();
        let names: ArrayVec<Item, 2> = mons.iter().map(|&m| self.mon(m).item.name()).collect();
        if names.iter().all(|n| *n == Item::None) {
            return false;
        }
        // Python の all(generator) は最初の偽で打ち切る。
        for &m in &mons {
            if !self.can_change_item(m, source, false, ignore_sticky_hold, true) {
                return false;
            }
        }
        for (i, &m) in mons.iter().enumerate() {
            self.change_item(m, names[1 - i], false);
        }
        true
    }

    /// `take_item(target, *, ignore_sticky_hold)` (`:289-311`)。
    pub fn take_item(&mut self, target: MonRef, ignore_sticky_hold: bool) -> bool {
        let source = self.foe(target);
        if !self.mon(target).has_item(None, false) || self.mon(source).has_item(None, false) {
            return false;
        }
        self.swap_items(Some(source), ignore_sticky_hold)
    }

    /// `consume_item(target, *, track_loss)` (`:313-334`)。
    pub fn consume_item(&mut self, target: MonRef, track_loss: bool) -> bool {
        if self.mon(target).item.is_berry() {
            let id = self.mon(target).item.id;
            self.mon_mut(target).mem_battle.ate_berry = true;
            if !self.suppress_berry_consumed {
                let mut ctx = EventCtx {
                    source: Some(target),
                    item_name: id,
                    ..Default::default()
                };
                self.emit::<ev::OnBerryConsumed>(&mut ctx, ());
            }
        }
        self.remove_item(target, Some(target), track_loss)
    }

    /// `force_trigger_berry(mon, *, track_loss)` (`:336-`)。
    /// jpoke の戻り値は None のため常に false を返す。
    pub fn force_trigger_berry(&mut self, mon: MonRef, track_loss: bool) -> bool {
        let prev = self.mon(mon).mem_battle;
        let mut hp_ctx = EventCtx {
            target: Some(mon),
            source: Some(mon),
            ..Default::default()
        };
        let max_hp = self.mon(mon).max_hp() as i32;
        self.emit::<ev::OnHpChanged>(&mut hp_ctx, max_hp);
        if self.mon(mon).item.is_berry() {
            self.emit::<ev::OnForceBerryTrigger>(&mut EventCtx::source(mon), ());
        }
        if self.mon(mon).item.is_berry() {
            self.consume_item(mon, true);
        }
        if !track_loss {
            let m = self.mon_mut(mon);
            m.mem_battle.last_lost_item = prev.last_lost_item;
            m.mem_battle.last_lost_item_turn = prev.last_lost_item_turn;
        }
        false
    }
}
