//! 対戦状態 (DESIGN §1)。全て `Clone` な値型。所有: P2-A (enums.rs / refs.rs は契約)。

pub mod battle;
pub mod chance;
pub mod effects;
pub mod enums;
pub mod event_rng;
pub mod field;
mod key;
pub mod memory;
pub mod option;
pub mod player;
mod pod;
pub mod pokemon;
pub mod refs;

pub use battle::*;
pub use chance::*;
pub use effects::*;
pub use enums::*;
pub use event_rng::*;
pub use field::*;
pub use memory::*;
pub use option::*;
pub use player::*;
pub use pokemon::*;
pub use refs::*;
