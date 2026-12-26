//! `model/pokemon.py` Pokemon (DESIGN §1.5)。所有: P2-A。
//!
//! 導出プロパティは同名メソッドで移植する。バトル文脈 (イベント発火) が要るものは
//! `Battle` 側 (engine/*) に置き、ここは Pokemon 単体で完結するものだけ。

use arrayvec::ArrayVec;
use fj_data::{Ailment, Item, Move, Nature, Species, Type, Volatile};

use super::effects::{
    AbilityState, AilmentState, ItemState, LastMove, MoveSlot, VolatileInit, VolatileState,
};
use super::enums::{Gender, HpPolicy, Stat};
use super::memory::{BattleMem, SwitchMem, TurnMem};

/// `int(w*0.5*10)/10` (ライトメタル・かるいし)。
#[inline]
fn half_weight(w: f64) -> f64 {
    ((w * 0.5 * 10.0) as i64) as f64 / 10.0
}

/// `types()` の戻り値 (基本 2 + added 3 まで)。
pub type TypeList = ArrayVec<Type, 6>;

/// 構築引数 (`Pokemon.__init__` `model/pokemon.py:59-67` + `set_evs/set_ivs`)。
#[derive(Clone, Debug)]
pub struct PokemonBuild {
    pub species: Species,
    pub gender: Gender,
    /// 既定 まじめ。
    pub nature: Nature,
    /// 既定 50。
    pub level: u8,
    pub ability: fj_data::Ability,
    pub item: Item,
    /// 空なら jpoke と同じく `["はねる"]`。
    pub moves: ArrayVec<Move, 4>,
    /// None なら `base_types[0]`。
    pub tera_type: Option<Type>,
    /// 既定 31。
    pub ivs: [u8; 6],
    /// Champions 形式 0..32。既定 0。
    pub evs: [u8; 6],
}

impl PokemonBuild {
    /// jpoke の既定値で埋める。
    pub fn new(species: Species) -> Self {
        PokemonBuild {
            species,
            gender: Gender::None,
            nature: Nature::Serious,
            level: 50,
            ability: fj_data::Ability::None,
            item: Item::None,
            moves: ArrayVec::new(),
            tera_type: None,
            ivs: [31; 6],
            evs: [0; 6],
        }
    }
}

/// `model/pokemon.py:31-138`。
#[derive(Debug, Hash)] // Clone は state/pod.rs (ビット複製)
pub struct Pokemon {
    /// `self.data` (フォルム変更・メガで変わる)。
    pub species: Species,
    /// `_base` (個体ごと, set_base 可)。
    pub base: [u16; 6],
    pub gender: Gender,
    pub nature: Nature,
    pub level: u8,
    pub ivs: [u8; 6],
    /// Champions 形式 0..32。
    pub evs: [u8; 6],
    /// `_stats` (へんしん/パワートリックで set_raw_stat される)。
    pub stats: [u16; 6],
    pub tera_type: Type,
    pub is_terastallized: bool,
    pub ability: AbilityState,
    /// `base_ability` (jpoke は名前文字列)。
    pub base_ability: fj_data::Ability,
    pub item: ItemState,
    pub moves: ArrayVec<MoveSlot, 4>,
    pub revealed: bool,
    pub hp: u16,
    pub ailment: AilmentState,
    /// dict 挿入順を保持 (remove_all の順・ハンドラ登録順に影響)。
    pub volatiles: ArrayVec<VolatileState, 12>,
    /// Stat 順。hp 含む 8 要素 (`utils/constants.py:6`)。
    pub boosts: [i8; 8],
    pub last_move: Option<LastMove>,
    /// `selected_move_name`。
    pub selected_move: Option<Move>,
    /// `pp_consumed_move_name`。
    pub pp_consumed_move: Option<Move>,
    pub mem_turn: TurnMem,
    pub mem_switch: SwitchMem,
    pub mem_battle: BattleMem,
}

