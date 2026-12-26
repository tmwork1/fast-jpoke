//! 並列トップ探索 (PHASE4_5 §2.5)。所有: S4-SRCH。
//!
//! 子盤面は `Battle::branch_nth(k)` (k は開始時の `reseed_count` からの相対。fj-core `state/battle.rs`,
//! `branch` と一致テスト済み)、
//! 終了後に `obs.advance_reseed(|my|*|opp|)`。各 i の集約は j 昇順で逐次 fold → 逐次とビット一致。

use std::sync::{Arc, Mutex, OnceLock};

use arrayvec::ArrayVec;
use fj_core::{Battle, Command};
use rayon::prelude::*;

use crate::config::{Aggregate, SearchConfig};
use crate::eval::{blend, py_min};
use crate::search::{Abort, SearchCtl};

/// 分岐 (i: 自分の手, j: 相手の手) の通し番号 `k = i*n_opp + j` (逐次走査の branch 順)。
#[inline]
pub fn branch_index(i: usize, j: usize, n_opp: usize) -> u32 {
    (i * n_opp + j) as u32
}

/// `k` 番目の子 (`branch_index`)。共通乱数 (`cfg.common_rng`) なら番号によらず同じ乱数。
#[inline]
pub fn child(b: &Battle, k: u32, cfg: &SearchConfig) -> Battle {
    if cfg.common_rng {
        b.branch_common()
    } else {
        b.branch_nth(k)
    }
}

/// `threads` 個のスレッドの専用 rayon プールを取得 (プロセス内でキャッシュ。Python の他スレッドと競合させない)。
pub fn pool(threads: usize) -> Arc<rayon::ThreadPool> {
    type Pools = Mutex<Vec<(usize, Arc<rayon::ThreadPool>)>>;
    static POOLS: OnceLock<Pools> = OnceLock::new();
    let threads = threads.max(1);
    let mut g = POOLS.get_or_init(Default::default).lock().unwrap();
    if let Some((_, p)) = g.iter().find(|(n, _)| *n == threads) {
        return p.clone();
    }
    let p = Arc::new(
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .thread_name(move |i| format!("fj-search-{threads}-{i}"))
            .build()
            .expect("rayon ThreadPool の構築に失敗"),
    );
    g.push((threads, p.clone()));
    p
}

/// トップの `score_commands` の並列版 (jpoke `tree_search_player.py:300-329` と同じ結果)。
/// `max_nodes` 指定時は呼ばない (呼び出し側でエラー)。`rows[i]` は `my[i]` の、根の全部の手 (`n_all` 個) の中での番号。
/// `obs.reseed_count` は `n_all*|opp|` 進む。
/// 子ごとの評価は `eval_child(child, i, j)` (探索 sim の step・evaluate_node を行う。search.rs が渡す)。
///
/// エラーは (i,j) 走査順で最初のもの (他タスクの不正コマンドでは止まらないので、締切なしなら
/// 逐次と同じ不正コマンドを返す)。
pub fn par_score_commands<F>(
    obs: &mut Battle,
    my: &[Command],
    (rows, n_all): (&[usize], usize),
    opp: &[Command],
    cfg: &SearchConfig,
    ctl: &SearchCtl,
    eval_child: F,
) -> Result<Vec<(Command, f64)>, Abort>
where
    F: Fn(Battle, usize, usize) -> Result<f64, Abort> + Sync,
{
    let threads = match cfg.threads {
        crate::config::Threads::Rayon(n) => n,
        crate::config::Threads::Sequential => 1,
    };
    let n_opp = opp.len();
    let parent: &Battle = obs;
    let n = my.len() * n_opp;
    // 分岐 (i,j) 単位で並列評価 (逐次も全 j を評価するので結果は同じ)。
    let vals: Vec<Result<f64, Abort>> = pool(threads).install(|| {
        (0..n)
            .into_par_iter()
            .map(|k| {
                ctl.check_deadline()?;
                let (i, j) = (k / n_opp, k % n_opp);
                // branch_nth は親の reseed_count からの相対 (= 逐次で k 回 branch した後の branch)。
                let sim = child(parent, branch_index(rows[i], j, n_opp), cfg);
                eval_child(sim, i, j)
            })
            .collect()
    });
    obs.advance_reseed((n_all * n_opp) as u32);
    let mut out = Vec::with_capacity(my.len());
    for (i, &c) in my.iter().enumerate() {
        let row = &vals[i * n_opp..(i + 1) * n_opp];
        let v = match cfg.aggregate {
            Aggregate::Minimax => {
                let mut worst = f64::INFINITY;
                for r in row {
                    worst = py_min(worst, (*r)?);
                }
                worst
            }
            Aggregate::Blend { w, win_value } => {
                let mut vs = ArrayVec::<f64, 24>::new();
                for r in row {
                    vs.push((*r)?);
                }
                blend(&vs, w, win_value)
            }
        };
        out.push((c, v));
    }
    Ok(out)
}
