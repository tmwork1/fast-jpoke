//! 生成テーブルの行型 (手書き)。フィールドは jpoke の `data/models.py` に対応する。

use crate::{
    Ability, Ailment, DisableReason, DomainEvent, Event, Field, HandlerFn, Item, LethalEvent,
    LethalFn, Move, Regulation, Species, Type, Volatile,
};

/// ハンドラを登録するイベント (`Event` か `DomainEvent`)。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EventKind {
    Event(Event),
    Domain(DomainEvent),
}

/// jpoke `HandlerSource`。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HandlerSource {
    Ability,
    Item,
    Move,
    Ailment,
    Volatile,
    Field,
}

/// jpoke `ContextRole` (subject_spec の role 部)。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Role {
    Source,
    Target,
    Attacker,
    Defender,
}

/// jpoke `Side` (subject_spec の side 部)。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Side {
    /// `"self"`
    SelfSide,
    /// `"foe"`
    Foe,
}

/// ハンドラ関数に束縛された追加引数 (jpoke では lambda で渡しているもの)。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HandlerArg {
    None,
    Volatile(Volatile),
}

/// jpoke `Handler` の宣言 (ロジック以外の全フィールド)。
#[derive(Clone, Copy, Debug)]
pub struct HandlerDecl {
    pub event: EventKind,
    pub func: HandlerFn,
    pub arg: HandlerArg,
    pub source: HandlerSource,
    pub role: Role,
    pub side: Side,
    pub priority: i16,
    pub once: bool,
    pub skip_subject_check: bool,
    pub allow_fainted_subject: bool,
    pub ignored_disable_reasons: &'static [DisableReason],
}

/// jpoke `LethalSubject`。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LethalSubject {
    Attacker,
    Defender,
}

/// jpoke `LethalHandler` の宣言。
#[derive(Clone, Copy, Debug)]
pub struct LethalHandlerDecl {
    pub event: LethalEvent,
    pub func: LethalFn,
    pub subject: Option<LethalSubject>,
    pub priority: i16,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MoveCategory {
    Physical,
    Special,
    Status,
}

/// jpoke `MoveTarget`。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MoveTarget {
    Foe,
    FoeSide,
    OwnSide,
    /// `"self"`
    SelfTarget,
    Field,
}

/// jpoke `MultiHit`。
#[derive(Clone, Copy, Debug)]
pub struct MultiHit {
    pub min: u8,
    pub max: u8,
    pub check_hit_each_time: bool,
    pub power_sequence: &'static [u16],
}

#[derive(Debug)]
pub struct MoveData {
    pub id: Move,
    pub type_: Type,
    pub category: MoveCategory,
    /// わるあがき等の擬似技は 99999。
    pub pp: u32,
    pub power: Option<u16>,
    /// `None` は必中 (jpoke の `accuracy=None`)。
    pub accuracy: Option<u8>,
    pub priority: i8,
    pub crit_ratio: u8,
    pub target: MoveTarget,
    pub multi_hit: Option<MultiHit>,
    /// `MoveFlag::bit()` の OR。
    pub flags: u64,
    /// ps-champ-ja に存在する技か。
    pub exist: bool,
    pub handlers: &'static [HandlerDecl],
    pub lethal_handlers: &'static [LethalHandlerDecl],
}

#[derive(Debug)]
pub struct AbilityData {
    pub id: Ability,
    /// jpoke `ABILITIES` に定義があるか (false は図鑑にのみ現れる未実装特性)。
    pub implemented: bool,
    /// `AbilityFlag::bit()` の OR。
    pub flags: u8,
    pub handlers: &'static [HandlerDecl],
    pub lethal_handlers: &'static [LethalHandlerDecl],
}

#[derive(Debug)]
pub struct ItemData {
    pub id: Item,
    pub removable: bool,
    pub fling_power: u16,
    pub no_fling: bool,
    pub power_modifier_by_type: &'static [(Type, f64)],
    pub damage_modifier_by_type: &'static [(Type, f64)],
    /// (メガシンカ前, メガシンカ後)。
    pub mega_evolve: &'static [(Species, Species)],
    /// `Regulation::bit()` の OR。
    pub regulations: u8,
    pub handlers: &'static [HandlerDecl],
    pub lethal_handlers: &'static [LethalHandlerDecl],
}

/// `Field` の分類。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FieldKind {
    None,
    Weather,
    Terrain,
    Global,
    Side,
}

#[derive(Debug)]
pub struct FieldData {
    pub id: Field,
    pub max_count: u8,
    pub handlers: &'static [HandlerDecl],
    pub lethal_handlers: &'static [LethalHandlerDecl],
}

#[derive(Debug)]
pub struct AilmentData {
    pub id: Ailment,
    pub is_sleep: bool,
    pub uncurable: bool,
    pub handlers: &'static [HandlerDecl],
    pub lethal_handlers: &'static [LethalHandlerDecl],
}

#[derive(Debug)]
pub struct VolatileData {
    pub id: Volatile,
    pub forced: bool,
    pub handlers: &'static [HandlerDecl],
    pub lethal_handlers: &'static [LethalHandlerDecl],
}

#[derive(Debug)]
pub struct SpeciesData {
    pub id: Species,
    pub showdown_id: &'static str,
    pub showdown_name: &'static str,
    pub num: u16,
    pub forme: &'static str,
    pub base_forme: &'static str,
    pub types: &'static [Type],
    /// 特性が無い種族は `[Ability::None]` (jpoke と同じ)。
    pub abilities: &'static [Ability],
    /// 種族値 [H, A, B, C, D, S]。
    pub base: [u8; 6],
    /// 体重 kg (jpoke と同じ float)。
    pub weight: f64,
    pub height: f64,
    pub pre_evolution: Option<Species>,
    pub evos: &'static [Species],
    /// (オス, メス)。性別不明は (0.0, 0.0)。
    pub gender_ratio: (f64, f64),
    /// pokedex.json の requiredItem (道具名。jpoke ITEMS に無い場合もあるため文字列)。
    pub required_item: &'static str,
    /// `Regulation::bit()` の OR。
    pub regulations: u8,
    pub banned_moves: &'static [(Regulation, &'static [Move])],
    /// メガ形態なら (メガシンカ前, メガストーン)。
    pub mega_base: Option<(Species, Item)>,
    /// 取りうるメガ形態 (メガストーン, メガ形態)。
    pub megas: &'static [(Item, Species)],
    pub learnset_start: u32,
    pub learnset_len: u16,
}