impl Pokemon {
    /// jpoke `Pokemon.count_hit`: 攻撃技を 1 回受けたことを数える (`hits_taken` と `times_hit`)。
    #[inline]
    pub fn count_hit(&mut self) {
        self.mem_turn.hits_taken = self.mem_turn.hits_taken.saturating_add(1);
        self.mem_switch.times_hit = self.mem_switch.times_hit.saturating_add(1);
    }
    /// `model/pokemon.py:59-138`。
    pub fn new(b: &PokemonBuild) -> Pokemon {
        let data = b.species.data();
        let mut base = [0u16; 6];
        for (d, s) in base.iter_mut().zip(data.base) {
            *d = s as u16;
        }
        // `tera_type or self.base_types[0]` ("" は偽)。
        let tera_type = match b.tera_type {
            Some(t) if t != Type::None => t,
            _ => data.types[0],
        };
        let mut mon = Pokemon {
            species: b.species,
            base,
            gender: b.gender,
            nature: b.nature,
            level: b.level,
            ivs: b.ivs,
            evs: b.evs,
            stats: [100; 6],
            tera_type,
            is_terastallized: false,
            ability: AbilityState::new(b.ability),
            base_ability: b.ability,
            item: ItemState::new(b.item),
            moves: ArrayVec::new(),
            revealed: false,
            hp: 0,
            ailment: AilmentState::new(Ailment::None, None),
            volatiles: ArrayVec::new(),
            boosts: [0; 8],
            last_move: None,
            selected_move: None,
            pp_consumed_move: None,
            mem_turn: TurnMem::default(),
            mem_switch: SwitchMem::default(),
            mem_battle: BattleMem::default(),
        };
        if b.moves.is_empty() {
            mon.set_moves(&[Move::Splash]);
        } else {
            mon.set_moves(&b.moves);
        }
        // jpoke は ivs=31/evs=0 で計算 → hp=max_hp → set_ivs/set_evs (keep_absolute) で満タン追従。
        mon.recalc_stats();
        mon.hp = mon.max_hp();
        mon
    }

    // ---- リセット ------------------------------------------------------
    /// `model/pokemon.py:175`。
    pub fn reset_on_switch_in(&mut self) {
        self.revealed = true;
        self.mem_switch = SwitchMem::default();
    }
    /// `model/pokemon.py:179-215`。
    pub fn reset_on_switch_out(&mut self) {
        if let Some(moves) = self.mem_switch.pre_transform_moves.take() {
            self.moves = moves;
            if let Some(g) = self.mem_switch.pre_transform_gender {
                self.gender = g;
            }
        }
        self.mem_switch = SwitchMem::default();
        self.boosts = [0; 8];
        self.update_stats(HpPolicy::KeepAbsolute);
        self.last_move = None;
        self.selected_move = None;
        self.pp_consumed_move = None;
        self.ability.activated_since_switch_in = false;
        if self.ability.id != self.base_ability {
            self.ability = AbilityState::new(self.base_ability);
            // 観測で本来の特性が隠蔽されている (base_ability が空) 場合は未公開。
            if self.base_ability == fj_data::Ability::None {
                self.ability.revealed = false;
            }
        } else {
            self.ability.reset_on_switch_out();
        }
        self.item.reset_on_switch_out();
        self.ailment.reset_on_switch_out();
    }
    /// `model/pokemon.py:216`。
    pub fn reset_turn_state(&mut self) {
        self.mem_turn = TurnMem::default();
    }

