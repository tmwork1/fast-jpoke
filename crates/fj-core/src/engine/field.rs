//! 場の操作 (DESIGN §3.6, `core/field_manager.py`, `core/battle.py:797-866, 1573-1661`)。所有: P2-E。
//! 状態型は `state/field.rs`。活性化時は owner ごとに登録 (天候/地形/全体は Seat(0),Seat(1)、サイドは Seat(owner))。
//!
//! 統合 `Field` id ↔ スロット: 天候 `f as usize` (0 = なし)、地形 `f-7` (なしは 0)、全体 `f-12`、サイド `f-17`。
//! `Field::None` は排他場の「なし」スロット (天候 slot 0; 常に count 0)。

use arrayvec::ArrayVec;
use fj_data::{Event, EventKind, Field, FieldKind, GlobalField, SideField, Terrain, Weather};

use crate::event::{ev, EffectRef, EventCtx};
use crate::log::{LogCode, LogSrc, Payload, ReasonStr};
use crate::state::{Battle, FieldSlot, MonRef, Subject};

/// 排他場の種別 (`ExclusiveFieldManager` の 2 インスタンス)。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Excl {
    Weather,
    Terrain,
}

const TERRAIN_BASE: u16 = Field::ElectricTerrain as u16 - 1;
const GLOBAL_BASE: u16 = Field::Gravity as u16;
const SIDE_BASE: u16 = Field::Reflect as u16;

impl Battle {
    // ---- 内部: スロット参照 ------------------------------------------------
    fn field_slot(&self, f: Field, seat: Option<u8>) -> &FieldSlot {
        let i = f as u16;
        match f.kind() {
            FieldKind::None | FieldKind::Weather => &self.weather.slots[i as usize],
            FieldKind::Terrain => &self.terrain.slots[(i - TERRAIN_BASE) as usize],
            FieldKind::Global => &self.global.slots[(i - GLOBAL_BASE) as usize],
            FieldKind::Side => {
                let s = seat.expect("サイドの場は seat 指定が必要");
                &self.sides[s as usize].slots[(i - SIDE_BASE) as usize]
            }
        }
    }

    fn field_slot_mut(&mut self, f: Field, seat: Option<u8>) -> &mut FieldSlot {
        let i = f as u16;
        match f.kind() {
            FieldKind::None | FieldKind::Weather => &mut self.weather.slots[i as usize],
            FieldKind::Terrain => &mut self.terrain.slots[(i - TERRAIN_BASE) as usize],
            FieldKind::Global => &mut self.global.slots[(i - GLOBAL_BASE) as usize],
            FieldKind::Side => {
                let s = seat.expect("サイドの場は seat 指定が必要");
                &mut self.sides[s as usize].slots[(i - SIDE_BASE) as usize]
            }
        }
    }

    /// `Field.owners`。
    fn field_owners(f: Field, seat: Option<u8>) -> ArrayVec<u8, 2> {
        let mut o = ArrayVec::new();
        if f.kind() == FieldKind::Side {
            o.push(seat.expect("サイドの場は seat 指定が必要"));
        } else {
            o.push(0);
            o.push(1);
        }
        o
    }

    /// `Field.name` (`model/field.py`): count>0 かつ有効なら id、それ以外 なし。
    fn field_name(&self, f: Field, seat: Option<u8>) -> Field {
        let s = self.field_slot(f, seat);
        if s.count != 0 && s.disabled.is_empty() {
            f
        } else {
            Field::None
        }
    }

    fn excl_current(&self, k: Excl) -> Field {
        match k {
            Excl::Weather => self.weather.current.field(),
            Excl::Terrain => self.terrain.current.field(),
        }
    }

    fn excl_set_current(&mut self, k: Excl, f: Field) {
        match k {
            Excl::Weather => {
                self.weather.current = Weather::ALL[f as usize];
                self.weather.change_version += 1;
            }
            Excl::Terrain => {
                let i = if f == Field::None {
                    0
                } else {
                    (f as u16 - TERRAIN_BASE) as usize
                };
                self.terrain.current = Terrain::ALL[i];
                self.terrain.change_version += 1;
            }
        }
    }

