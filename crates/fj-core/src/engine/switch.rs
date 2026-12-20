//! 交代 (DESIGN §3.3, `core/switch_manager.py`)。所有: P2-D。

use crate::state::{Battle, Interrupt, MonRef};

impl Battle {
    /// `Battle.run_switch(player, new, emit)` (`core/battle.py:1851`) / `run_switch_at` (`core/switch_manager.py:70-139`)。
    /// new_idx は team 添字。ハンドラ (ほえる/レッドカード等) からも呼ばれる。
    pub fn run_switch_at(&mut self, seat: u8, new_idx: u8, emit: bool) {
        todo!("P2-D: core/switch_manager.py:70 ({seat} {new_idx} {emit})")
    }
    /// `_process_events_after_switch` (`:141-155`)。
    pub fn process_events_after_switch(&mut self, mon: MonRef) {
        todo!("P2-D: core/switch_manager.py:141 ({mon:?})")
    }
    /// `resolve_pending_interrupts(ejectpack_flag)` (`:157-216`)。
    pub fn resolve_pending_interrupts(&mut self, flag: Interrupt) {
        todo!("P2-D: core/switch_manager.py:157 ({flag:?})")
    }
    /// `run_initial_switch` (`:218-232`)。
    pub fn run_initial_switch(&mut self) {
        todo!("P2-D: core/switch_manager.py:218")
    }
    /// `run_interrupt_switch(flag, each)` (`:234-295`)。
    pub fn run_interrupt_switch(&mut self, flag: Interrupt, each: bool) {
        todo!("P2-D: core/switch_manager.py:234 ({flag:?} {each})")
    }
    /// `run_faint_switch` (`:297-358`)。
    pub fn run_faint_switch(&mut self) {
        todo!("P2-D: core/switch_manager.py:297")
    }
    /// `_switch_in` (`:360-373`)。
    pub fn switch_in(&mut self, seat: u8, idx: u8) {
        todo!("P2-D: core/switch_manager.py:360 ({seat} {idx})")
    }
    /// `_switch_out` (`:375-400`)。
    pub fn switch_out(&mut self, mon: MonRef) {
        todo!("P2-D: core/switch_manager.py:375 ({mon:?})")
    }
    /// `override_ejectpack_interrupt(flag)` (`:402-434`)。
    pub fn override_ejectpack_interrupt(&mut self, flag: Interrupt) {
        todo!("P2-D: core/switch_manager.py:402 ({flag:?})")
    }
    /// `_register_handlers_on_switch_in` (`:436-444`): ability → item → ailment。
    pub fn register_handlers_on_switch_in(&mut self, mon: MonRef) {
        todo!("P2-D: core/switch_manager.py:436 ({mon:?})")
    }
    /// `_unregister_handlers_on_switch_out` (`:446-454`)。
    pub fn unregister_handlers_on_switch_out(&mut self, mon: MonRef) {
        todo!("P2-D: core/switch_manager.py:446 ({mon:?})")
    }
}
