//! 同時手番の零和行列ゲーム (根・内部ノードの「自分の手×相手の手」利得行列) の混合均衡。
//!
//! 利得は勝率 [0,1] に直してから解く (`win_prob`: `1/(1+exp(-k*v))`、確定勝ち/負け ±inf は 1/0)。
//! 解いた値は `score_of` で評価値の尺度に戻す (最悪の応手だけを見るなら minimax と同じ値になる)。
//! 相手の型が複数の世界 (重みつき) のときは、相手は世界ごとに別の混合戦略、自分は 1 つの混合戦略を使う
//! (相手は自分の型を知っている不完全情報ゲーム)。解法は RM+ (交互更新・線形平均)。決定的。

/// 評価値 → 勝率。NaN は 0.5。
#[inline]
pub fn win_prob(v: f64, k: f64) -> f64 {
    if v.is_nan() {
        0.5
    } else {
        1.0 / (1.0 + (-k * v).exp())
    }
}

/// 勝率 → 評価値 (`win_prob` の逆関数。1 → +inf、0 → -inf)。
#[inline]
pub fn score_of(p: f64, k: f64) -> f64 {
    if p >= 1.0 {
        f64::INFINITY
    } else if p <= 0.0 {
        f64::NEG_INFINITY
    } else {
        (p / (1.0 - p)).ln() / k
    }
}

/// 1 つの世界の利得 (行 = 自分の手、列 = 相手の手、行優先)。
#[derive(Clone, Copy, Debug)]
pub struct World<'a> {
    pub weight: f64,
    pub cols: usize,
    pub pay: &'a [f64],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Solution {
    /// 自分の均衡戦略。
    pub p: Vec<f64>,
    /// 世界ごとの相手の均衡戦略。
    pub q: Vec<Vec<f64>>,
    /// 相手が `q` のときの自分の手ごとの利得 (重み平均)。
    pub row_values: Vec<f64>,
    /// 下界 (自分が `p` のときの最悪値) と上界 (相手が `q` のときの最善値)。真の値はこの間。
    pub lo: f64,
    pub hi: f64,
}

fn normalize_plus(r: &[f64], out: &mut [f64]) {
    let s: f64 = r.iter().sum();
    if s > 0.0 {
        for (o, x) in out.iter_mut().zip(r) {
            *o = x / s;
        }
    } else {
        out.fill(1.0 / r.len() as f64);
    }
}

/// `rows` 手の自分と、世界ごとの相手の均衡。`tol` は (hi - lo) の打ち切り幅、`iters` は上限反復数。
pub fn solve(rows: usize, worlds: &[World], iters: usize, tol: f64) -> Solution {
    assert!(rows > 0 && !worlds.is_empty());
    let tot: f64 = worlds.iter().map(|w| w.weight).sum();
    let ws: Vec<f64> = worlds.iter().map(|w| w.weight / tot).collect();
    let mut p = vec![1.0 / rows as f64; rows];
    let mut rp = vec![0.0; rows];
    let mut ps = vec![0.0; rows];
    let mut q: Vec<Vec<f64>> = worlds
        .iter()
        .map(|w| vec![1.0 / w.cols as f64; w.cols])
        .collect();
    let mut rq: Vec<Vec<f64>> = worlds.iter().map(|w| vec![0.0; w.cols]).collect();
    let mut qs = rq.clone();
    let mut best = Solution::default();
    for t in 1..=iters.max(1) {
        // 相手 (世界ごと): 列の損失 = 自分の利得の期待
        for (w, wd) in worlds.iter().enumerate() {
            let c = wd.cols;
            let mut u = vec![0.0; c];
            for i in 0..rows {
                if p[i] > 0.0 {
                    for (uj, x) in u.iter_mut().zip(&wd.pay[i * c..(i + 1) * c]) {
                        *uj += p[i] * x;
                    }
                }
            }
            let v: f64 = u.iter().zip(&q[w]).map(|(a, b)| a * b).sum();
            for j in 0..c {
                rq[w][j] = (rq[w][j] + v - u[j]).max(0.0);
            }
            normalize_plus(&rq[w], &mut q[w]);
            for j in 0..c {
                qs[w][j] += t as f64 * q[w][j];
            }
        }
        let u = row_values(rows, worlds, &ws, &q);
        let v: f64 = u.iter().zip(&p).map(|(a, b)| a * b).sum();
        for i in 0..rows {
            rp[i] = (rp[i] + u[i] - v).max(0.0);
        }
        normalize_plus(&rp, &mut p);
        for i in 0..rows {
            ps[i] += t as f64 * p[i];
        }
        if t == iters.max(1) || t == 1 || t % 25 == 0 {
            let mut ap = vec![0.0; rows];
            normalize_plus(&ps, &mut ap);
            let aq: Vec<Vec<f64>> = qs
                .iter()
                .map(|s| {
                    let mut a = vec![0.0; s.len()];
                    normalize_plus(s, &mut a);
                    a
                })
                .collect();
            let rv = row_values(rows, worlds, &ws, &aq);
            let hi = rv.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let lo = lower(rows, worlds, &ws, &ap);
            best = Solution {
                p: ap,
                q: aq,
                row_values: rv,
                lo,
                hi,
            };
            if hi - lo <= tol {
                break;
            }
        }
    }
    best
}

