//! 効果オブジェクト (DESIGN §1.6, `model/effect.py` GameEffect と各サブクラス)。所有: P2-A。
//!
//! 共通: `revealed`, `disabled` (無効化理由の集合 = `fj_data::DisableReason` をビット位置にした u16。
//! jpoke の `_disabled_reasons` frozenset)。`enabled() = disabled == 0`。
//! `name()` は無効時に NONE (`model/effect.py:82-92`)、`id` が `base_name`。

use fj_data::{Ability, Ailment, DisableReason, Item, Move, MoveCategory, Type, Volatile};

use super::enums::{AbilityStateKind, Stat};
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
#[derive(Clone, Copy, Debug, Default, Hash)]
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
        AbilityState {
            id,
            revealed: true,
            disabled: Disabled::default(),
            count: 0,
            state: AbilityStateKind::None,
            is_hangry: false,
            activated_since_switch_in: false,
            mold_breaker_active: false,
            cud_chew_item: Item::None,
            cud_chew_turns: 0,
            saved_weather: fj_data::Weather::None,
            saved_weather_count: 0,
            weather_override_depth: 0,
            saved_weather_version: 0,
        }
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
        self.count = 0;
        self.state = AbilityStateKind::None;
        self.activated_since_switch_in = false;
        self.cud_chew_item = Item::None;
        self.cud_chew_turns = 0;
        self.saved_weather = fj_data::Weather::None;
        self.saved_weather_count = 0;
        self.weather_override_depth = 0;
        self.saved_weather_version = 0;
        self.reset_enable_state();
    }
    /// `model/ability.py:74-85`。
    pub fn reset_enable_state(&mut self) {
        let keep = self.has_flag(fj_data::AbilityFlag::PerBattleOnce)
            && self.disabled.contains(DisableReason::Consumed);
        self.disabled = Disabled::default();
        if keep {
            self.disabled.insert(DisableReason::Consumed);
        }
    }
    /// `model/ability.py:86`。
    pub fn has_flag(&self, f: fj_data::AbilityFlag) -> bool {
        self.id.data().has_flag(f)
    }
}

/// `model/item.py:10-80`。
#[derive(Clone, Copy, Debug, Default, Hash)]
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
        ItemState {
            id,
            revealed: true,
            disabled: Disabled::default(),
            count: 0,
            move_name: None,
        }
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
        self.reset_enable_state();
        self.count = 0;
        self.move_name = None;
    }
    /// `model/item.py:38`。
    pub fn reset_enable_state(&mut self) {
        let keep = self.disabled.contains(DisableReason::Consumed);
        self.disabled = Disabled::default();
        if keep {
            self.disabled.insert(DisableReason::Consumed);
        }
    }
    /// `model/item.py:45` (名前が「のみ」で終わる)。jpoke は `self.name` (無効時 "") を見るので無効なら false。
    pub fn is_berry(&self) -> bool {
        self.name().name().ends_with("のみ")
    }
    /// `is_choice` (`model/item.py`): こだわり系か (有効・無効によらない)。
    pub fn is_choice(&self) -> bool {
        matches!(
            self.id,
            Item::ChoiceScarf | Item::ChoiceBand | Item::ChoiceSpecs
        )
    }
}

/// `model/ailment.py:12-70`。
#[derive(Clone, Copy, Debug, Default, Hash)]
pub struct AilmentState {
    pub id: Ailment,
    pub disabled: Disabled,
    pub count: Option<i8>,
    pub elapsed_turns: u8,
}

impl AilmentState {
    /// `Ailment(name, count)` (`model/ailment.py:27`)。
    pub fn new(id: Ailment, count: Option<i8>) -> Self {
        AilmentState {
            id,
            disabled: Disabled::default(),
            count,
            elapsed_turns: 0,
        }
    }
    /// `is_active` (`model/ailment.py:46`): jpoke どおり `name != ""` (無効化中は false)。
    #[inline]
    pub fn is_active(&self) -> bool {
        self.name() != Ailment::None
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
        self.elapsed_turns = 0;
    }
    /// `model/ailment.py:60` (elapsed+1 と count 減算)。
    pub fn tick(&mut self) {
        self.elapsed_turns = self.elapsed_turns.saturating_add(1);
        if let Some(c) = self.count {
            self.count = Some((c - 1).max(0));
        }
    }
}