    // ---- 参照 ------------------------------------------------------------
    /// `raw_weather` (`core/battle.py:797`)。`Field.name` 相当 (count 0 / 無効なら なし)。
    pub fn raw_weather(&self) -> Weather {
        let f = self.field_name(self.weather.current.field(), None);
        Weather::ALL[f as usize]
    }
    /// `weather` (`:802`): `WeatherManager.active` (`core/field_manager.py:346`, ON_CHECK_WEATHER_ENABLED)。
    pub fn weather(&mut self) -> Weather {
        if self.weather.current != Weather::None {
            let enabled = self.emit_noctx::<ev::OnCheckWeatherEnabled>(true, false);
            if !enabled {
                return Weather::None;
            }
        }
        self.raw_weather()
    }
    /// `weather_for(mon)` (`:806-821`): ON_CHECK_WEATHER_IMMUNE。
    pub fn weather_for(&mut self, mon: MonRef) -> Weather {
        if self.emit::<ev::OnCheckWeatherImmune>(&mut EventCtx::source(mon), false) {
            return Weather::None;
        }
        self.weather()
    }
    /// `terrain` (`:823`)。
    pub fn terrain(&self) -> Terrain {
        let f = self.field_name(self.terrain.current.field(), None);
        if f == Field::None {
            Terrain::None
        } else {
            Terrain::ALL[(f as u16 - TERRAIN_BASE) as usize]
        }
    }
    /// 統合 Field id の count (`BaseFieldManager.get` `core/field_manager.py:71`)。side は seat 指定。
    pub fn field_count(&self, f: Field, seat: Option<u8>) -> i8 {
        self.field_slot(f, seat).count
    }

    // ---- 共通 (BaseFieldManager) ------------------------------------------
    /// `tick_down(name)` (`:82-96`)。
    pub fn tick_down_field(&mut self, f: Field, seat: Option<u8>) {
        let s = self.field_slot_mut(f, seat);
        if !s.is_active() {
            return;
        }
        s.count -= 1;
        if s.count == 0 {
            self.deactivate_field_slot(f, seat);
        }
    }
    /// `_activate_field` (`:98-110`): count 設定 → owner ごと register → FIELD_STARTED → emit_noctx(ON_FIELD_ACTIVATE)。
    pub fn activate_field_slot(&mut self, f: Field, seat: Option<u8>, count: i8) {
        assert!(
            count > 0,
            "フィールドの持続ターン数は1以上でなければなりません。"
        );
        let s = self.field_slot_mut(f, seat);
        s.count = count;
        let enabled = s.disabled.is_empty();
        let owners = Self::field_owners(f, seat);
        for &o in &owners {
            self.register_effect(EffectRef::Field(f), enabled, Subject::Seat(o));
        }
        let name = self.field_name(f, seat);
        self.log(
            LogSrc::Seat(owners[0]),
            LogCode::FieldStarted,
            Payload::Field {
                field: name,
                count: Some(count as i32),
                reason: ReasonStr::Empty,
            },
        );
        self.emit_noctx::<ev::OnFieldActivate>(f, false);
    }
    /// `_deactivate_field` (`:112-122`): count=0 → FIELD_ENDED → emit(ON_FIELD_DEACTIVATE) → unregister。
    pub fn deactivate_field_slot(&mut self, f: Field, seat: Option<u8>) {
        self.field_slot_mut(f, seat).count = 0;
        let owners = Self::field_owners(f, seat);
        self.log(
            LogSrc::Seat(owners[0]),
            LogCode::FieldEnded,
            Payload::Field {
                field: f,
                count: None,
                reason: ReasonStr::Empty,
            },
        );
        self.emit_noctx::<ev::OnFieldDeactivate>(f, false);
        for &o in &owners {
            self.unregister_effect(EffectRef::Field(f), Subject::Seat(o));
        }
    }
    /// `_has_turn_end_tick` (`:124-134`)。
    pub fn field_has_turn_end_tick(&self, f: Field) -> bool {
        f.data()
            .handlers
            .iter()
            .any(|h| h.event == EventKind::Event(Event::OnTurnEnd))
    }

