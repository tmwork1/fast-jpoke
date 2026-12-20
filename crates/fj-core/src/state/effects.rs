//! 効果オブジェクト (DESIGN §1.6, `model/effect.py` GameEffect と各サブクラス)。所有: P2-A。
//!
//! 共通: `revealed`, `disabled` (無効化理由の集合 = `fj_data::DisableReason` をビット位置にした u16。
//! jpoke の `_disabled_reasons` frozenset)。`enabled() = disabled == 0`。
//! `name()` は無効時に NONE (`model/effect.py:82-92`)、`id` が `base_name`。

use fj_data::{Ability, Ailment, DisableReason, Item, Move, MoveCategory, Type, Volatile};

use super::enums::AbilityStateKind;
use super::refs::MonRef;

/// 無効化理由の集合 (bit = `DisableReason as u16`)。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Disabled(pub u16);

impl Disabled {
    #[inline]
    pub const fn bit(r: DisableReason) -> u16 {
        1 << (r as u16)
    }
    #[inline]
    pub fn contains(self, r: DisableReason) -> bool {
        self.0 & Self::bit(r) != 0
    }
    #[inline]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
    /// `add_disable_reason` (`model/effect.py:122`)。追加されたら true。
    pub fn insert(&mut self, r: DisableReason) -> bool {
        let had = self.contains(r);
        self.0 |= Self::bit(r);
        !had
    }
    /// `remove_disable_reason` (`model/effect.py:130`)。除去されたら true。
    pub fn remove(&mut self, r: DisableReason) -> bool {
        let had = self.contains(r);
        self.0 &= !Self::bit(r);
        had
    }
    /// `enabled_ignoring(reasons)` (`model/effect.py:102`): mask 以外の理由が無いか。
    #[inline]
    pub fn empty_ignoring(self, mask: u16) -> bool {
        self.0 & !mask == 0
    }
}

/// `model/ability.py:20-48`。
#[derive(Clone, Debug, Default)]
pub struct AbilityState {
    pub id: Ability,
    pub revealed: bool,
    pub disabled: Disabled,
    pub count: i16,
    pub state: AbilityStateKind,
    pub is_hangry: bool,
    pub activated_since_switch_in: bool,
    pub mold_breaker_active: bool,
    pub cud_chew_item: Item,
    pub cud_chew_turns: u8,
    pub saved_weather: fj_data::Weather,
    pub saved_weather_count: i8,
    pub weather_override_depth: u8,
    pub saved_weather_version: u32,
}

impl AbilityState {
    /// `Ability(name)` (`model/ability.py:23`)。
    pub fn new(id: Ability) -> Self {
        todo!("P2-A: model/ability.py:23-57 ({id:?})")
    }
    #[inline]
    pub fn enabled(&self) -> bool {
        self.disabled.is_empty()
    }
    /// 無効なら `Ability::None` (`model/effect.py:82`)。
    #[inline]
    pub fn name(&self) -> Ability {
        if self.enabled() {
            self.id
        } else {
            Ability::None
        }
    }
    /// `model/ability.py:58-73`。per_battle_once + consumed の維持に注意。
    pub fn reset_on_switch_out(&mut self) {
        todo!("P2-A: model/ability.py:58")
    }
    /// `model/ability.py:74-85`。
    pub fn reset_enable_state(&mut self) {
        todo!("P2-A: model/ability.py:74")
    }
    /// `model/ability.py:86`。
    pub fn has_flag(&self, f: fj_data::AbilityFlag) -> bool {
        self.id.data().has_flag(f)
    }
}

/// `model/item.py:10-80`。
#[derive(Clone, Debug, Default)]
pub struct ItemState {
    pub id: Item,
    pub revealed: bool,
    pub disabled: Disabled,
    pub count: i16,
    pub move_name: Option<Move>,
}

impl ItemState {
    /// `Item(name)` (`model/item.py:17`)。
    pub fn new(id: Item) -> Self {
        todo!("P2-A: model/item.py:17 ({id:?})")
    }
    #[inline]
    pub fn enabled(&self) -> bool {
        self.disabled.is_empty()
    }
    #[inline]
    pub fn name(&self) -> Item {
        if self.enabled() {
            self.id
        } else {
            Item::None
        }
    }
    /// `model/item.py:29-37`。
    pub fn reset_on_switch_out(&mut self) {
        todo!("P2-A: model/item.py:29")
    }
    /// `model/item.py:38`。
    pub fn reset_enable_state(&mut self) {
        todo!("P2-A: model/item.py:38")
    }
    /// `model/item.py:45` (名前が「のみ」で終わる)。
    pub fn is_berry(&self) -> bool {
        todo!("P2-A: model/item.py:45")
    }
}

/// `model/ailment.py:12-70`。
#[derive(Clone, Debug, Default)]
pub struct AilmentState {
    pub id: Ailment,
    pub disabled: Disabled,
    pub count: Option<i8>,
    pub elapsed_turns: u8,
}

