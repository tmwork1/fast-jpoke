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

// ---- 文字列化 (P2-F) ---------------------------------------------------------

use super::json::{obj, J};

impl ReasonStr {
    /// jpoke 側の文字列 (`display_reason` / `message` の値)。
    pub fn as_str(&self) -> &'static str {
        match *self {
            ReasonStr::Empty => "",
            ReasonStr::Static(s) => s,
            ReasonStr::Ability(x) => x.name(),
            ReasonStr::Item(x) => x.name(),
            ReasonStr::Move(x) => x.name(),
            ReasonStr::Volatile(x) => x.name(),
            ReasonStr::Ailment(x) => x.name(),
            ReasonStr::Field(x) => x.name(),
            ReasonStr::StatReason(r) => stat_reason_str(r),
        }
    }
}

/// jpoke `HPChangeReason` 文字列 (`types/literals.py:73`)。
pub fn hp_reason_str(r: HpReason) -> &'static str {
    match r {
        HpReason::None => "",
        HpReason::MoveDamage => "move_damage",
        HpReason::Sandstorm => "sandstorm",
        HpReason::Poison => "poison",
        HpReason::Burn => "burn",
        HpReason::Recoil => "recoil",
        HpReason::SelfAttack => "self_attack",
        HpReason::PainSplit => "pain_split",
        HpReason::SelfCost => "self_cost",
        HpReason::FixedRecoil => "fixed_recoil",
        HpReason::BenchHeal => "bench_heal",
        HpReason::Drain => "drain",
        HpReason::Perish => "perish",
        HpReason::Ability => "ability",
    }
}

/// jpoke `StatChangeReason` 文字列 (`types/literals.py:89`)。
pub fn stat_reason_str(r: StatReason) -> &'static str {
    match r {
        StatReason::None => "",
        StatReason::Intimidate => "いかく",
        StatReason::MirrorArmor => "ミラーアーマー",
        StatReason::Opportunist => "びんじょう",
        StatReason::MirrorHerb => "ものまねハーブ",
        StatReason::Octolock => "たこがため",
        StatReason::Moody => "ムラっけ",
        StatReason::Berserk => "ぎゃくじょう",
        StatReason::SyrupBomb => "あめまみれ",
    }
}

fn sp(s: Option<Species>) -> J {
    s.map(|x| x.name()).into()
}

fn mv_or_empty(m: Option<Move>) -> J {
    m.map_or("", |x| x.name()).into()
}

impl Payload {
    /// jpoke `dataclasses.asdict(payload)` 相当 (フィールド順も dataclass 定義順)。`None` は null。
    pub fn to_j(&self) -> J {
        let dr = |r: &ReasonStr| J::from(r.as_str());
        match self {
            Payload::None => J::Null,
            Payload::Base { reason } => obj([("display_reason", dr(reason))]),
            Payload::Failure { mv, reason } => {
                obj([("display_reason", dr(reason)), ("move", mv_or_empty(*mv))])
            }
            Payload::HpChange {
                value,
                hp,
                max_hp,
                source,
                internal_reason,
            } => obj([
                ("display_reason", "".into()),
                ("value", J::Int(*value as i64)),
                ("hp", J::Int(*hp as i64)),
                ("max_hp", J::Int(*max_hp as i64)),
                ("source", sp(*source)),
                ("internal_reason", hp_reason_str(*internal_reason).into()),
            ]),
            Payload::StatChange {
                stats,
                source,
                reason,
            } => obj([
                ("display_reason", dr(reason)),
                (
                    "stats",
                    J::Obj(
                        stats
                            .iter()
                            .map(|(s, v)| (s.name().to_string(), J::Int(*v as i64)))
                            .collect(),
                    ),
                ),
                ("source", sp(*source)),
            ]),
            Payload::Ailment {
                ailment,
                source,
                reason,
            } => obj([
                ("display_reason", dr(reason)),
                ("ailment", ailment.name().into()),
                ("source", sp(*source)),
            ]),
            Payload::Volatile {
                volatile,
                source,
                reason,
            } => obj([
                ("display_reason", dr(reason)),
                ("volatile", volatile.name().into()),
                ("source", sp(*source)),
            ]),
            Payload::Ability {
                ability,
                message,
                reason,
            } => obj([
                ("display_reason", dr(reason)),
                ("ability", ability.name().into()),
                ("message", message.as_str().into()),
            ]),
            Payload::Item { item, reason } => {
                obj([("display_reason", dr(reason)), ("item", item.name().into())])
            }
            Payload::ItemReveal {
                target,
                item,
                reason,
            } => obj([
                ("display_reason", dr(reason)),
                ("target", target.name().into()),
                ("item", item.name().into()),
            ]),
            Payload::Field {
                field,
                count,
                reason,
            } => obj([
                ("display_reason", dr(reason)),
                ("field", field.name().into()),
                ("count", count.map(|c| c as i64).into()),
            ]),
            Payload::MoveAction { mv, value, reason } => obj([
                ("display_reason", dr(reason)),
                ("move", mv_or_empty(*mv)),
                ("value", value.map(|c| c as i64).into()),
            ]),
            Payload::MoveReveal { target, mv, reason } => obj([
                ("display_reason", dr(reason)),
                ("target", target.name().into()),
                ("move", mv.name().into()),
            ]),
            Payload::Terastal { ty, reason } => obj([
                ("display_reason", dr(reason)),
                ("type", ty.map(|t| t.name()).into()),
            ]),
        }
    }
}