    // ---- 天候・地形 (ExclusiveFieldManager / WeatherManager) ----------------
    /// `ExclusiveFieldManager.apply` (`:183-222`)。
    fn excl_apply(&mut self, k: Excl, name: Field, count: i8, source: Option<MonRef>) -> bool {
        let cur = self.excl_current(k);
        if cur == name {
            return false;
        }
        if self.field_slot(cur, None).is_active() {
            self.deactivate_field_slot(cur, None);
        }
        let mut ctx = EventCtx {
            source,
            ..Default::default()
        };
        let (_, cnt) = self.emit::<ev::OnModifyDuration>(&mut ctx, (name, count as i32));
        assert!(
            cnt > 0,
            "フィールドの持続ターン数は1以上でなければなりません。"
        );
        self.activate_field_slot(name, None, cnt as i8);
        self.excl_set_current(k, name);
        self.emit_noctx::<ev::OnFieldChange>((), false);
        if self.late_field_activation && self.field_has_turn_end_tick(self.excl_current(k)) {
            self.excl_tick_down(k);
        }
        true
    }

    /// `ExclusiveFieldManager.refresh`: 既に有効な効果の残りターンだけを書き換える (イベント・ログなし)。
    fn excl_refresh(&mut self, k: Excl, name: Field, count: i8) -> bool {
        if self.excl_current(k) != name || !self.field_slot(name, None).is_active() {
            return false;
        }
        assert!(
            count > 0,
            "フィールドの持続ターン数は1以上でなければなりません。"
        );
        self.field_slot_mut(name, None).count = count;
        true
    }
    pub fn refresh_weather(&mut self, w: Weather, count: i8) -> bool {
        self.excl_refresh(Excl::Weather, w.field(), count)
    }
    pub fn refresh_terrain(&mut self, t: Terrain, count: i8) -> bool {
        self.excl_refresh(Excl::Terrain, t.field(), count)
    }

    /// `ExclusiveFieldManager.remove` (`:224-236`)。
    fn excl_remove(&mut self, k: Excl) -> bool {
        let cur = self.excl_current(k);
        if !self.field_slot(cur, None).is_active() {
            return false;
        }
        self.deactivate_field_slot(cur, None);
        self.excl_set_current(k, Field::None);
        self.emit_noctx::<ev::OnFieldChange>((), false);
        true
    }

    /// `tick_down_current` (`:238-263`)。
    fn excl_tick_down(&mut self, k: Excl) {
        let cur = self.excl_current(k);
        let s = self.field_slot_mut(cur, None);
        if !s.is_active() {
            return;
        }
        s.count -= 1;
        if s.count == 0 {
            self.deactivate_field_slot(cur, None);
            self.excl_set_current(k, Field::None);
            self.emit_noctx::<ev::OnFieldChange>((), false);
        }
    }

    /// `WeatherManager.apply` (`:354-362`, WEATHER_PRIORITY) → `ExclusiveFieldManager.apply` (`:183-222`)。
    pub fn apply_weather(&mut self, w: Weather, count: i8, source: Option<MonRef>) -> bool {
        if w.priority() >= self.weather.current.priority() {
            return self.excl_apply(Excl::Weather, w.field(), count, source);
        }
        false
    }
    /// `ExclusiveFieldManager.remove` (`:224-236`)。
    pub fn remove_weather(&mut self) -> bool {
        self.excl_remove(Excl::Weather)
    }
    /// `tick_down_current` (`:238-263`)。
    pub fn tick_down_weather(&mut self) {
        self.excl_tick_down(Excl::Weather)
    }
    /// `TerrainManager.apply` (`:183-222`)。
    pub fn apply_terrain(&mut self, t: Terrain, count: i8, source: Option<MonRef>) -> bool {
        self.excl_apply(Excl::Terrain, t.field(), count, source)
    }
    pub fn remove_terrain(&mut self) -> bool {
        self.excl_remove(Excl::Terrain)
    }
    pub fn tick_down_terrain(&mut self) {
        self.excl_tick_down(Excl::Terrain)
    }