    // ---- 基本値 --------------------------------------------------------
    /// `name` (`:483`): 現フォルムの種族。
    #[inline]
    pub fn name(&self) -> Species {
        self.species
    }
    /// `set_level` (`:509`)。
    pub fn set_level(&mut self, level: u8, policy: HpPolicy) {
        self.level = level;
        self.update_stats(policy);
    }
    /// `set_nature` (`:531`)。
    pub fn set_nature(&mut self, nature: Nature, policy: HpPolicy) {
        self.nature = nature;
        self.update_stats(policy);
    }
    /// `set_base` (`:793`)。
    pub fn set_base(&mut self, base: [u16; 6], policy: HpPolicy) {
        self.base = base;
        self.update_stats(policy);
    }
    /// `set_ivs` (`:817`)。
    pub fn set_ivs(&mut self, ivs: [u8; 6], policy: HpPolicy) {
        self.ivs = ivs;
        self.update_stats(policy);
    }
    /// `set_evs` (`:850`)。
    pub fn set_evs(&mut self, evs: [u8; 6], policy: HpPolicy) {
        self.evs = evs;
        self.update_stats(policy);
    }
    /// `set_evs_at` (`:1047`)。
    pub fn set_evs_at(&mut self, idx: usize, value: u8, policy: HpPolicy) {
        self.evs[idx] = value;
        self.update_stats(policy);
    }
    /// `set_stats` (`:883`)。
    pub fn set_stats(&mut self, stats: &[(Stat, u16)], policy: HpPolicy) {
        for &(stat, value) in stats {
            self.set_stat_from_value(stat.idx(), value);
        }
        self.update_stats(policy);
    }
    /// `set_stat` (`:1026`)。該当する努力値が無ければ何もしない (jpoke は False を返す)。
    pub fn set_stat(&mut self, idx: usize, value: u16, policy: HpPolicy) {
        let old_max_hp = self.max_hp();
        let old_hp = self.hp;
        let ok = self.set_stat_from_value(idx, value);
        if ok && idx == 0 {
            self.apply_hp_policy(old_max_hp, old_hp, policy);
        }
    }
    /// `get_raw_stat` (`:898`)。
    pub fn get_raw_stat(&self, idx: usize) -> u16 {
        self.stats[idx]
    }
    /// `set_raw_stat` (`:906`)。
    pub fn set_raw_stat(&mut self, idx: usize, value: u16) {
        self.stats[idx] = value;
    }
    /// `update_stats` (`:1009`)。
    pub fn update_stats(&mut self, policy: HpPolicy) {
        let old_max_hp = self.max_hp();
        let old_hp = self.hp;
        self.recalc_stats();
        self.apply_hp_policy(old_max_hp, old_hp, policy);
    }
    /// `max_hp` (`:937`)。
    #[inline]
    pub fn max_hp(&self) -> u16 {
        self.stats[0]
    }
    /// `hp_fraction` (`:946`)。
    pub fn hp_fraction(&self) -> f64 {
        self.hp as f64 / self.max_hp() as f64
    }
    #[inline]
    pub fn fainted(&self) -> bool {
        self.hp == 0
    }
    #[inline]
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
    /// `_modify_hp_raw` (`:1061`): クランプ後の実変化量を返す。
    pub fn modify_hp_raw(&mut self, v: i32) -> i32 {
        let before = self.hp as i32;
        let after = (before + v).clamp(0, self.max_hp() as i32);
        self.hp = after as u16;
        after - before
    }
    /// `modify_stat` (`:1081`): ±6 クランプ後の実変化量を返す。
    pub fn modify_stat(&mut self, stat: Stat, v: i8) -> i8 {
        let old = self.boosts[stat.idx()];
        let new = crate::py::clamp_stats(old as i32 + v as i32) as i8;
        self.boosts[stat.idx()] = new;
        new - old
    }
    /// `rank_modifier` (`:924`): `(2+v)/2` or `2/(2-v)` (f64)。
    pub fn rank_modifier(&self, stat: Stat) -> f64 {
        let v = self.boosts[stat.idx()] as f64;
        if v >= 0.0 {
            (2.0 + v) / 2.0
        } else {
            2.0 / (2.0 - v)
        }
    }
    /// `critical_rank` (`:1101`): volatile きゅうしょアップ の count。
    pub fn critical_rank(&self) -> i32 {
        self.get_volatile(Volatile::CritUp)
            .map_or(0, |v| v.count.unwrap_or(0) as i32)
    }
    /// `critical_rank` setter (`:1115`)。
    pub fn set_critical_rank(&mut self, value: i32) {
        if value <= 0 {
            self.remove_volatile_raw(Volatile::CritUp);
        } else {
            let v = self.get_or_insert_volatile_raw(Volatile::CritUp);
            v.count = Some(value as i16);
        }
    }

