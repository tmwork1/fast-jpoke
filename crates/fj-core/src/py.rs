//! Python 数値互換ヘルパ (DESIGN §4.1, `utils/math.py`)。所有: P2-C (契約で実装済み、修正可)。
//!
//! 浮動小数は Python と同じ f64 演算を同じ順序で書くこと。

/// `round_half_down` (`utils/math.py:26-33`)。
#[inline]
pub fn round_half_down(v: f64) -> i64 {
    (v - 0.5).ceil() as i64
}

/// `round_half_up` (`utils/math.py:36-41`)。
#[inline]
pub fn round_half_up(v: f64) -> i64 {
    (v + 0.5).floor() as i64
}

/// `apply_modifier_half_down` int 経路 (`utils/math.py:44-54`)。算術右シフト = floor。
#[inline]
pub fn apply_modifier_half_down(v: i64, m: i64) -> i64 {
    (v * m + 2047) >> 12
}

/// `apply_modifier_half_down` float 経路 (ハンドラが float を返す場合)。
#[inline]
pub fn apply_modifier_half_down_f(v: f64, m: f64) -> i64 {
    round_half_down(v * m / 4096.0)
}

/// `apply_fixed_modifier` (`utils/math.py:57-59`) = `v * m // 4096` (負値は floor)。
#[inline]
pub fn apply_fixed_modifier(v: i64, m: i64) -> i64 {
    floordiv(v * m, 4096)
}

/// `clamp_stats` (ランク ±6)。
#[inline]
pub fn clamp_stats(v: i32) -> i32 {
    v.clamp(-6, 6)
}

/// `clamp_critic` (急所ランク 0..3)。
#[inline]
pub fn clamp_critic(v: i32) -> i32 {
    v.clamp(0, 3)
}

/// Python `a // b` (整数, floor)。
#[inline]
pub fn floordiv(a: i64, b: i64) -> i64 {
    let q = a / b;
    if (a % b != 0) && ((a < 0) != (b < 0)) {
        q - 1
    } else {
        q
    }
}

/// Python `a % b` (結果は b と同符号)。
#[inline]
pub fn pymod(a: i64, b: i64) -> i64 {
    let r = a % b;
    if r != 0 && ((r < 0) != (b < 0)) {
        r + b
    } else {
        r
    }
}

/// Python `int(x)` (0 方向切り捨て)。
#[inline]
pub fn trunc(x: f64) -> i64 {
    x as i64
}

/// Python `round(x)` (偶数丸め)。
#[inline]
pub fn round_half_even(x: f64) -> i64 {
    x.round_ties_even() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floor_ops() {
        assert_eq!(floordiv(-7, 2), -4);
        assert_eq!(floordiv(7, 2), 3);
        assert_eq!(pymod(-7, 3), 2);
        assert_eq!(apply_fixed_modifier(-3, 2048), -2);
        assert_eq!(round_half_even(2.5), 2);
        assert_eq!(round_half_even(3.5), 4);
        assert_eq!(round_half_down(2.5), 2);
        assert_eq!(round_half_up(2.5), 3);
        assert_eq!(apply_modifier_half_down(100, 6144), 150);
    }
}
