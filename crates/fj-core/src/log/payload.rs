//! ログ payload (`core/log_payload.py`, DESIGN §5)。型は契約、`to_json` 等は P2-F。

use fj_data::{Ability, Ailment, Field, Item, Move, Species, Type, Volatile};

use crate::event::StatDelta;
use crate::state::{HpReason, StatReason};

/// `display_reason` / `message` (Python では任意文字列)。正規化時に文字列化する。
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum ReasonStr {
    /// `""`
    #[default]
    Empty,
    /// リテラル (`"タイプ無効"` 等、jpoke ソースの文字列そのまま)。
    Static(&'static str),
    Ability(Ability),
    Item(Item),
    Move(Move),
    Volatile(Volatile),
    Ailment(Ailment),
    Field(Field),
    StatReason(StatReason),
}

/// LogCode ごとの payload (`core/log_payload.py:56-185`)。`None` は jpoke の `payload=None`。
/// 全 payload 共通の `display_reason` は各 variant に持たせる。
#[derive(Clone, Debug, Default)]
pub enum Payload {
    #[default]
    None,
    /// `LogPayload` (基底のみ)。
    Base { reason: ReasonStr },
    /// `FailureLogPayload`。
    Failure { mv: Option<Move>, reason: ReasonStr },
    /// `HPChangePayload` (display_reason は常に空)。
    HpChange {
        value: i32,
        hp: u16,
        max_hp: u16,
        source: Option<Species>,
        internal_reason: HpReason,
    },
    /// `StatChangePayload`。
    StatChange {
        stats: StatDelta,
        source: Option<Species>,
        reason: ReasonStr,
    },
    /// `AilmentPayload`。
    Ailment {
        ailment: Ailment,
        source: Option<Species>,
        reason: ReasonStr,
    },
    /// `VolatilePayload`。
    Volatile {
        volatile: Volatile,
        source: Option<Species>,
        reason: ReasonStr,
    },
    /// `AbilityPayload`。
    Ability {
        ability: Ability,
        message: ReasonStr,
        reason: ReasonStr,
    },
    /// `ItemPayload`。
    Item { item: Item, reason: ReasonStr },
    /// `ItemRevealPayload`。
    ItemReveal {
        target: Species,
        item: Item,
        reason: ReasonStr,
    },
    /// `FieldPayload`。
    Field {
        field: Field,
        count: Option<i32>,
        reason: ReasonStr,
    },
    /// `MoveActionPayload`。
    MoveAction {
        mv: Option<Move>,
        value: Option<i32>,
        reason: ReasonStr,
    },
    /// `MoveRevealPayload`。
    MoveReveal {
        target: Species,
        mv: Move,
        reason: ReasonStr,
    },
    /// `TerastalPayload`。
    Terastal { ty: Option<Type>, reason: ReasonStr },
}
