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

/// リージョンフォーム (括弧内がこれで始まる) は同種族でもメガシンカできない (jpoke `_REGIONAL_SUFFIXES`)。
const REGIONAL_SUFFIXES: [&str; 4] = ["アローラ", "ガラル", "ヒスイ", "パルデア"];

/// 一般則の個別例外 (jpoke `_FORM_MEGA_OVERRIDES`): 括弧付きフォーム名 -> メガシンカの種族名 (`None` でメガ不可)。
/// フラエッテは無印だけメガ不可 ((えいえん) は `MEGA_STONES` の base なので完全一致で引ける)。
const FORM_MEGA_OVERRIDES: [(&str, Option<&str>); 1] = [("フラエッテ", None)];

/// 括弧内にこれを含むフォームもメガ不可 (対戦中の一時的な姿。jpoke `_NON_MEGA_FORM_WORDS`)。
const NON_MEGA_FORM_WORDS: [&str; 2] = ["キョダイ", "テラスタル"];

fn forms_of_species_name(species: &str) -> Vec<(Item, Species)> {
    if let Some(s) = Species::from_name(species) {
        let f = mega_forms(s);
        if !f.is_empty() {
            return f.to_vec();
        }
    }
    // jpoke `_MEGA_FORMS_BY_SPECIES`: `MEGA_STONES` の走査順で base を初出順に並べ、
    // 同じストーンで複数フォルムが該当すれば先に現れる側を採る。
    let mut out: Vec<(Item, Species)> = Vec::new();
    let mut bases: Vec<Species> = Vec::new();
    for (_, forms) in all_mega_stones() {
        for &(base, _) in forms.iter() {
            if bases.contains(&base) {
                continue;
            }
            bases.push(base);
            let Some((sp, _)) = base.name().split_once('(') else {
                continue;
            };
            if sp != species {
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

/// jpoke `get_mega_forms(name)` の名前版: 完全一致の種族を優先し、無ければ接尾辞を外した種族名で解決する
/// (`"シャリタツ"` `"シャリタツ(たれた)"` `"フラエッテ(えいえん)"` も可)。リージョンフォームは空。
pub fn mega_forms_by_name(name: &str) -> Vec<(Item, Species)> {
    if let Some(s) = Species::from_name(name) {
        let f = mega_forms(s);
        if !f.is_empty() {
            return f.to_vec();
        }
    }
    if let Some(&(_, target)) = FORM_MEGA_OVERRIDES.iter().find(|(n, _)| *n == name) {
        return target.map(forms_of_species_name).unwrap_or_default();
    }
    match name.split_once('(') {
        None => forms_of_species_name(name),
        Some((species, suffix)) => {
            if REGIONAL_SUFFIXES.iter().any(|p| suffix.starts_with(p))
                || NON_MEGA_FORM_WORDS.iter().any(|w| suffix.contains(w))
            {
                Vec::new()
            } else {
                forms_of_species_name(species)
            }
        }
    }
}
