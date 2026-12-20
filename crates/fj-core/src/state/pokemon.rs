//! `model/pokemon.py` Pokemon (DESIGN §1.5)。所有: P2-A。
//!
//! 導出プロパティは同名メソッドで移植する。バトル文脈 (イベント発火) が要るものは
//! `Battle` 側 (engine/*) に置き、ここは Pokemon 単体で完結するものだけ。

use arrayvec::ArrayVec;
use fj_data::{Ailment, Item, Move, Nature, Species, Type, Volatile};

use super::effects::{AbilityState, AilmentState, ItemState, LastMove, MoveSlot, VolatileState};
use super::enums::{Gender, HpPolicy, Stat};
use super::memory::{BattleMem, SwitchMem, TurnMem};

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
        todo!("P2-A: model/pokemon.py:59-67 の既定値 ({species:?})")
    }
}

/// `model/pokemon.py:31-138`。
#[derive(Clone, Debug)]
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
    /// `model/pokemon.py:59-138`。
    pub fn new(b: &PokemonBuild) -> Pokemon {
        todo!("P2-A: model/pokemon.py:59 ({b:?})")
    }

    // ---- リセット ------------------------------------------------------
    /// `model/pokemon.py:175`。
    pub fn reset_on_switch_in(&mut self) {
        todo!("P2-A: model/pokemon.py:175")
    }
    /// `model/pokemon.py:179-215`。
    pub fn reset_on_switch_out(&mut self) {
        todo!("P2-A: model/pokemon.py:179")
    }
    /// `model/pokemon.py:216`。
    pub fn reset_turn_state(&mut self) {
        todo!("P2-A: model/pokemon.py:216")
    }

    // ---- 基本値 --------------------------------------------------------
    /// `name` (`:483`): 現フォルムの種族。
    #[inline]
    pub fn name(&self) -> Species {
        self.species
    }
    /// `set_level` (`:509`)。
    pub fn set_level(&mut self, level: u8, policy: HpPolicy) {
        todo!("P2-A: model/pokemon.py:509 ({level} {policy:?})")
    }
    /// `set_nature` (`:531`)。
    pub fn set_nature(&mut self, nature: Nature, policy: HpPolicy) {
        todo!("P2-A: model/pokemon.py:531 ({nature:?} {policy:?})")
    }
    /// `set_base` (`:793`)。
    pub fn set_base(&mut self, base: [u16; 6], policy: HpPolicy) {
        todo!("P2-A: model/pokemon.py:793 ({base:?} {policy:?})")
    }
    /// `set_ivs` (`:817`)。
    pub fn set_ivs(&mut self, ivs: [u8; 6], policy: HpPolicy) {
        todo!("P2-A: model/pokemon.py:817 ({ivs:?} {policy:?})")
    }
    /// `set_evs` (`:850`)。
    pub fn set_evs(&mut self, evs: [u8; 6], policy: HpPolicy) {
        todo!("P2-A: model/pokemon.py:850 ({evs:?} {policy:?})")
    }
    /// `set_evs_at` (`:1047`)。
    pub fn set_evs_at(&mut self, idx: usize, value: u8, policy: HpPolicy) {
        todo!("P2-A: model/pokemon.py:1047 ({idx} {value} {policy:?})")
    }
    /// `set_stats` (`:883`)。
    pub fn set_stats(&mut self, stats: &[(Stat, u16)], policy: HpPolicy) {
        todo!("P2-A: model/pokemon.py:883 ({stats:?} {policy:?})")
    }
    /// `set_stat` (`:1026`)。
    pub fn set_stat(&mut self, idx: usize, value: u16, policy: HpPolicy) {
        todo!("P2-A: model/pokemon.py:1026 ({idx} {value} {policy:?})")
    }
    /// `get_raw_stat` (`:898`)。
    pub fn get_raw_stat(&self, idx: usize) -> u16 {
        self.stats[idx]
    }
    /// `set_raw_stat` (`:906`)。
    pub fn set_raw_stat(&mut self, idx: usize, value: u16) {
        todo!("P2-A: model/pokemon.py:906 ({idx} {value})")
    }
    /// `update_stats` (`:1009`)。
    pub fn update_stats(&mut self, policy: HpPolicy) {
        todo!("P2-A: model/pokemon.py:1009 ({policy:?})")
    }
    /// `max_hp` (`:937`)。
    #[inline]
    pub fn max_hp(&self) -> u16 {
        self.stats[0]
    }
    /// `hp_fraction` (`:946`)。
    pub fn hp_fraction(&self) -> f64 {
        todo!("P2-A: model/pokemon.py:946")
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
        todo!("P2-A: model/pokemon.py:1061 ({v})")
    }
    /// `modify_stat` (`:1081`): ±6 クランプ後の実変化量を返す。
    pub fn modify_stat(&mut self, stat: Stat, v: i8) -> i8 {
        todo!("P2-A: model/pokemon.py:1081 ({stat:?} {v})")
    }
    /// `rank_modifier` (`:924`): `(2+v)/2` or `2/(2-v)` (f64)。
    pub fn rank_modifier(&self, stat: Stat) -> f64 {
        todo!("P2-A: model/pokemon.py:924 ({stat:?})")
    }
    /// `critical_rank` (`:1101`): volatile きゅうしょアップ の count。
    pub fn critical_rank(&self) -> i32 {
        todo!("P2-A: model/pokemon.py:1101")
    }
    /// `critical_rank` setter (`:1115`)。
    pub fn set_critical_rank(&mut self, value: i32) {
        todo!("P2-A: model/pokemon.py:1115 ({value})")
    }

    // ---- タイプ・体重 ----------------------------------------------------
    /// `base_types` (`:568`)。
    pub fn base_types(&self) -> TypeList {
        todo!("P2-A: model/pokemon.py:568")
    }
    /// `types_before_tera` (`:592`)。上書き優先 move_override > ability_override > volatile_override > base。
    pub fn types_before_tera(&self) -> TypeList {
        todo!("P2-A: model/pokemon.py:592")
    }
    /// `types` (`:621`)。
    pub fn types(&self) -> TypeList {
        todo!("P2-A: model/pokemon.py:621")
    }
    /// `has_type` (`:644`)。
    pub fn has_type(&self, t: Type) -> bool {
        todo!("P2-A: model/pokemon.py:644 ({t:?})")
    }
    /// `weight` (`:545`): `int(w*0.5*10)/10` 等を f64 で同順に。
    pub fn weight(&self) -> f64 {
        todo!("P2-A: model/pokemon.py:545")
    }

    // ---- フォルム・テラ・メガ ---------------------------------------------
    /// `set_form` (`:706`)。
    pub fn set_form(&mut self, species: Species, policy: HpPolicy) {
        todo!("P2-A: model/pokemon.py:706 ({species:?} {policy:?})")
    }
    /// `active_tera_type` (`:732`): テラ中ならテラタイプ、それ以外 None。
    pub fn active_tera_type(&self) -> Option<Type> {
        todo!("P2-A: model/pokemon.py:732")
    }
    /// `:740`。
    pub fn can_terastallize(&self) -> bool {
        todo!("P2-A: model/pokemon.py:740")
    }
    /// `:748`。
    pub fn terastallize(&mut self) {
        todo!("P2-A: model/pokemon.py:748")
    }
    /// `:759`。
    pub fn megaevolved(&self) -> bool {
        todo!("P2-A: model/pokemon.py:759")
    }
    /// `:763`。
    pub fn can_megaevolve(&self) -> bool {
        todo!("P2-A: model/pokemon.py:763")
    }
    /// `:770` (set_form + 既定特性。ハンドラ付替えは呼び出し側)。
    pub fn megaevolve(&mut self) {
        todo!("P2-A: model/pokemon.py:770")
    }
    /// `paradox_boost_active` (`:955`)。
    pub fn paradox_boost_active(&self) -> bool {
        todo!("P2-A: model/pokemon.py:955")
    }

    // ---- 技 ------------------------------------------------------------
    /// `set_moves` (`:1137`)。
    pub fn set_moves(&mut self, moves: &[Move]) {
        todo!("P2-A: model/pokemon.py:1137 ({moves:?})")
    }
    /// `find_move` / `get_move` (`:1145-1180`): スロット添字。
    pub fn find_move(&self, m: Move) -> Option<u8> {
        self.moves.iter().position(|s| s.id == m).map(|i| i as u8)
    }
    /// `has_move` (`:1181`)。
    pub fn has_move(&self, m: Move) -> bool {
        todo!("P2-A: model/pokemon.py:1181 ({m:?})")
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
        todo!("P2-A: model/pokemon.py:1305")
    }

    // ---- 効果 ----------------------------------------------------------
    /// `has_item(name, consider_enabled)` (`:1194-1208`)。name=None は「何か持っているか」。
    pub fn has_item(&self, name: Option<Item>, consider_enabled: bool) -> bool {
        todo!("P2-A: model/pokemon.py:1194 ({name:?} {consider_enabled})")
    }
    /// `has_ailment(*names)` (`:1212`)。
    pub fn has_ailment(&self, names: &[Ailment]) -> bool {
        todo!("P2-A: model/pokemon.py:1212 ({names:?})")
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
        todo!("P2-A: model/pokemon.py:1224")
    }
    /// `sub_hp` setter (`:1238`)。
    pub fn set_sub_hp(&mut self, value: u16) {
        todo!("P2-A: model/pokemon.py:1238 ({value})")
    }
}
