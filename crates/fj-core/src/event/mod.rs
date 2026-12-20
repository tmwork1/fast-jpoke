//! イベントシステム (DESIGN §2)。所有: P2-B (`value.rs` と `EventSig` は契約、`gen_*.rs` は codegen 出力)。
//!
//! 呼び出し側 API:
//! - `b.emit::<ev::OnCalcPowerModifier>(&mut ctx, 4096)` — ctx あり (全ハンドラで同一 ctx を共有、変更は呼び出し元に見える)
//! - `b.emit_noctx::<ev::OnTurnEnd>((), true)` — ctx なし (ハンドラごとに主体から EventCtx を生成)

pub mod ctx;
pub mod emit;
pub mod registry;
pub mod value;

#[rustfmt::skip]
#[allow(clippy::all)]
pub mod gen_dispatch;
#[rustfmt::skip]
#[allow(clippy::all)]
pub mod gen_events;
#[rustfmt::skip]
#[allow(clippy::all)]
pub mod gen_handlers;

pub use ctx::{AttackCtx, CtxRoles, EventCtx};
pub use gen_events::{ev, EventId};
pub use gen_handlers::{effect_handlers, HandlerKey, HandlerMeta, HANDLER_META};
pub use registry::{EffectRef, Entry, Registry};
pub use value::{PyVal, StatDelta, HR};

use crate::state::Battle;

/// イベントの静的署名 (codegen が `gen_events.rs` で全イベントに実装)。
pub trait EventSig {
    const ID: EventId;
    /// DomainEvent は emit で並べ替えない (`core/event_manager.py:159-160`)。
    const DOMAIN: bool;
    type Ctx: CtxRoles + Clone;
    type Val;
    /// `gen_dispatch.rs` の該当関数へ。
    fn dispatch(key: HandlerKey, b: &mut Battle, c: &mut Self::Ctx, v: Self::Val) -> HR<Self::Val>;
}