impl AilmentState {
    /// `Ailment(name, count)` (`model/ailment.py:27`)。
    pub fn new(id: Ailment, count: Option<i8>) -> Self {
        todo!("P2-A: model/ailment.py:27 ({id:?} {count:?})")
    }
    /// `is_active` (`model/ailment.py:46`)。
    #[inline]
    pub fn is_active(&self) -> bool {
        self.id != Ailment::None
    }
    /// 無効なら None (GameEffect.name)。
    #[inline]
    pub fn name(&self) -> Ailment {
        if self.disabled.is_empty() {
            self.id
        } else {
            Ailment::None
        }
    }
    /// `model/ailment.py:39`。
    pub fn reset_on_switch_out(&mut self) {
        todo!("P2-A: model/ailment.py:39")
    }
    /// `model/ailment.py:60` (elapsed+1 と count 減算)。
    pub fn tick(&mut self) {
        todo!("P2-A: model/ailment.py:60")
    }
}

/// `model/volatile.py:12-55` (jpoke `Volatile`。ID enum と名前が衝突するため `VolatileState`)。
#[derive(Clone, Debug)]
pub struct VolatileState {
    pub id: Volatile,
    pub revealed: bool,
    pub disabled: Disabled,
    pub count: Option<i16>,
    pub move_name: Option<Move>,
    pub hp: u16,
    /// 既定 1/8。
    pub bind_damage_ratio: f64,
}

impl VolatileState {
    /// `Volatile(name, count, move_name, hp, bind_damage_ratio)` (`model/volatile.py:30`)。
    pub fn new(id: Volatile, init: &VolatileInit) -> Self {
        todo!("P2-A: model/volatile.py:30 ({id:?} {init:?})")
    }
    /// `count = max(0, count-1)` (`model/volatile.py:49`)。
    pub fn tick(&mut self) {
        todo!("P2-A: model/volatile.py:49")
    }
}

/// `VolatileManager.apply(..., **kwargs)` のキーワード引数 (`core/volatile_manager.py:51`)。
#[derive(Clone, Debug)]
pub struct VolatileInit {
    pub count: Option<i16>,
    pub source: Option<MonRef>,
    pub move_name: Option<Move>,
    pub hp: u16,
    pub bind_damage_ratio: f64,
}

impl Default for VolatileInit {
    fn default() -> Self {
        VolatileInit {
            count: None,
            source: None,
            move_name: None,
            hp: 0,
            bind_damage_ratio: 1.0 / 8.0,
        }
    }
}

/// 技スロット (`model/move.py:11-45`)。
#[derive(Clone, Debug)]
pub struct MoveSlot {
    pub id: Move,
    pub pp: u8,
    pub revealed: bool,
    pub disabled: Disabled,
    pub ty: Type,
    pub category: MoveCategory,
    pub base_power: Option<i32>,
}

impl MoveSlot {
    /// `Move(name)` (`model/move.py:24`)。pp はデータ値 (わるあがき等 99999 はスロットに置かない)。
    pub fn new(id: Move) -> Self {
        todo!("P2-A: model/move.py:24 ({id:?})")
    }
    /// `reset(reset_pp)` (`model/move.py:43`)。
    pub fn reset(&mut self, reset_pp: bool) {
        todo!("P2-A: model/move.py:43 ({reset_pp})")
    }
}

/// 実行中の技 (DESIGN §1.6)。`slot=Some` のときは pp をスロットで読み書きし、
/// ty/category/base_power の書き換えはスロットにもミラーする (`Battle::set_active_move_*` 経由)。
/// わるあがき・FORCED・ON_MODIFY_MOVE の差し替え・ゆびをふる等の一時技は `slot=None`。
#[derive(Clone, Debug)]
pub struct ActiveMove {
    pub id: Move,
    pub ty: Type,
    pub category: MoveCategory,
    pub base_power: Option<i32>,
    pub is_forced_continuation: bool,
    /// (使用者, スロット添字)。
    pub slot: Option<(MonRef, u8)>,
    /// slot=None のときの pp (`Move.pp` の初期値はデータ値)。
    pub temp_pp: u32,
}

impl ActiveMove {
    /// 一時技 `Move(name, is_forced_continuation)` (`model/move.py:24`)。
    pub fn temp(id: Move, is_forced_continuation: bool) -> Self {
        todo!("P2-A: model/move.py:24 ({id:?} {is_forced_continuation})")
    }
    /// スロットの技 (`core/command_manager.py:171` はスロットの Move そのものを返す)。
    pub fn from_slot(owner: MonRef, slot_idx: u8, slot: &MoveSlot) -> Self {
        todo!("P2-A: ({owner:?} {slot_idx} {slot:?})")
    }
    /// `Move.has_flag` (`model/move.py:59`)。
    pub fn has_flag(&self, f: fj_data::MoveFlag) -> bool {
        self.id.data().has_flag(f)
    }
    /// `is_attack` (`model/move.py:121`)。
    pub fn is_attack(&self) -> bool {
        todo!("P2-A: model/move.py:121")
    }
}

/// `Pokemon.last_move` (DESIGN §1.6)。`last_move_type()` は実行中の当該技なら ActiveMove.ty、
/// そうでなければデータ値 (`model/pokemon.py:471-473`)。
#[derive(Clone, Copy, Debug)]
pub struct LastMove {
    pub id: Move,
    pub slot: Option<(MonRef, u8)>,
}
