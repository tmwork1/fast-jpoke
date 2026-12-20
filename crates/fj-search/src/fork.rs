//! 並列トップ探索 (PHASE4_5 §2.5)。所有: S4-SRCH。
//!
//! 子盤面は `Battle::branch_nth(base + k)` (fj-core `state/battle.rs`, `branch` と一致テスト済み)、
//! 終了後に `obs.advance_reseed(|my|*|opp|)`。各 i の集約は j 昇順で逐次 fold → 逐次とビット一致。
#![allow(unused_variables, dead_code)] // 実装時に外す

use std::sync::Arc;

use fj_core::{Battle, Command};

use crate::config::SearchConfig;
use crate::search::{Abort, SearchCtl};

/// 分岐 (i: 自分の手, j: 相手の手) の通し番号 `k = i*n_opp + j` (逐次走査の branch 順)。
#[inline]
pub fn branch_index(i: usize, j: usize, n_opp: usize) -> u32 {
    (i * n_opp + j) as u32
}

/// `threads` 個のスレッドの専用 rayon プールを取得 (プロセス内でキャッシュ。Python の他スレッドと競合させない)。
pub fn pool(threads: usize) -> Arc<rayon::ThreadPool> {
    todo!("S4-SRCH")
}

/// トップの `score_commands` の並列版 (jpoke `tree_search_player.py:300-329` と同じ結果)。
/// `max_nodes` 指定時は呼ばない (呼び出し側でエラー)。`obs.reseed_count` は `|my|*|opp|` 進む。
/// 子ごとの評価は `eval_child(child, i, j)` (探索 sim の step・evaluate_node を行う。search.rs が渡す)。
pub fn par_score_commands<F>(
    obs: &mut Battle,
    my: &[Command],
    opp: &[Command],
    cfg: &SearchConfig,
    ctl: &SearchCtl,
    eval_child: F,
) -> Result<Vec<(Command, f64)>, Abort>
where
    F: Fn(Battle, usize, usize) -> Result<f64, Abort> + Sync,
{
    todo!("S4-SRCH")
}