    // ---- 全体・サイド (StackableFieldManager / SideFieldManager) ------------
    /// `StackableFieldManager.activate` (`:285-317`)。
    fn stack_activate(&mut self, f: Field, seat: Option<u8>, count: i8) -> bool {
        if !self.field_slot(f, seat).is_active() {
            self.activate_field_slot(f, seat, count);
            if self.late_field_activation && self.field_has_turn_end_tick(f) {
                self.tick_down_field(f, seat);
            }
            return true;
        }
        let max = f.data().max_count as i8;
        let s = self.field_slot_mut(f, seat);
        if max <= 1 || s.count >= max {
            return false;
        }
        s.count += 1;
        let c = s.count;
        let owners = Self::field_owners(f, seat);
        let name = self.field_name(f, seat);
        self.log(
            LogSrc::Seat(owners[0]),
            LogCode::FieldStacked,
            Payload::Field {
                field: name,
                count: Some(c as i32),
                reason: ReasonStr::Empty,
            },
        );
        true
    }

    /// `StackableFieldManager.deactivate` (`:319-333`)。
    fn stack_deactivate(&mut self, f: Field, seat: Option<u8>) -> bool {
        if !self.field_slot(f, seat).is_active() {
            return false;
        }
        self.deactivate_field_slot(f, seat);
        true
    }

    /// `StackableFieldManager.activate` (`:285-317`)。
    pub fn activate_global(&mut self, g: GlobalField, count: i8) -> bool {
        self.stack_activate(g.field(), None, count)
    }
    /// `deactivate` (`:319-333`)。
    pub fn deactivate_global(&mut self, g: GlobalField) -> bool {
        self.stack_deactivate(g.field(), None)
    }
    /// `SideFieldManager.apply` (`:401-433`)。
    pub fn apply_side(
        &mut self,
        seat: u8,
        s: SideField,
        count: i8,
        source: Option<MonRef>,
    ) -> bool {
        let f = s.field();
        if self.field_slot(f, Some(seat)).is_active() {
            return false;
        }
        let mut ctx = EventCtx {
            source,
            ..Default::default()
        };
        let (_, cnt) = self.emit::<ev::OnModifyDuration>(&mut ctx, (f, count as i32));
        assert!(
            cnt > 0,
            "フィールドの持続ターン数は1以上でなければなりません。"
        );
        self.activate_field_slot(f, Some(seat), cnt as i8);
        if self.late_field_activation && self.field_has_turn_end_tick(f) {
            self.tick_down_field(f, Some(seat));
        }
        true
    }
    /// `StackableFieldManager.activate` (サイド版, `:285`)。
    pub fn activate_side(&mut self, seat: u8, s: SideField, count: i8) -> bool {
        self.stack_activate(s.field(), Some(seat), count)
    }
    pub fn deactivate_side(&mut self, seat: u8, s: SideField) -> bool {
        self.stack_deactivate(s.field(), Some(seat))
    }
    /// `swap_fields(other, names)` (`:435-479`, イベント・ログなし)。self = 席 0、other = 席 1。
    /// jpoke は呼び出し側 (コートチェンジ) で self = 攻撃側。登録順を合わせるには `swap_side_fields_from` を使う。
    pub fn swap_side_fields(&mut self, names: &[SideField]) {
        self.swap_side_fields_from(0, names);
    }
    /// `get_side(self_seat).swap_fields(get_side(1-self_seat), names)` (`:435-479`)。
    /// count のみ交換 (heal/damage 等は交換しない)。1 つ以上入れ替われば true。
    pub fn swap_side_fields_from(&mut self, self_seat: u8, names: &[SideField]) -> bool {
        let other = 1 - self_seat;
        let mut changed = false;
        for &n in names {
            let f = n.field();
            let (a, b) = (Some(self_seat), Some(other));
            let act_self = self.field_slot(f, a).is_active();
            let act_other = self.field_slot(f, b).is_active();
            if !act_self && !act_other {
                continue;
            }
            changed = true;
            if act_self {
                self.unregister_effect(EffectRef::Field(f), Subject::Seat(self_seat));
            }
            if act_other {
                self.unregister_effect(EffectRef::Field(f), Subject::Seat(other));
            }
            let ca = self.field_slot(f, a).count;
            let cb = self.field_slot(f, b).count;
            self.field_slot_mut(f, a).count = cb;
            self.field_slot_mut(f, b).count = ca;
            let sa = self.field_slot(f, a);
            if sa.is_active() {
                let en = sa.disabled.is_empty();
                self.register_effect(EffectRef::Field(f), en, Subject::Seat(self_seat));
            }
            let sb = self.field_slot(f, b);
            if sb.is_active() {
                let en = sb.disabled.is_empty();
                self.register_effect(EffectRef::Field(f), en, Subject::Seat(other));
            }
        }
        changed
    }

