//! 場の操作 (DESIGN §3.6, `core/field_manager.py`, `core/battle.py:797-866, 1573-1661`)。所有: P2-E。
//! 状態型は `state/field.rs`。活性化時は owner ごとに登録 (天候/地形/全体は Seat(0),Seat(1)、サイドは Seat(owner))。

use fj_data::{Field, GlobalField, SideField, Terrain, Weather};

use crate::state::{Battle, MonRef};

impl Battle {
    // ---- 参照 ------------------------------------------------------------
    /// `raw_weather` (`core/battle.py:797`)。
    pub fn raw_weather(&self) -> Weather {
        todo!("P2-E: core/battle.py:797")
    }
    /// `weather` (`:802`): `WeatherManager.active` (`core/field_manager.py:346`, ON_CHECK_WEATHER_ENABLED)。
    pub fn weather(&mut self) -> Weather {
        todo!("P2-E: core/battle.py:802")
    }
    /// `weather_for(mon)` (`:806-821`): ON_CHECK_WEATHER_IMMUNE。
    pub fn weather_for(&mut self, mon: MonRef) -> Weather {
        todo!("P2-E: core/battle.py:806 ({mon:?})")
    }
    /// `terrain` (`:823`)。
    pub fn terrain(&self) -> Terrain {
        todo!("P2-E: core/battle.py:823")
    }
    /// 統合 Field id の count (`BaseFieldManager.get` `core/field_manager.py:71`)。side は seat 指定。
    pub fn field_count(&self, f: Field, seat: Option<u8>) -> i8 {
        todo!("P2-E: core/field_manager.py:71 ({f:?} {seat:?})")
    }

    // ---- 共通 (BaseFieldManager) ------------------------------------------
    /// `tick_down(name)` (`:82-96`)。
    pub fn tick_down_field(&mut self, f: Field, seat: Option<u8>) {
        todo!("P2-E: core/field_manager.py:82 ({f:?} {seat:?})")
    }
    /// `_activate_field` (`:98-110`): count 設定 → owner ごと register → FIELD_STARTED → emit_noctx(ON_FIELD_ACTIVATE)。
    pub fn activate_field_slot(&mut self, f: Field, seat: Option<u8>, count: i8) {
        todo!("P2-E: core/field_manager.py:98 ({f:?} {seat:?} {count})")
    }
    /// `_deactivate_field` (`:112-122`): count=0 → FIELD_ENDED → emit(ON_FIELD_DEACTIVATE) → unregister。
    pub fn deactivate_field_slot(&mut self, f: Field, seat: Option<u8>) {
        todo!("P2-E: core/field_manager.py:112 ({f:?} {seat:?})")
    }
    /// `_has_turn_end_tick` (`:124-134`)。
    pub fn field_has_turn_end_tick(&self, f: Field) -> bool {
        todo!("P2-E: core/field_manager.py:124 ({f:?})")
    }

    // ---- 天候・地形 (ExclusiveFieldManager / WeatherManager) ----------------
    /// `WeatherManager.apply` (`:354-362`, WEATHER_PRIORITY) → `ExclusiveFieldManager.apply` (`:183-222`)。
    pub fn apply_weather(&mut self, w: Weather, count: i8, source: Option<MonRef>) -> bool {
        todo!("P2-E: core/field_manager.py:354 ({w:?} {count} {source:?})")
    }
    /// `ExclusiveFieldManager.remove` (`:224-236`)。
    pub fn remove_weather(&mut self) -> bool {
        todo!("P2-E: core/field_manager.py:224")
    }
    /// `tick_down_current` (`:238-263`)。
    pub fn tick_down_weather(&mut self) {
        todo!("P2-E: core/field_manager.py:238")
    }
    /// `TerrainManager.apply` (`:183-222`)。
    pub fn apply_terrain(&mut self, t: Terrain, count: i8, source: Option<MonRef>) -> bool {
        todo!("P2-E: core/field_manager.py:183 ({t:?} {count} {source:?})")
    }
    pub fn remove_terrain(&mut self) -> bool {
        todo!("P2-E: core/field_manager.py:224")
    }
    pub fn tick_down_terrain(&mut self) {
        todo!("P2-E: core/field_manager.py:238")
    }

    // ---- 全体・サイド (StackableFieldManager / SideFieldManager) ------------
    /// `StackableFieldManager.activate` (`:285-317`)。
    pub fn activate_global(&mut self, g: GlobalField, count: i8) -> bool {
        todo!("P2-E: core/field_manager.py:285 ({g:?} {count})")
    }
    /// `deactivate` (`:319-333`)。
    pub fn deactivate_global(&mut self, g: GlobalField) -> bool {
        todo!("P2-E: core/field_manager.py:319 ({g:?})")
    }
    /// `SideFieldManager.apply` (`:401-433`)。
    pub fn apply_side(
        &mut self,
        seat: u8,
        s: SideField,
        count: i8,
        source: Option<MonRef>,
    ) -> bool {
        todo!("P2-E: core/field_manager.py:401 ({seat} {s:?} {count} {source:?})")
    }
    /// `StackableFieldManager.activate` (サイド版, `:285`)。
    pub fn activate_side(&mut self, seat: u8, s: SideField, count: i8) -> bool {
        todo!("P2-E: core/field_manager.py:285 ({seat} {s:?} {count})")
    }
    pub fn deactivate_side(&mut self, seat: u8, s: SideField) -> bool {
        todo!("P2-E: core/field_manager.py:319 ({seat} {s:?})")
    }
    /// `swap_fields(other, names)` (`:435-479`, イベント・ログなし)。
    pub fn swap_side_fields(&mut self, names: &[SideField]) {
        todo!("P2-E: core/field_manager.py:435 ({names:?})")
    }

    // ---- Battle 公開 API (シナリオ構築・bot 盤面同期) ------------------------
    /// `set_weather(name, count=5)` (`core/battle.py:1573`)。
    pub fn set_weather(&mut self, w: Weather, count: i8) -> bool {
        todo!("P2-E: core/battle.py:1573 ({w:?} {count})")
    }
    /// `set_terrain` (`:1594`)。
    pub fn set_terrain(&mut self, t: Terrain, count: i8) -> bool {
        todo!("P2-E: core/battle.py:1594 ({t:?} {count})")
    }
    /// `activate_global_field` (`:1610`)。
    pub fn activate_global_field(&mut self, g: GlobalField, count: i8) -> bool {
        todo!("P2-E: core/battle.py:1610 ({g:?} {count})")
    }
    /// `activate_side_field(player, name, count)` (`:1630`)。
    pub fn activate_side_field(&mut self, seat: u8, s: SideField, count: i8) -> bool {
        todo!("P2-E: core/battle.py:1630 ({seat} {s:?} {count})")
    }
}