    // ---- タイプ・体重 ----------------------------------------------------
    /// `base_types` (`:568`)。
    pub fn base_types(&self) -> TypeList {
        self.species.data().types.iter().copied().collect()
    }
    /// `types_before_tera` (`:592`)。上書き優先 move_override > ability_override > volatile_override > base。
    pub fn types_before_tera(&self) -> TypeList {
        let mut base: TypeList = if let Some(t) = &self.mem_switch.move_override_types {
            t.iter().copied().collect()
        } else if let Some(t) = self.mem_switch.ability_override_type {
            std::iter::once(t).collect()
        } else if let Some(t) = self.mem_switch.volatile_override_type {
            std::iter::once(t).collect()
        } else {
            self.transform_or_base_types()
        };
        self.append_added_types(&mut base);
        let removed = &self.mem_switch.removed_types;
        if !removed.is_empty() {
            base.retain(|t| !removed.contains(t));
        }
        base
    }
    /// jpoke `Battle.get_type_override`: 一時的に変わっているタイプ全体。変化していなければ None。
    pub fn type_override(&self) -> Option<TypeList> {
        let m = &self.mem_switch;
        let changed = m.move_override_types.is_some()
            || m.ability_override_type.is_some()
            || m.volatile_override_type.is_some()
            || !m.added_types.is_empty()
            || !m.removed_types.is_empty();
        changed.then(|| self.types_before_tera())
    }
    /// jpoke `Battle.set_type_override`: いまのタイプ (追加タイプを含む全体) をそのまま入れる。None は元に戻す。
    /// 場に出ているか・タイプの妥当性の検査は呼び出し側。
    pub fn set_type_override(&mut self, types: Option<TypeList>) {
        self.mem_switch.clear_type_changes();
        self.mem_switch.move_override_types = types;
    }
    /// `types` (`:621`)。
    pub fn types(&self) -> TypeList {
        let Some(tera) = self.active_tera_type() else {
            return self.types_before_tera();
        };
        let mut base: TypeList = if tera == Type::Stellar {
            self.transform_or_base_types()
        } else {
            std::iter::once(tera).collect()
        };
        // テラスタル中は removed_types を無視する。
        self.append_added_types(&mut base);
        base
    }
    /// `has_type` (`:644`)。
    pub fn has_type(&self, t: Type) -> bool {
        self.types().contains(&t)
    }
    /// `weight` (`:545`): `int(w*0.5*10)/10` 等を f64 で同順に。
    pub fn weight(&self) -> f64 {
        let mut w = self
            .mem_switch
            .transform_weight
            .unwrap_or(self.species.data().weight);
        match self.ability.name() {
            fj_data::Ability::LightMetal => w = half_weight(w),
            fj_data::Ability::HeavyMetal => w *= 2.0,
            _ => {}
        }
        if self.has_item(Some(Item::FloatStone), true) {
            w = half_weight(w);
        }
        // Python max(w, 0.1): 等しければ w。
        if w >= 0.1 {
            w
        } else {
            0.1
        }
    }

    // ---- フォルム・テラ・メガ ---------------------------------------------
    /// `set_form` (`:706`)。
    pub fn set_form(&mut self, species: Species, policy: HpPolicy) {
        self.set_form_ex(species, policy, false);
    }
    /// `active_tera_type` (`:732`): テラ中ならテラタイプ、それ以外 None。
    pub fn active_tera_type(&self) -> Option<Type> {
        if self.is_terastallized && self.tera_type != Type::None {
            Some(self.tera_type)
        } else {
            None
        }
    }
    /// `:740`。
    pub fn can_terastallize(&self) -> bool {
        !self.is_terastallized && self.tera_type != Type::None
    }
    /// `:748`。
    pub fn terastallize(&mut self) {
        self.is_terastallized = true;
    }
    /// `:759`。
    pub fn megaevolved(&self) -> bool {
        fj_data::mega::is_mega(self.species)
    }
    /// `:763`。
    pub fn can_megaevolve(&self) -> bool {
        fj_data::mega::stone_forms(self.item.name())
            .iter()
            .any(|&(before, _)| before == self.species)
    }
    /// `:770` (set_form + 既定特性。ハンドラ付替えは呼び出し側)。
    pub fn megaevolve(&mut self) {
        let mega = fj_data::mega::stone_forms(self.item.name())
            .iter()
            .find(|&&(before, _)| before == self.species)
            .map(|&(_, after)| after)
            .expect("megaevolve(): メガシンカできない (jpoke KeyError)");
        self.set_form_ex(mega, HpPolicy::KeepAbsolute, true);
    }
    /// `paradox_boost_active` (`:955`)。
    pub fn paradox_boost_active(&self) -> bool {
        self.mem_switch.paradox_boost_stat.is_some()
    }

