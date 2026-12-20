//! fast-jpoke の静的データ (種族/技/特性/道具/タイプ相性/性格/場/ハンドラ宣言)。
//!
//! `generated/` は `tools/codegen/gen.py` が jpoke.data から生成する (手で編集しない)。
//! ID はすべて `#[repr(u16)]` enum で、jpoke の dict 順に 0 から振る。
//! `name()` は jpoke のキー文字列、`from_name()` はその逆引き (ソート済み配列の二分探索)。

/// ID enum 共通の impl。
#[macro_export]
#[doc(hidden)]
macro_rules! id_impl {
    ($t:ident, $n:expr, $names:ident, $all:ident, $by_name:ident) => {
        impl $t {
            pub const COUNT: usize = $n;
            pub const ALL: [$t; $n] = $all;
            /// jpoke のキー文字列。
            #[inline]
            pub const fn name(self) -> &'static str {
                $names[self as usize]
            }
            /// jpoke のキー文字列から引く。
            pub fn from_name(s: &str) -> Option<Self> {
                $by_name
                    .binary_search_by(|(k, _)| (*k).cmp(s))
                    .ok()
                    .map(|i| $by_name[i].1)
            }
            #[inline]
            pub const fn index(self) -> usize {
                self as usize
            }
            #[inline]
            pub const fn from_index(i: usize) -> Option<Self> {
                if i < $n {
                    Some($all[i])
                } else {
                    None
                }
            }
        }
    };
}

pub mod mega;
pub mod model;
pub mod stats;

#[rustfmt::skip]
#[allow(clippy::all, clippy::pedantic)]
pub mod generated;

pub use generated::abilities::{ABILITY_DATA, N_IMPLEMENTED_ABILITIES};
pub use generated::effects::{AILMENT_DATA, FIELD_DATA, VOLATILE_DATA, WEATHER_PRIORITY};
pub use generated::events::*;
pub use generated::handler_fns::*;
pub use generated::ids::*;
pub use generated::items::{ITEM_DATA, MEMORY_TO_TYPE, PLATE_TO_TYPE};
pub use generated::moves::MOVE_DATA;
pub use generated::species::SPECIES_DATA;
pub use generated::tables::{MEGA_STONES, NATURE_MODIFIER, TYPE_CHART};
pub use model::*;

macro_rules! data_accessor {
    ($id:ident, $row:ident, $table:ident) => {
        impl $id {
            #[inline]
            pub fn data(self) -> &'static $row {
                &$table[self as usize]
            }
        }
    };
}
data_accessor!(Species, SpeciesData, SPECIES_DATA);
data_accessor!(Move, MoveData, MOVE_DATA);
data_accessor!(Ability, AbilityData, ABILITY_DATA);
data_accessor!(Item, ItemData, ITEM_DATA);
data_accessor!(Field, FieldData, FIELD_DATA);
data_accessor!(Ailment, AilmentData, AILMENT_DATA);
data_accessor!(Volatile, VolatileData, VOLATILE_DATA);

impl Type {
    /// jpoke `TYPE_MODIFIER[self][def]` (欠損は 1.0)。
    #[inline]
    pub fn effectiveness_against(self, def: Type) -> f64 {
        TYPE_CHART[self as usize][def as usize]
    }
}

/// jpoke `get_type_effectiveness` (静的相性表の積のみ。バトル文脈の特例は含まない)。
pub fn type_effectiveness(atk: Type, defs: &[Type]) -> f64 {
    let mut m = 1.0;
    for &d in defs {
        m *= atk.effectiveness_against(d);
    }
    m
}

impl Nature {
    /// [H, A, B, C, D, S] の補正。
    #[inline]
    pub fn modifier(self) -> &'static [f64; 6] {
        &NATURE_MODIFIER[self as usize]
    }
}

impl Weather {
    /// jpoke `WEATHER_PRIORITY`。
    #[inline]
    pub fn priority(self) -> u8 {
        WEATHER_PRIORITY[self as usize]
    }
}

impl MoveData {
    #[inline]
    pub fn has_flag(&self, f: MoveFlag) -> bool {
        self.flags & f.bit() != 0
    }
}

impl AbilityData {
    #[inline]
    pub fn has_flag(&self, f: AbilityFlag) -> bool {
        self.flags & f.bit() != 0
    }
}

impl SpeciesData {
    /// 生の learnset (ps-champ-ja 由来、jpoke `MOVES` に無い技は除外済み)。
    pub fn learnset_raw(&self) -> impl Iterator<Item = Move> + 'static {
        let s = self.learnset_start as usize;
        generated::learnsets::LEARNSET_DATA[s..s + self.learnset_len as usize]
            .iter()
            .map(|&i| Move::ALL[i as usize])
    }

    /// jpoke `Pokemon.learnset` 相当 (`no_effect_in_singles` の技を除外)。
    pub fn learnset(&self) -> impl Iterator<Item = Move> + 'static {
        self.learnset_raw()
            .filter(|m| !m.data().has_flag(MoveFlag::NoEffectInSingles))
    }

    pub fn can_learn(&self, m: Move) -> bool {
        self.learnset().any(|x| x == m)
    }

    pub fn in_regulation(&self, r: Regulation) -> bool {
        self.regulations & r.bit() != 0
    }

    /// jpoke `get_banned_moves`。
    pub fn banned_moves(&self, r: Regulation) -> &'static [Move] {
        self.banned_moves
            .iter()
            .find(|(x, _)| *x == r)
            .map_or(&[], |(_, ms)| ms)
    }
}

/// `None` (jpoke の `""`) を既定値にする (fj-core の状態型が `Default` を derive するため)。
macro_rules! default_none {
    ($($t:ident),*) => {$(
        impl Default for $t {
            #[inline]
            fn default() -> Self {
                $t::None
            }
        }
    )*};
}
default_none!(Type, Ability, Item, Volatile, Ailment, Field, Weather, Terrain);

#[cfg(test)]
mod tests;