    // ---- Battle 公開 API (シナリオ構築・bot 盤面同期) ------------------------
    /// `set_weather(name, count=5)` (`core/battle.py:1573`)。
    pub fn set_weather(&mut self, w: Weather, count: i8) -> bool {
        self.apply_weather(w, count, None)
    }
    /// `set_terrain` (`:1594`)。
    pub fn set_terrain(&mut self, t: Terrain, count: i8) -> bool {
        self.apply_terrain(t, count, None)
    }
    /// `activate_global_field` (`:1610`)。
    pub fn activate_global_field(&mut self, g: GlobalField, count: i8) -> bool {
        self.activate_global(g, count)
    }
    /// `activate_side_field(player, name, count)` (`:1630`)。
    pub fn activate_side_field(&mut self, seat: u8, s: SideField, count: i8) -> bool {
        self.activate_side(seat, s, count)
    }

    /// `activate_side_field(player, name, count, amount)`: 遅れて働く効果の量 (ねがいごとの回復量、みらいよち・
    /// はめつのねがいのダメージ) つき。既に有効で失敗したときは変えない。量を持たない効果への指定の拒否は呼び出し側。
    pub fn activate_side_field_amount(
        &mut self,
        seat: u8,
        s: SideField,
        count: i8,
        amount: u16,
    ) -> bool {
        if !self.activate_side(seat, s, count) {
            return false;
        }
        let slot = &mut self.sides[seat as usize].slots[s as usize];
        if s == SideField::Wish {
            slot.heal = amount;
        } else {
            slot.damage = amount;
        }
        true
    }
}

/// P2-E 単体テスト (status/ailment/volatile/item/ability/field)。
/// テスト用 Battle/Pokemon リテラル構築ヘルパ `battle` / `mon` を含む。
#[cfg(test)]
pub(crate) mod tests {
    use arrayvec::ArrayVec;
    use fj_data::{
        Ailment, Field, GlobalField, Item, Nature, SideField, Species, Terrain, Type, Volatile,
        Weather,
    };

    use crate::engine::{AilmentOpts, HpDelta};
    use crate::event::Registry;
    use crate::log::LogSink;
    use crate::state::*;

    pub(crate) fn mon(hp: u16) -> Pokemon {
        Pokemon {
            species: Species::ALL[1],
            base: [100; 6],
            gender: Gender::None,
            nature: Nature::ALL[0],
            level: 50,
            ivs: [31; 6],
            evs: [0; 6],
            stats: [200, 100, 100, 100, 100, 100],
            tera_type: Type::Normal,
            is_terastallized: false,
            ability: AbilityState::default(),
            base_ability: Default::default(),
            item: ItemState::default(),
            moves: ArrayVec::new(),
            revealed: false,
            hp,
            ailment: AilmentState::default(),
            volatiles: ArrayVec::new(),
            boosts: [0; 8],
            last_move: None,
            selected_move: None,
            pp_consumed_move: None,
            mem_turn: Default::default(),
            mem_switch: Default::default(),
            mem_battle: Default::default(),
        }
    }

