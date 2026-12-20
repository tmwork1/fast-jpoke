//! コマンド (DESIGN §3.0, `core/command_manager.py`, `core/battle.py:975-1060`)。所有: P2-D。

use crate::state::{ActiveMove, Battle, CmdList, Command, Phase};

impl Battle {
    /// `available_switch_commands_at(index, force)` (`core/command_manager.py:42-91`)。
    pub fn available_switch_commands(&mut self, seat: u8, force: bool) -> CmdList {
        todo!("P2-D: core/command_manager.py:42 ({seat} {force})")
    }
    /// `available_action_commands_at(index)` (`:97-137`)。ON_MODIFY_COMMAND_OPTIONS を発火。
    pub fn available_action_commands(&mut self, seat: u8) -> CmdList {
        todo!("P2-D: core/command_manager.py:97 ({seat})")
    }
    /// `Battle.available_commands(player)` (`core/battle.py:975-1007`)。
    pub fn available_commands(&mut self, seat: u8) -> CmdList {
        todo!("P2-D: core/battle.py:975 ({seat})")
    }
    /// `is_struggle_only` (`core/battle.py:1009`)。
    pub fn is_struggle_only(&mut self, seat: u8) -> bool {
        todo!("P2-D: core/battle.py:1009 ({seat})")
    }
    /// `resolve_move_at(index, command)` (`:151-171`): スロットの技 (ActiveMove::from_slot)、
    /// FORCED/STRUGGLE は新規一時技。
    pub fn resolve_move_at(&mut self, seat: u8, cmd: Command) -> ActiveMove {
        todo!("P2-D: core/command_manager.py:151 ({seat} {cmd:?})")
    }
    /// `resolve_command_at(phase, indexes)` (`:187-228`) の 1 席分 (交代先の問い合わせ):
    /// (a) 各席の `last_available` 更新 (b) `required_command_type` 設定 (c) `self.policies[seat]` 呼び出し、の順。
    pub fn resolve_switch_command(&mut self, phase: Phase, seat: u8) -> Command {
        todo!("P2-D: core/command_manager.py:187 ({phase:?} {seat})")
    }
    /// `validate_command_at(index, command)` (`:234-250`)。
    pub fn validate_command(&mut self, seat: u8, cmd: Command) -> bool {
        todo!("P2-D: core/command_manager.py:234 ({seat} {cmd:?})")
    }
    /// `_can_use_megaevol(state)` (`:252-265`)。
    pub fn can_use_megaevol(&self, seat: u8) -> bool {
        todo!("P2-D: core/command_manager.py:252 ({seat})")
    }
    /// `_can_use_terastal(state)` (`:267-280`)。
    pub fn can_use_terastal(&self, seat: u8) -> bool {
        todo!("P2-D: core/command_manager.py:267 ({seat})")
    }
}
