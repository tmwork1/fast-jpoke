//! `core/player_state.py` PlayerState (DESIGN §1.4)。所有: P2-A。

use arrayvec::ArrayVec;
use fj_data::Volatile;

use super::effects::VolatileInit;
use super::enums::{Command, CommandType, Interrupt};
use super::pokemon::Pokemon;

/// 技4×(通常/メガ/テラ)+交代5+わるあがき。
pub type CmdList = ArrayVec<Command, 24>;

/// `baton_pass_data` (`core/switch_manager.py:70-139`)。volatile は挿入順保持。
#[derive(Debug, Default, Hash)] // Clone は state/pod.rs (ビット複製)
pub struct BatonData {
    /// `None` = 空 dict (しっぽきり: ランクは引き継がない `handlers/move_status.py:1084`)。
    pub boosts: Option<[i8; 8]>,
    pub volatiles: ArrayVec<(Volatile, VolatileInit), 8>,
}

/// `core/player_state.py:17-31`。
#[derive(Debug, Hash)] // Clone は state/pod.rs (ビット複製)
pub struct PlayerState {
    /// 対戦中に並び替えない (MonRef の team 添字が不変であることに依存)。
    pub team: ArrayVec<Pokemon, 6>,
    /// `selected_indexes` (selection = team[selected])。
    pub selected: ArrayVec<u8, 6>,
    /// `active_index`。
    pub active: Option<u8>,
    /// `reserved_commands` (FIFO: pop_command は先頭)。
    pub reserved: ArrayVec<Command, 4>,
    /// `last_available_commands` (観測スナップショット)。
    pub last_available: CmdList,
    pub required_command_type: Option<CommandType>,
    pub interrupt: Interrupt,
    pub has_switched: bool,
    pub switched_in_by_faint: bool,
    /// `baton_pass_data` (空 dict = None)。
    pub baton_pass: Option<BatonData>,
    pub last_move_succeeded: Option<bool>,
    pub ally_fainted_turn: Option<i32>,
    pub total_fainted_count: u8,
}

impl PlayerState {
    /// `core/player_state.py:17` (`_hide_initial_effects` `:42` を含む)。
    pub fn new(team: ArrayVec<Pokemon, 6>) -> Self {
        let mut s = PlayerState {
            team,
            selected: ArrayVec::new(),
            active: None,
            reserved: ArrayVec::new(),
            last_available: CmdList::new(),
            required_command_type: None,
            interrupt: Interrupt::None,
            has_switched: false,
            switched_in_by_faint: false,
            baton_pass: None,
            last_move_succeeded: None,
            ally_fainted_turn: None,
            total_fainted_count: 0,
        };
        s.set_effects_revealed(false);
        s
    }
    /// `_hide_initial_effects` / `reveal_sheet` の共通部。
    fn set_effects_revealed(&mut self, revealed: bool) {
        for mon in self.team.iter_mut() {
            mon.ability.revealed = revealed;
            mon.item.revealed = revealed;
            for m in mon.moves.iter_mut() {
                m.revealed = revealed;
            }
        }
    }
    /// `reveal_sheet` (`:56`)。
    pub fn reveal_sheet(&mut self) {
        self.set_effects_revealed(true);
    }
    /// `reset_turn_state` (`:64`)。active の mem_turn も含む。
    pub fn reset_turn_state(&mut self) {
        self.has_switched = false;
        self.switched_in_by_faint = false;
        self.last_move_succeeded = None;
        let a = self.active.expect("No active Pokemon found.");
        self.team[a as usize].reset_turn_state();
    }
    /// `selection` (`:79`): 選出の team 添字。
    pub fn selection(&self) -> &[u8] {
        &self.selected
    }
    /// `bench` (`:84`): 選出のうち active 以外の team 添字。
    pub fn bench(&self) -> ArrayVec<u8, 6> {
        let a = self.active.expect("No active Pokemon found.");
        self.selected.iter().copied().filter(|&i| i != a).collect()
    }
    /// `reserve_command` (`:90`)。
    pub fn reserve_command(&mut self, c: Command) {
        self.reserved.push(c);
    }
    /// `command_reserved` (`:94`)。
    pub fn command_reserved(&self) -> bool {
        !self.reserved.is_empty()
    }
    /// `next_command` (`:99`)。
    pub fn next_command(&self) -> Option<Command> {
        self.reserved.first().copied()
    }
    /// `pop_command` (`:105`)。
    pub fn pop_command(&mut self) -> Option<Command> {
        if self.reserved.is_empty() {
            None
        } else {
            Some(self.reserved.remove(0))
        }
    }
    /// `clear_reserved_commands` (`:111`)。
    pub fn clear_reserved_commands(&mut self) {
        self.reserved.clear();
    }
    /// `has_interrupt` (`:115`)。
    pub fn has_interrupt(&self) -> bool {
        self.interrupt != Interrupt::None
    }
    /// `tod_score(alpha)` (`:119-135`) を f64 で同式に。
    pub fn tod_score(&self, alpha: f64) -> f64 {
        let (mut n_alive, mut total_max_hp, mut total_hp) = (0u32, 0u32, 0u32);
        for &i in &self.selected {
            let mon = &self.team[i as usize];
            total_max_hp += mon.max_hp() as u32;
            total_hp += mon.hp as u32;
            if mon.hp > 0 {
                n_alive += 1;
            }
        }
        n_alive as f64 + alpha * total_hp as f64 / total_max_hp as f64
    }
}
