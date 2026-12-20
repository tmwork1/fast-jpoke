//! fast-jpoke のコア (状態・乱数・イベント・ダメージ・ターン進行・ハンドラ)。
//!
//! 設計は docs/DESIGN.md、ストリーム別の担当ファイルと実装対象は docs/CONTRACT.md。

// ハンドラ関数は jpoke の日本語名をそのまま使う (DESIGN §6.1)。
#![allow(
    non_snake_case,
    uncommon_codepoints,
    mixed_script_confusables,
    confusable_idents
)]
#![allow(clippy::too_many_arguments, clippy::new_without_default)]

pub mod engine;
pub mod event;
pub mod handlers;
pub mod lethal;
pub mod log;
pub mod prof;
pub mod py;
pub mod pyhash;
pub mod rng;
pub mod state;

pub use engine::{
    panic_message, AilmentOpts, DamageRolls, HpDelta, InvalidCommand, MoveSlotOutOfRange,
};
pub use event::{ev, AttackCtx, EventCtx, EventId, EventSig, HandlerKey, PyVal, StatDelta, HR};
pub use fj_data;
pub use log::{LogCode, LogSrc, Payload, ReasonStr};
pub use state::*;

#[cfg(test)]
mod contract_tests;
