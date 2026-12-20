//! 観測構築 (DESIGN §9.2, `core/observation_builder.py`)。所有: P2-D (Phase 4 まで後回し可)。

use crate::state::Battle;

impl Battle {
    /// `build_observation(observer)` (`core/battle.py:659`, `core/observation_builder.py:15-78`)。
    /// clone → 相手席を mask (`_mask` `:95-125`) → `use_command_snapshot=true`。
    pub fn build_observation(&mut self, seat: u8) -> Battle {
        todo!("P2-D (Phase 4): core/observation_builder.py:15 ({seat})")
    }
}