    // ---- 技 ------------------------------------------------------------
    /// `set_moves` (`:1137`)。
    pub fn set_moves(&mut self, moves: &[Move]) {
        self.moves = moves.iter().map(|&m| MoveSlot::new(m)).collect();
    }
    /// `get_move` (`:1145`): 現在の技リストのスロット添字。
    pub fn find_move(&self, m: Move) -> Option<u8> {
        self.moves.iter().position(|s| s.id == m).map(|i| i as u8)
    }
    /// `find_move` (`:1159`): 現在の技リストに無ければ、へんしん前の技リスト (`pre_transform_moves`) から探す
    /// (PP 消費後にへんしんした場合に消費した技を引くため)。戻り値は (添字, へんしん前のリストか)。
    pub fn find_move_slot(&self, m: Move) -> Option<(u8, bool)> {
        if let Some(i) = self.find_move(m) {
            return Some((i, false));
        }
        self.mem_switch
            .pre_transform_moves
            .as_ref()?
            .iter()
            .position(|s| s.id == m)
            .map(|i| (i as u8, true))
    }
    /// `find_move_slot` の結果が指すスロット。
    pub fn move_slot(&self, (i, pre): (u8, bool)) -> &MoveSlot {
        if pre {
            &self.mem_switch.pre_transform_moves.as_ref().unwrap()[i as usize]
        } else {
            &self.moves[i as usize]
        }
    }
    pub fn move_slot_mut(&mut self, (i, pre): (u8, bool)) -> &mut MoveSlot {
        if pre {
            &mut self.mem_switch.pre_transform_moves.as_mut().unwrap()[i as usize]
        } else {
            &mut self.moves[i as usize]
        }
    }
    /// `has_move` (`:1181`)。
    pub fn has_move(&self, m: Move) -> bool {
        self.moves.iter().any(|s| s.id == m)
    }
    /// `last_move_name` (`:476`)。
    pub fn last_move_name(&self) -> Option<Move> {
        self.last_move.map(|m| m.id)
    }
    /// `learnset` / `can_learn` (`:656-686`)。
    pub fn can_learn(&self, m: Move) -> bool {
        self.species.data().can_learn(m)
    }
    /// `first_turn` (`:1305`)。
    pub fn first_turn(&self) -> bool {
        !self.mem_switch.acted
    }

    // ---- 効果 ----------------------------------------------------------
    /// `has_item(name, consider_enabled)` (`:1194-1208`)。name=None は「何か持っているか」。
    pub fn has_item(&self, name: Option<Item>, consider_enabled: bool) -> bool {
        let item = if consider_enabled {
            self.item.name()
        } else {
            self.item.id
        };
        match name {
            None => item != Item::None,
            Some(n) => item == n,
        }
    }
    /// `has_ailment(*names)` (`:1212`)。
    pub fn has_ailment(&self, names: &[Ailment]) -> bool {
        names.contains(&self.ailment.name())
    }
    /// `has_volatile` (`:1258`)。
    pub fn has_volatile(&self, v: Volatile) -> bool {
        self.volatiles.iter().any(|x| x.id == v)
    }
    /// `get_volatile` (`:1269`)。
    pub fn get_volatile(&self, v: Volatile) -> Option<&VolatileState> {
        self.volatiles.iter().find(|x| x.id == v)
    }
    pub fn get_volatile_mut(&mut self, v: Volatile) -> Option<&mut VolatileState> {
        self.volatiles.iter_mut().find(|x| x.id == v)
    }
    /// `sub_hp` getter (`:1224`): みがわり の hp。
    pub fn sub_hp(&self) -> u16 {
        self.get_volatile(Volatile::Substitute).map_or(0, |v| v.hp)
    }
    /// `sub_hp` setter (`:1238`)。
    pub fn set_sub_hp(&mut self, value: u16) {
        if value == 0 {
            self.remove_volatile_raw(Volatile::Substitute);
        } else {
            let v = self.get_or_insert_volatile_raw(Volatile::Substitute);
            v.hp = value;
        }
    }

