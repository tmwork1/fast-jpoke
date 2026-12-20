//! 実数値計算 (jpoke `model/stats.py`)。

/// HP 実数値。種族値 HP=1 (ヌケニン) は常に 1。
pub fn calc_hp(level: u32, base: u32, indiv: u32, effort: u32) -> u32 {
    if base == 1 {
        return 1;
    }
    ((base * 2 + indiv + effort / 4) * level) / 100 + level + 10
}

/// HP 以外の実数値。`int(x * nc)` を f64 で再現する。
pub fn calc_stat(level: u32, base: u32, indiv: u32, effort: u32, nc: f64) -> u32 {
    let x = ((base * 2 + indiv + effort / 4) * level) / 100 + 5;
    (x as f64 * nc) as u32
}

/// Champions 努力値 (0〜32) → レガシー努力値 (0, 4, 12, ..., 252)。
pub const fn chmp_to_legacy_effort(effort_chmp: u32) -> u32 {
    if effort_chmp == 0 {
        0
    } else {
        8 * effort_chmp - 4
    }
}
