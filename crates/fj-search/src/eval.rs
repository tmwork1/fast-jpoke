//! 葉評価と集約 (PHASE4_5 §1.1 evaluate, §1.4.4-5)。所有: S4-SRCH。
#![allow(unused_variables)] // 実装時に外す

use fj_core::Battle;

/// Python `min(worst, score)` (`if s < a { s } else { a }`。NaN の扱いも同一)。
#[inline]
pub fn py_min(a: f64, s: f64) -> f64 {
    if s < a {
        s
    } else {
        a
    }
}

/// `total(s)` = Σ_{team 全員 (選出外含む), hp>0} hp/max_hp (team 順、0.0 から逐次加算)。
/// jpoke `tree_search_player.py:83-97`。
pub fn total_hp_ratio(b: &Battle, seat: u8) -> f64 {
    todo!("S4-SRCH")
}

/// jpoke `TreeSearchPlayer.evaluate` (`tree_search_player.py:83-97`) + bot `_ProbePlayer.evaluate`
/// (`decision.py:140-148`)。`judge_winner` の副作用 (TOD 決着で winner 設定) があるので `&mut`。
/// 勝ち +inf / 負け -inf / それ以外 `total(me)-total(op)` (+ extras: `boost_w`/`status_w` が非 0 かつ有限)。
pub fn evaluate(b: &mut Battle, me: u8, boost_w: f64, status_w: f64) -> f64 {
    todo!("S4-SRCH")
}

/// bot `eval_extras` (`decision.py:201-215`)。どちらかの active が無ければ None (= extras 全体を捨てる)。
pub fn eval_extras(b: &Battle, me: u8, boost_w: f64, status_w: f64) -> Option<f64> {
    todo!("S4-SRCH")
}

/// bot `_blend` (`decision.py:218-229`): 空→+inf; w>=1→min; 全 +inf か全 -inf → vals[0];
/// clamp(±win_value) して `w*min + (1-w)*mean` (逐次加算)。
pub fn blend(vals: &[f64], w: f64, win_value: f64) -> f64 {
    todo!("S4-SRCH")
}
