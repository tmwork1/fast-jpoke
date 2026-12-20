//! 葉評価と集約 (PHASE4_5 §1.1 evaluate, §1.4.4-5)。所有: S4-SRCH。

use fj_core::fj_data::Ailment;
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

/// Python の組み込み `min(vals)` (先頭から、`v < cur` のときだけ置き換え)。空なら None。
#[inline]
fn py_min_list(vals: &[f64]) -> Option<f64> {
    let (&first, rest) = vals.split_first()?;
    Some(rest.iter().fold(first, |cur, &v| py_min(cur, v)))
}

/// `total(s)` = Σ_{team 全員 (選出外含む), hp>0} hp/max_hp (team 順、0.0 から逐次加算)。
/// jpoke `tree_search_player.py:18-21`。
pub fn total_hp_ratio(b: &Battle, seat: u8) -> f64 {
    let mut s = 0.0;
    for m in b.state(seat).team.iter() {
        if m.alive() {
            s += m.hp as f64 / m.max_hp() as f64;
        }
    }
    s
}

/// jpoke `TreeSearchPlayer.evaluate` (`tree_search_player.py:83-97`) + bot `_ProbePlayer.evaluate`
/// (`decision.py:140-148`)。`judge_winner` の副作用 (TOD 決着で winner 設定) があるので `&mut`。
/// 勝ち +inf / 負け -inf / それ以外 `total(me)-total(op)` (+ extras: `boost_w`/`status_w` が非 0 かつ有限)。
pub fn evaluate(b: &mut Battle, me: u8, boost_w: f64, status_w: f64) -> f64 {
    let w = b.judge_winner();
    if w == Some(me) {
        return f64::INFINITY;
    }
    if w == Some(1 - me) {
        return f64::NEG_INFINITY;
    }
    let mut v = total_hp_ratio(b, me) - total_hp_ratio(b, 1 - me);
    // Python: `(EVAL_BOOST_W or EVAL_STATUS_W) and v not in (inf, -inf)` (NaN は真)。
    if (boost_w != 0.0 || status_w != 0.0) && v != f64::INFINITY && v != f64::NEG_INFINITY {
        if let Some(e) = eval_extras(b, me, boost_w, status_w) {
            v += e;
        }
    }
    v
}

/// bot `eval_extras` (`decision.py:201-215`)。どちらかの active が無ければ None (= extras 全体を捨てる)。
pub fn eval_extras(b: &Battle, me: u8, boost_w: f64, status_w: f64) -> Option<f64> {
    let boosts = |s: u8| -> Option<i64> {
        let m = b.mon(b.active(s)?);
        if m.hp == 0 {
            return Some(0);
        }
        Some(m.boosts[1..=5].iter().map(|&x| x as i64).sum())
    };
    let statused = |s: u8| -> i64 {
        b.state(s)
            .team
            .iter()
            .filter(|m| m.hp > 0 && m.ailment.name() != Ailment::None)
            .count() as i64
    };
    let (bm, bo) = (boosts(me)?, boosts(1 - me)?);
    Some(boost_w * (bm - bo) as f64 + status_w * (statused(1 - me) - statused(me)) as f64)
}

/// bot `_blend` (`decision.py:218-229`): 空→+inf; w>=1→min; 全 +inf か全 -inf → vals[0];
/// clamp(±win_value) して `w*min + (1-w)*mean` (逐次加算)。
pub fn blend(vals: &[f64], w: f64, win_value: f64) -> f64 {
    let Some(mn) = py_min_list(vals) else {
        return f64::INFINITY;
    };
    if w >= 1.0 {
        return mn;
    }
    if vals.iter().all(|&v| v == f64::INFINITY) || vals.iter().all(|&v| v == f64::NEG_INFINITY) {
        return vals[0];
    }
    let wv = win_value;
    // `max(-wv, min(wv, v))` (Python の 2 引数 min/max: 第 1 引数を、第 2 引数が厳密に小/大なら置換)。
    let clamp = |v: f64| {
        let x = if v < wv { v } else { wv };
        if x > -wv {
            x
        } else {
            -wv
        }
    };
    let mut fmin = clamp(vals[0]);
    let mut sum = 0.0;
    for &v in vals {
        let f = clamp(v);
        fmin = py_min(fmin, f);
        sum += f;
    }
    w * fmin + (1.0 - w) * sum / vals.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    const INF: f64 = f64::INFINITY;

    #[test]
    fn py_min_boundaries() {
        assert_eq!(py_min(INF, 1.0), 1.0);
        assert_eq!(py_min(1.0, INF), 1.0);
        // NaN: Python min(a, nan) = a、min(nan, s) = nan
        assert_eq!(py_min(1.0, f64::NAN), 1.0);
        assert!(py_min(f64::NAN, 1.0).is_nan());
        // -0.0 と 0.0 は等しいので第 1 引数を保つ
        assert!(py_min(-0.0, 0.0).is_sign_negative());
        assert!(py_min(0.0, -0.0).is_sign_positive());
    }

    #[test]
    fn blend_boundaries() {
        assert_eq!(blend(&[], 0.5, 100.0), INF);
        assert_eq!(blend(&[3.0, 1.0, 2.0], 1.0, 100.0), 1.0);
        assert_eq!(blend(&[3.0, 1.0, 2.0], 1.5, 100.0), 1.0);
        assert_eq!(blend(&[INF, INF], 0.5, 100.0), INF);
        assert_eq!(blend(&[-INF, -INF], 0.5, 100.0), -INF);
        // 一部 ±inf は ±win_value に換算: 0.5*(-10) + 0.5*(10 + -10 + 1)/3
        let v = blend(&[INF, -INF, 1.0], 0.5, 10.0);
        assert_eq!(v, 0.5 * -10.0 + (1.0 - 0.5) * (10.0 + -10.0 + 1.0) / 3.0);
        // w=0 は平均 (逐次加算)
        let vals = [0.1, 0.2, 0.3];
        assert_eq!(
            blend(&vals, 0.0, 100.0),
            0.0 * 0.1 + 1.0 * ((0.1 + 0.2) + 0.3) / 3.0
        );
    }

    #[test]
    fn blend_python_values() {
        // Python 3.11: blend_responses([0.25, -0.75, 0.5, float('inf')], 0.7, 1.0)
        //   = 0.7*-0.75 + 0.3*(0.25-0.75+0.5+1.0)/4 = -0.45
        let v = blend(&[0.25, -0.75, 0.5, INF], 0.7, 1.0);
        assert_eq!(
            v,
            0.7 * -0.75 + (1.0 - 0.7) * (((0.25 + -0.75) + 0.5) + 1.0) / 4.0
        );
    }
}