fn row_values(rows: usize, worlds: &[World], ws: &[f64], q: &[Vec<f64>]) -> Vec<f64> {
    let mut u = vec![0.0; rows];
    for ((wd, &w), q) in worlds.iter().zip(ws).zip(q) {
        for (i, ui) in u.iter_mut().enumerate() {
            let row = &wd.pay[i * wd.cols..(i + 1) * wd.cols];
            *ui += w * row.iter().zip(q).map(|(a, b)| a * b).sum::<f64>();
        }
    }
    u
}

fn lower(rows: usize, worlds: &[World], ws: &[f64], p: &[f64]) -> f64 {
    let mut s = 0.0;
    for (wd, &w) in worlds.iter().zip(ws) {
        let m = (0..wd.cols)
            .map(|j| {
                (0..rows)
                    .map(|i| p[i] * wd.pay[i * wd.cols + j])
                    .sum::<f64>()
            })
            .fold(f64::INFINITY, f64::min);
        s += w * m;
    }
    s
}

/// 内部ノード用: 評価値の行列 (`vals`) の値と、最善の手 (相手が均衡戦略のときの利得が最大の行) を返す。
/// 値は「最悪だけを見た maxmin」と均衡値の `worst_w` 混合 (勝率の尺度で混ぜて評価値に戻す)。
/// 勝率への変換は `win_prob(v - c, k)` (`c` = 互角の評価値。HP 割合差は選出外の個体も数えるので 0 とは限らない)。
/// 純粋戦略の鞍点があれば maxmin をそのまま返す。
pub fn node_value(
    vals: &[f64],
    rows: usize,
    cols: usize,
    (k, c): (f64, f64),
    worst_w: f64,
    iters: usize,
) -> (usize, f64) {
    let mut maxmin = (0, f64::NEG_INFINITY);
    for i in 0..rows {
        let m = vals[i * cols..(i + 1) * cols]
            .iter()
            .fold(f64::INFINITY, |a, &v| if v < a { v } else { a });
        if m > maxmin.1 {
            maxmin = (i, m);
        }
    }
    let minmax = (0..cols)
        .map(|j| {
            (0..rows)
                .map(|i| vals[i * cols + j])
                .fold(f64::NEG_INFINITY, f64::max)
        })
        .fold(f64::INFINITY, f64::min);
    if worst_w >= 1.0 || minmax <= maxmin.1 {
        return maxmin;
    }
    let pay: Vec<f64> = vals.iter().map(|&v| win_prob(v - c, k)).collect();
    let s = solve(
        rows,
        &[World {
            weight: 1.0,
            cols,
            pay: &pay,
        }],
        iters,
        1e-3,
    );
    let mut best = 0;
    for i in 1..rows {
        if s.row_values[i] > s.row_values[best] {
            best = i;
        }
    }
    let v = worst_w * win_prob(maxmin.1 - c, k) + (1.0 - worst_w) * 0.5 * (s.lo + s.hi);
    (best, c + score_of(v, k))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(pay: &[f64], cols: usize) -> Solution {
        solve(
            pay.len() / cols,
            &[World {
                weight: 1.0,
                cols,
                pay,
            }],
            4000,
            1e-5,
        )
    }

    #[test]
    fn matching_pennies_with_unequal_payoffs() {
        // [[1,0],[0,0.5]]: p=(1/3,2/3), q=(1/3,2/3), 値 1/3
        let s = one(&[1.0, 0.0, 0.0, 0.5], 2);
        assert!((s.p[0] - 1.0 / 3.0).abs() < 0.01, "{s:?}");
        assert!((s.q[0][0] - 1.0 / 3.0).abs() < 0.01);
        assert!(s.lo <= 1.0 / 3.0 + 1e-9 && s.hi >= 1.0 / 3.0 - 1e-9 && s.hi - s.lo < 1e-3);
    }

    #[test]
    fn two_worlds_opponent_reacts_per_world() {
        // 世界 A では手 0 だけ、世界 B では手 1 だけが勝つ (相手の手に依らない)。重み 0.75/0.25 → 手 0、値 0.75
        let a = [1.0, 1.0, 0.0, 0.0];
        let b = [0.0, 1.0];
        let s = solve(
            2,
            &[
                World {
                    weight: 3.0,
                    cols: 2,
                    pay: &a,
                },
                World {
                    weight: 1.0,
                    cols: 1,
                    pay: &b,
                },
            ],
            2000,
            1e-6,
        );
        assert!(s.p[0] > 0.99 && (s.hi - 0.75).abs() < 0.01, "{s:?}");
    }

    #[test]
    fn node_value_cases() {
        let inf = f64::INFINITY;
        // 鞍点あり: maxmin をそのまま (±inf 込み)
        assert_eq!(
            node_value(&[1.0, 2.0, 0.0, 3.0], 2, 2, (1.0, 0.0), 0.0, 100),
            (0, 1.0)
        );
        assert_eq!(
            node_value(&[-inf, -inf], 1, 2, (1.0, 0.0), 0.0, 100),
            (0, -inf)
        );
        // 鞍点なし: 均衡値は maxmin と minmax の間、worst_w = 1 なら maxmin
        let v = [1.0, -1.0, -1.0, 1.0];
        let (_, x) = node_value(&v, 2, 2, (1.0, 0.0), 0.0, 2000);
        assert!(x.abs() < 0.01, "{x}");
        assert_eq!(node_value(&v, 2, 2, (1.0, 0.0), 1.0, 100).1, -1.0);
        let (_, h) = node_value(&v, 2, 2, (1.0, 0.0), 0.5, 2000);
        assert!(-1.0 < h && h < x);
        // 中心 c をずらすと値もずれるだけ
        let v3 = [4.0, 2.0, 2.0, 4.0];
        let (_, y) = node_value(&v3, 2, 2, (1.0, 3.0), 0.0, 2000);
        assert!((y - 3.0).abs() < 0.01, "{y}");
        // ±inf は勝率 1/0: 半々なら 0
        let (_, z) = node_value(&[inf, -inf, -inf, inf], 2, 2, (1.0, 0.0), 0.0, 2000);
        assert!(z.abs() < 0.01);
    }

    #[test]
    fn score_roundtrip() {
        for v in [-3.0, 0.0, 0.7] {
            assert!((score_of(win_prob(v, 0.8), 0.8) - v).abs() < 1e-12);
        }
        assert_eq!(score_of(win_prob(f64::INFINITY, 1.0), 1.0), f64::INFINITY);
        assert_eq!(win_prob(f64::NEG_INFINITY, 1.0), 0.0);
    }
}