    // ---- 非公開ヘルパ ----------------------------------------------------
    /// `_recalc_stats` (`:960`)。
    fn recalc_stats(&mut self) {
        use fj_data::stats::{calc_hp, calc_stat, chmp_to_legacy_effort};
        let lv = self.level as u32;
        self.stats[0] = calc_hp(
            lv,
            self.base[0] as u32,
            self.ivs[0] as u32,
            chmp_to_legacy_effort(self.evs[0] as u32),
        ) as u16;
        let nc = self.nature.modifier();
        for i in 1..6 {
            self.stats[i] = calc_stat(
                lv,
                self.base[i] as u32,
                self.ivs[i] as u32,
                chmp_to_legacy_effort(self.evs[i] as u32),
                nc[i],
            ) as u16;
        }
    }

    /// `_set_stat_from_value` (`:974`)。
    fn set_stat_from_value(&mut self, idx: usize, value: u16) -> bool {
        use fj_data::stats::{calc_hp, calc_stat, chmp_to_legacy_effort};
        let nc = self.nature.modifier();
        let lv = self.level as u32;
        for chmp in 0..33u32 {
            let eff = chmp_to_legacy_effort(chmp);
            let v = if idx == 0 {
                calc_hp(lv, self.base[0] as u32, self.ivs[0] as u32, eff)
            } else {
                calc_stat(
                    lv,
                    self.base[idx] as u32,
                    self.ivs[idx] as u32,
                    eff,
                    nc[idx],
                )
            };
            if v == value as u32 {
                self.evs[idx] = chmp as u8;
                self.stats[idx] = value;
                return true;
            }
        }
        false
    }

    /// `_apply_hp_policy` (`:950`)。
    fn apply_hp_policy(&mut self, old_max_hp: u16, old_hp: u16, policy: HpPolicy) {
        let max = self.max_hp() as i64;
        let hp = match policy {
            HpPolicy::Reset => max,
            HpPolicy::KeepRatio => {
                let ratio = if old_max_hp != 0 {
                    old_hp as f64 / old_max_hp as f64
                } else {
                    0.0
                };
                crate::py::round_half_even(max as f64 * ratio).clamp(0, max)
            }
            HpPolicy::KeepAbsolute => {
                let damage = old_max_hp as i64 - old_hp as i64;
                (max - damage).clamp(0, max)
            }
        };
        self.hp = hp as u16;
    }

    /// `set_form(name, hp_policy, set_default_ability)` (`:706`)。変化したら true。
    pub(crate) fn set_form_ex(
        &mut self,
        species: Species,
        policy: HpPolicy,
        set_default_ability: bool,
    ) -> bool {
        if self.species == species {
            return false;
        }
        self.species = species;
        let data = species.data();
        for (d, s) in self.base.iter_mut().zip(data.base) {
            *d = s as u16;
        }
        self.update_stats(policy);
        // 姿が変わると、変わっていたタイプは新しい姿のものになる。
        self.mem_switch.clear_type_changes();
        if set_default_ability {
            self.ability = AbilityState::new(data.abilities[0]);
            self.base_ability = self.ability.id;
        }
        true
    }

    /// へんしん中ならコピー元タイプ、それ以外は種族タイプ。
    fn transform_or_base_types(&self) -> TypeList {
        match &self.mem_switch.transform_types {
            Some(t) => t.iter().copied().collect(),
            None => self.base_types(),
        }
    }

    /// `_append_added_types` (`:575`)。
    fn append_added_types(&self, base: &mut TypeList) {
        let n = base.len();
        for &t in &self.mem_switch.added_types {
            if !base[..n].contains(&t) {
                base.push(t);
            }
        }
    }

    /// `del self.volatiles[name]` (挿入順を保つ)。
    fn remove_volatile_raw(&mut self, v: Volatile) {
        if let Some(i) = self.volatiles.iter().position(|x| x.id == v) {
            self.volatiles.remove(i);
        }
    }

    /// 無ければ `Volatile(name, count=0)` を末尾に追加して返す。
    fn get_or_insert_volatile_raw(&mut self, v: Volatile) -> &mut VolatileState {
        let i = match self.volatiles.iter().position(|x| x.id == v) {
            Some(i) => i,
            None => {
                let init = VolatileInit {
                    count: Some(0),
                    ..VolatileInit::default()
                };
                self.volatiles.push(VolatileState::new(v, &init));
                self.volatiles.len() - 1
            }
        };
        &mut self.volatiles[i]
    }
}

#[cfg(test)]
#[path = "state_golden.rs"]
#[allow(clippy::type_complexity)]
mod state_golden;
#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