    fn player(team: ArrayVec<Pokemon, 6>) -> PlayerState {
        PlayerState {
            team,
            selected: [0].into_iter().collect(),
            active: Some(0),
            reserved: ArrayVec::new(),
            last_available: ArrayVec::new(),
            required_command_type: None,
            interrupt: Interrupt::None,
            has_switched: false,
            switched_in_by_faint: false,
            baton_pass: None,
            last_move_succeeded: None,
            ally_fainted_turn: None,
            total_fainted_count: 0,
        }
    }

    /// 1v1 (各席 team[0] が active)。
    pub(crate) fn battle() -> Battle {
        let t = |m: Pokemon| -> ArrayVec<Pokemon, 6> { [m].into_iter().collect() };
        Battle {
            seed: 1,
            reseed_count: 0,
            rng: LazyRandom::Seeded(1),
            decision_rng: LazyRandom::Seeded(2),
            turn: 1,
            phase: Phase::None,
            winner: None,
            n_selected: 1,
            states: [player(t(mon(200))), player(t(mon(200)))],
            weather: WeatherField::new(Weather::None),
            terrain: TerrainField::new(Terrain::None),
            global: Default::default(),
            sides: [Default::default(), Default::default()],
            reg: Registry::default(),
            opt: BattleOption {
                mega_evolution: false,
                terastal: false,
                critical_mode: CriticalMode::Normal,
                damage_roll: DamageRoll::Normal,
                accuracy_fix_threshold: None,
                effect_chance_threshold: None,
                double_battle: false,
                open_sheet: false,
                likely_events: false,
            },
            test: TestOption::default(),
            policies: Default::default(),
            obs_stub: Default::default(),
            obs_estimates: Default::default(),
            late_field_activation: false,
            last_used_move: None,
            round_used_turn: None,
            echoed_voice_power: 40,
            echoed_voice_last_turn: None,
            fusion_bolt_used_turn: None,
            fusion_flare_used_turn: None,
            tc: Default::default(),
            mx: Default::default(),
            dmg: Default::default(),
            switching_out: None,
            computing_speed: 0,
            suppress_berry_consumed: false,
            observer: None,
            from_observation: false,
            use_command_snapshot: false,
            log: LogSink::default(),
            unsupported: false,
            chance: None,
            event_key: None,
        }
    }

    const A: MonRef = MonRef::new(0, 0);

    fn rng_pos(b: &mut Battle) -> f64 {
        b.rng().clone().random()
    }

    #[test]
    fn field_queries_and_slot_mapping() {
        let mut b = battle();
        assert_eq!(b.raw_weather(), Weather::None);
        b.weather.current = Weather::Rain;
        assert_eq!(
            b.raw_weather(),
            Weather::None,
            "count 0 は なし (Field.name)"
        );
        b.weather.slots[Weather::Rain as usize].count = 3;
        assert_eq!(b.raw_weather(), Weather::Rain);
        assert_eq!(b.field_count(Field::Rain, None), 3);

        b.terrain.current = Terrain::PsychicTerrain;
        b.terrain.slots[Terrain::PsychicTerrain as usize].count = 2;
        assert_eq!(b.terrain(), Terrain::PsychicTerrain);
        assert_eq!(b.field_count(Field::PsychicTerrain, None), 2);

        b.global.slots[GlobalField::TrickRoom as usize].count = 4;
        assert_eq!(b.field_count(Field::TrickRoom, None), 4);
        b.sides[1].slots[SideField::Spikes as usize].count = 2;
        assert_eq!(b.field_count(Field::Spikes, Some(1)), 2);
        assert_eq!(b.field_count(Field::Spikes, Some(0)), 0);

        assert!(!b.field_has_turn_end_tick(Field::DesolateLand));
        assert!(!b.field_has_turn_end_tick(Field::Spikes));
        assert!(b.field_has_turn_end_tick(Field::Reflect));
    }

