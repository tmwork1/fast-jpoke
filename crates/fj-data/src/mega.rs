//! メガシンカ参照 API (jpoke `data/megaevol.py`)。

use crate::{Item, Species, MEGA_STONES};

/// メガ形態から (メガシンカ前の種族, メガストーン)。メガ形態でなければ `None`。
pub fn mega_base(mega: Species) -> Option<(Species, Item)> {
    mega.data().mega_base
}

/// 種族が取りうるメガ形態 (メガストーン, メガ形態)。jpoke `get_mega_forms` と同順。
pub fn mega_forms(base: Species) -> &'static [(Item, Species)] {
    base.data().megas
}

/// メガストーンによる変化 (メガシンカ前, メガ後) の一覧。
pub fn stone_forms(stone: Item) -> &'static [(Species, Species)] {
    stone.data().mega_evolve
}

/// jpoke `MEGA_POKEMONS` の判定。
pub fn is_mega(s: Species) -> bool {
    s.data().mega_base.is_some()
}

/// `MEGA_STONES` の全エントリ。
pub fn all_mega_stones() -> &'static [(Item, &'static [(Species, Species)])] {
    &MEGA_STONES
}
