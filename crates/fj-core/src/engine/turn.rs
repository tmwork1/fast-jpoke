//! ターン進行 (DESIGN §3.1-3.2, `core/turn_controller.py`, `core/battle.py:1195-1340`)。所有: P2-D。

use crate::state::{Battle, Command};

impl Battle {
    /// `Battle.start` (`core/battle.py:1253`) → `start_battle` (`core/turn_controller.py:133-152`)。
    /// selections: 各席の選出 (team 添字)。jpoke は choose_selection、Rust は引数。
    pub fn start(&mut self, selections: [&[u8]; 2]) {
        todo!("P2-D: core/turn_controller.py:133 ({selections:?})")
    }
    /// `Battle.step(commands)` (`core/battle.py:1260-1300`) → `TurnController.step` (`:162-204`)。
    /// 割り込み交代の交代先は `self.policies` (engine/command.rs `resolve_switch_command`)。
    pub fn step(&mut self, cmds: [Command; 2]) {
        todo!("P2-D: core/turn_controller.py:162 ({cmds:?})")
    }
    /// `can_continue(max_turns)` (`core/battle.py:1323`)。
    pub fn can_continue(&self, max_turns: i32) -> bool {
        todo!("P2-D: core/battle.py:1323 ({max_turns})")
    }
    /// `finished` (`core/battle.py:2084`)。
    pub fn finished(&self) -> bool {
        todo!("P2-D: core/battle.py:2084")
    }
    /// `judge_winner` (`core/turn_controller.py:68-91`)。
    pub fn judge_winner(&mut self) -> Option<u8> {
        todo!("P2-D: core/turn_controller.py:68")
    }
    /// `flush_winner_log` (`:93-110`): deferred_flush_depth==0 のときのみ GAME_WON→GAME_LOST。
    pub fn flush_winner_log(&mut self) {
        todo!("P2-D: core/turn_controller.py:93")
    }
    /// `:111`。
    pub fn begin_deferred_winner_log(&mut self) {
        todo!("P2-D: core/turn_controller.py:111")
    }
    /// `:124`。
    pub fn end_deferred_winner_log(&mut self) {
        todo!("P2-D: core/turn_controller.py:124")
    }
    /// `has_interrupt` (`core/battle.py:1835`)。
    pub fn has_interrupt(&self) -> bool {
        todo!("P2-D: core/battle.py:1835")
    }
    /// `is_new_turn` (`core/battle.py:1843`) = どの席も interrupt なし。
    pub fn is_new_turn(&self) -> bool {
        todo!("P2-D: core/battle.py:1843")
    }
    /// `_begin_turn` (`:206`)。
    pub fn begin_turn(&mut self) {
        todo!("P2-D: core/turn_controller.py:206")
    }
    /// `_discard_stale_commands` (`:214`)。
    pub fn discard_stale_commands(&mut self) {
        todo!("P2-D: core/turn_controller.py:214")
    }
    /// `_run_switch_phase` (`:242-297`)。
    pub fn run_switch_phase(&mut self) {
        todo!("P2-D: core/turn_controller.py:242")
    }
    /// `_resolve_action_order` (`:299-307`)。
    pub fn resolve_action_order_phase(&mut self) {
        todo!("P2-D: core/turn_controller.py:299")
    }
    /// `_run_terastal_phase` (`:309-328`)。
    pub fn run_terastal_phase(&mut self) {
        todo!("P2-D: core/turn_controller.py:309")
    }
    /// `_run_megaevolve_phase` (`:330-367`)。
    pub fn run_megaevolve_phase(&mut self) {
        todo!("P2-D: core/turn_controller.py:330")
    }
    /// `_run_before_move_phase` (`:369-395`)。
    pub fn run_before_move_phase(&mut self) {
        todo!("P2-D: core/turn_controller.py:369")
    }
    /// `_resolve_action_interrupts(index)` (`:397-424`)。
    pub fn resolve_action_interrupts(&mut self, seat: u8) {
        todo!("P2-D: core/turn_controller.py:397 ({seat})")
    }
    /// `_run_move_phase` (`:426-501`)。
    pub fn run_move_phase(&mut self) {
        todo!("P2-D: core/turn_controller.py:426")
    }
    /// `_run_end_phase` (`:503-552`)。
    pub fn run_end_phase(&mut self) {
        todo!("P2-D: core/turn_controller.py:503")
    }
}