/// `model/volatile.py:12-55` (jpoke `Volatile`。ID enum と名前が衝突するため `VolatileState`)。
#[derive(Clone, Copy, Debug)]
pub struct VolatileState {
    pub id: Volatile,
    pub revealed: bool,
    pub disabled: Disabled,
    pub count: Option<i16>,
    pub move_name: Option<Move>,
    pub hp: u16,
    /// 既定 1/8。
    pub bind_damage_ratio: f64,
    /// jpoke `missed_boosts`: たくわえる を使ったのにランクが変わらなかった回数 (ぼうぎょ, とくぼう)。
    pub missed_boosts: [u8; 2],
}

impl VolatileState {
    /// jpoke `Volatile.stockpile_revert`: たくわえる が解けるときに戻す (ぼうぎょ, とくぼう) の変化量。
    pub fn stockpile_revert(&self) -> [(Stat, i8); 2] {
        let n = self.count.unwrap_or(0);
        let r = |missed: u8| -((n - i16::from(missed)).max(0) as i8);
        [
            (Stat::Def, r(self.missed_boosts[0])),
            (Stat::Spd, r(self.missed_boosts[1])),
        ]
    }
    /// `Volatile(name, count, move_name, hp, bind_damage_ratio)` (`model/volatile.py:30`)。
    pub fn new(id: Volatile, init: &VolatileInit) -> Self {
        VolatileState {
            id,
            revealed: true,
            disabled: Disabled::default(),
            count: init.count,
            move_name: init.move_name,
            hp: init.hp,
            bind_damage_ratio: init.bind_damage_ratio,
            missed_boosts: [0; 2],
        }
    }
    /// `count = max(0, count-1)` (`model/volatile.py:49`)。
    pub fn tick(&mut self) {
        if let Some(c) = self.count {
            self.count = Some((c - 1).max(0));
        }
    }
}

/// `VolatileManager.apply(..., **kwargs)` のキーワード引数 (`core/volatile_manager.py:51`)。
#[derive(Clone, Copy, Debug)]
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
#[derive(Clone, Copy, Debug, Hash)]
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
        let d = id.data();
        MoveSlot {
            id,
            pp: d.pp.min(u8::MAX as u32) as u8,
            revealed: true,
            disabled: Disabled::default(),
            ty: d.type_,
            category: d.category,
            base_power: d.power.map(i32::from),
        }
    }
    /// `reset(reset_pp)` (`model/move.py:43`)。
    pub fn reset(&mut self, reset_pp: bool) {
        let d = self.id.data();
        self.ty = d.type_;
        self.base_power = d.power.map(i32::from);
        self.category = d.category;
        if reset_pp {
            self.pp = d.pp.min(u8::MAX as u32) as u8;
        }
    }
}

/// 実行中の技 (DESIGN §1.6)。`slot=Some` のときは pp をスロットで読み書きし、
/// ty/category/base_power の書き換えはスロットにもミラーする (`Battle::set_active_move_*` 経由)。
/// わるあがき・FORCED・ON_MODIFY_MOVE の差し替え・ゆびをふる等の一時技は `slot=None`。
#[derive(Clone, Debug, Hash)]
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
        let d = id.data();
        ActiveMove {
            id,
            ty: d.type_,
            category: d.category,
            base_power: d.power.map(i32::from),
            is_forced_continuation,
            slot: None,
            temp_pp: d.pp,
        }
    }
    /// スロットの技 (`core/command_manager.py:171` はスロットの Move そのものを返す)。
    pub fn from_slot(owner: MonRef, slot_idx: u8, slot: &MoveSlot) -> Self {
        ActiveMove {
            id: slot.id,
            ty: slot.ty,
            category: slot.category,
            base_power: slot.base_power,
            is_forced_continuation: false,
            slot: Some((owner, slot_idx)),
            temp_pp: slot.pp as u32,
        }
    }
    /// `Move.has_flag` (`model/move.py:59`)。
    pub fn has_flag(&self, f: fj_data::MoveFlag) -> bool {
        self.id.data().has_flag(f)
    }
    /// `is_attack` (`model/move.py:121`)。
    pub fn is_attack(&self) -> bool {
        self.category != MoveCategory::Status
    }
}

/// `Pokemon.last_move` (DESIGN §1.6)。`last_move_type()` は実行中の当該技なら ActiveMove.ty、
/// そうでなければデータ値 (`model/pokemon.py:471-473`)。
#[derive(Clone, Copy, Debug, Hash)]
pub struct LastMove {
    pub id: Move,
    pub slot: Option<(MonRef, u8)>,
}
