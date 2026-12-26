//! `Pokemon.memory` 辞書の構造体化 (DESIGN §1.5 表, `model/pokemon.py:130-138, 175-470`)。所有: P2-A。
//! スコープ単位のクリアは `Default` 代入。

use arrayvec::ArrayVec;
use fj_data::{Item, Move, MoveCategory, Species, Type};

use super::effects::MoveSlot;
use super::enums::{BoostSource, Gender, Stat};

/// `memory["turn"]` (`reset_turn_state` `model/pokemon.py:216` でクリア)。
#[derive(Clone, Copy, Debug, Default, Hash)]
pub struct TurnMem {
    pub stat_lowered: bool,
    pub stat_raised: bool,
    pub sleep_talk_active: bool,
    pub metronome_active: bool,
    pub copycat_active: bool,
    pub hits_taken: u8,
    /// `last_damage_taken` (`:270-295`): (ダメージ, 物理/特殊)。未被弾は (0, None)。
    pub last_damage_taken: (u16, Option<MoveCategory>),
}

/// `memory["switch"]` (登場時・退場時 `:175-215` でクリア)。
#[derive(Debug, Default)] // Clone は state/pod.rs (ビット複製)
pub struct SwitchMem {
    pub failed_or_immobile: bool,
    pub acted: bool,
    /// 集合 (挿入順は意味を持たない)。
    pub pp_consumed_moves: ArrayVec<Move, 8>,
    pub ability_override_type: Option<Type>,
    pub volatile_override_type: Option<Type>,
    /// jpoke `list(defender.types)` (ミラータイプ。追加タイプ込み、最大 6)。
    pub move_override_types: Option<ArrayVec<Type, 6>>,
    pub added_types: ArrayVec<Type, 3>,
    pub removed_types: ArrayVec<Type, 3>,
    /// jpoke `list(target.types)` (追加タイプ込み。base 2 + added 3 で最大 5)。
    pub transform_types: Option<ArrayVec<Type, 6>>,
    pub transform_weight: Option<f64>,
    pub pre_transform_moves: Option<ArrayVec<MoveSlot, 4>>,
    pub pre_transform_gender: Option<Gender>,
    pub paradox_boost_stat: Option<Stat>,
    pub paradox_boost_source: BoostSource,
    /// jpoke `Pokemon.times_hit`: この登場で攻撃技を受けた回数 (ふんどのこぶし)。退場で 0。
    pub times_hit: u8,
}

impl SwitchMem {
    /// jpoke `Pokemon.clear_type_changes`: 一時的なタイプ変化 (上書き・追加・除去) をすべて消す。
    /// へんしんでコピーしたタイプ (`transform_types`) は変えない。
    pub fn clear_type_changes(&mut self) {
        self.ability_override_type = None;
        self.move_override_types = None;
        self.volatile_override_type = None;
        self.added_types.clear();
        self.removed_types.clear();
    }
}

/// `memory["battle"]` (クリアなし)。
#[derive(Clone, Copy, Debug, Hash)]
pub struct BattleMem {
    pub last_lost_item: Item,
    /// 既定 -1。
    pub last_lost_item_turn: i32,
    pub ate_berry: bool,
    /// TypeId のビット集合。
    pub stellar_boosted_types: u32,
    /// `スワームチェンジ_origin_form`。
    pub swarm_change_origin_form: Option<Species>,
}

impl Default for BattleMem {
    fn default() -> Self {
        BattleMem {
            last_lost_item: Item::None,
            last_lost_item_turn: -1,
            ate_berry: false,
            stellar_boosted_types: 0,
            swarm_change_origin_form: None,
        }
    }
}