    #[test]
    fn field_noop_paths() {
        let mut b = battle();
        // 非活性の tick / remove / deactivate は何もしない。
        b.tick_down_field(Field::Gravity, None);
        b.tick_down_weather();
        assert!(!b.remove_weather());
        assert!(!b.remove_terrain());
        assert!(!b.deactivate_global(GlobalField::Gravity));
        assert!(!b.deactivate_side(0, SideField::Reflect));
        assert!(!b.swap_side_fields_from(1, &[SideField::Reflect, SideField::Spikes]));
        // 強天候は通常天候で上書きできない (WEATHER_PRIORITY)。
        b.weather.current = Weather::DesolateLand;
        b.weather.slots[Weather::DesolateLand as usize].count = 1;
        assert!(!b.apply_weather(Weather::Sun, 5, None));
        // 同名は偽。
        assert!(!b.apply_weather(Weather::DesolateLand, 1, None));
        // 重ね場: max_count<=1 で活性なら偽 / 上限到達でも偽。
        b.sides[0].slots[SideField::Reflect as usize].count = 5;
        assert!(!b.activate_side(0, SideField::Reflect, 5));
        let max = Field::Spikes.data().max_count as i8;
        assert!(max > 1);
        b.sides[0].slots[SideField::Spikes as usize].count = max;
        assert!(!b.activate_side(0, SideField::Spikes, 1));
        assert!(!b.apply_side(0, SideField::Reflect, 5, None));
    }

    #[test]
    fn hp_zero_is_noop() {
        let mut b = battle();
        assert_eq!(b.modify_hp(A, HpDelta::Value(0), None, HpReason::None), 0);
        assert_eq!(b.modify_hp(A, HpDelta::Ratio(0.0), None, HpReason::None), 0);
        assert_eq!(b.mon(A).hp, 200);
    }

    #[test]
    fn ailment_early_returns_and_sleep_rng() {
        let mut b = battle();
        b.mon_mut(A).ailment.id = Ailment::Poison;
        // 既存あり && !overwrite → 偽。ねむり count=None は判定より前に random() を 1 回消費。
        let next = rng_pos(&mut b);
        assert!(!b.apply_ailment(A, Ailment::Sleep, AilmentOpts::default()));
        assert_ne!(rng_pos(&mut b), next);
        // count 指定なら消費しない。
        let next = rng_pos(&mut b);
        let o = AilmentOpts {
            count: Some(2),
            ..Default::default()
        };
        assert!(!b.apply_ailment(A, Ailment::Sleep, o));
        assert_eq!(rng_pos(&mut b), next);
        // 同名は overwrite でも偽。
        let o = AilmentOpts {
            overwrite: true,
            ..Default::default()
        };
        assert!(!b.apply_ailment(A, Ailment::Poison, o));
        // 瀕死は偽 (RNG も消費しない)。
        b.mon_mut(A).hp = 0;
        let next = rng_pos(&mut b);
        assert!(!b.apply_ailment(A, Ailment::Sleep, AilmentOpts::default()));
        assert_eq!(rng_pos(&mut b), next);
        // なしの remove / tick は何もしない。
        let mut b = battle();
        assert!(!b.remove_ailment(A));
        b.tick_ailment(A);
    }

    #[test]
    fn volatile_early_returns() {
        let mut b = battle();
        b.mon_mut(A).volatiles.push(VolatileState {
            id: Volatile::Confusion,
            revealed: true,
            disabled: Default::default(),
            count: Some(2),
            move_name: None,
            hp: 0,
            bind_damage_ratio: 0.125,
            missed_boosts: [0; 2],
        });
        assert!(!b.set_volatile(A, Volatile::Confusion, None, None));
        assert!(!b.remove_volatile(A, Volatile::Transform, Default::default()));
        assert!(!b.tick_volatile(A, Volatile::Transform));
        assert!(!b.apply_confusion(None, None));
        b.mon_mut(A).hp = 0;
        assert!(!b.set_volatile(A, Volatile::Transform, None, None));
    }

