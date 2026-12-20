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

/// jpoke `get_mega_forms(name)` の名前版: 完全一致の種族を優先し、無ければフォルム違い種族を
/// 接尾辞なしの名前 (`"シャリタツ"`) で解決する (jpoke `_MEGA_FORMS_BY_SPECIES`。`MEGA_STONES` の
/// 走査順で base を初出順に並べ、同じストーンで複数フォルムが該当すれば先に現れる側を採る)。
pub fn mega_forms_by_name(name: &str) -> Vec<(Item, Species)> {
    if let Some(s) = Species::from_name(name) {
        let f = mega_forms(s);
        if !f.is_empty() {
            return f.to_vec();
        }
    }
    let mut out: Vec<(Item, Species)> = Vec::new();
    let mut bases: Vec<Species> = Vec::new();
    for (_, forms) in all_mega_stones() {
        for &(base, _) in forms.iter() {
            if bases.contains(&base) {
                continue;
            }
            bases.push(base);
            let Some((species, _)) = base.name().split_once('(') else {
                continue;
            };
            if species != name {
                continue;
            }
            for &(stone, mega) in mega_forms(base) {
                if !out.iter().any(|&(s, _)| s == stone) {
                    out.push((stone, mega));
                }
            }
        }
    }
    out
}