    #[test]
    fn swap_items_none_held() {
        let mut b = battle();
        assert_eq!(b.mon(A).item.name(), Item::None);
        assert!(!b.swap_items(None, false));
    }

    #[test]
    fn secondary_chance_test_override() {
        let mut b = battle();
        b.test.secondary_chance = Some(0.25);
        let mv = ActiveMove {
            id: fj_data::Move::ALL[1],
            ty: Type::Normal,
            category: fj_data::MoveCategory::Physical,
            base_power: Some(40),
            is_forced_continuation: false,
            slot: None,
            temp_pp: 0,
        };
        let ctx = crate::event::AttackCtx::new(A, Some(MonRef::new(1, 0)), mv);
        assert_eq!(
            b.resolve_secondary_chance(&ctx, 0.1, AtkRole::Defender),
            0.25
        );
    }

    // ---- 統合待ち (P2-A/B/D/F の todo!() に到達) ------------------------------

    #[test]
    fn hp_damage_and_faint() {
        let mut b = battle();
        assert_eq!(
            b.modify_hp(A, HpDelta::Ratio(-0.5), None, HpReason::Recoil),
            -100
        );
        assert_eq!(b.mon(A).mem_turn.hits_taken, 1);
        b.faint(A, None, HpReason::None);
        assert!(b.mon(A).fainted());
        assert_eq!(b.state(0).ally_fainted_turn, Some(1));
        assert_eq!(b.state(0).total_fainted_count, 1);
    }

    #[test]
    fn stats_clamp_and_flags() {
        let mut b = battle();
        b.mon_mut(A).boosts[Stat::Atk.idx()] = 5;
        let d = b.modify_stats(
            A,
            &[(Stat::Atk, 2), (Stat::Def, -1), (Stat::Spe, 0)],
            None,
            StatReason::None,
        );
        assert_eq!(d.as_slice(), &[(Stat::Atk, 1), (Stat::Def, -1)]);
        assert!(b.mon(A).mem_turn.stat_lowered && b.mon(A).mem_turn.stat_raised);
    }

    #[test]
    fn ailment_apply_and_tick() {
        let mut b = battle();
        assert!(b.set_ailment(A, Ailment::Sleep, Some(1), None, true));
        assert_eq!(b.mon(A).ailment.id, Ailment::Sleep);
        b.tick_ailment(A);
        assert_eq!(b.mon(A).ailment.id, Ailment::None);
    }

    #[test]
    fn volatile_apply_tick_remove() {
        let mut b = battle();
        assert!(b.set_volatile(A, Volatile::Confusion, Some(1), None));
        assert!(b.tick_volatile(A, Volatile::Confusion));
        assert!(!b.mon(A).has_volatile(Volatile::Confusion));
    }

    #[test]
    fn field_activate_tick_and_stack() {
        let mut b = battle();
        assert!(b.set_weather(Weather::Rain, 2));
        b.tick_down_weather();
        b.tick_down_weather();
        assert_eq!(b.raw_weather(), Weather::None);
        assert_eq!(b.weather.change_version, 2);
        assert!(b.activate_side_field(1, SideField::Spikes, 1));
        assert!(b.activate_side_field(1, SideField::Spikes, 1));
        assert_eq!(b.field_count(Field::Spikes, Some(1)), 2);
        assert!(b.swap_side_fields_from(1, &[SideField::Spikes]));
        assert_eq!(b.field_count(Field::Spikes, Some(0)), 2);
    }

    #[test]
    fn item_gain_remove_track_loss() {
        let mut b = battle();
        assert!(b.gain_item(A, Item::ALL[1]));
        assert!(b.remove_item(A, None, true));
        assert_eq!(b.mon(A).mem_battle.last_lost_item, Item::ALL[1]);
        assert_eq!(b.mon(A).mem_battle.last_lost_item_turn, 1);
    }
}
