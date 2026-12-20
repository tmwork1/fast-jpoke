//! 並列 sim_eval (PHASE4_5 §1.3, §2.6)。所有: S4-POL。
//!
//! bot `JpokeSimulator.play` (`party/sim_eval.py:553-586`) を 1 ジョブ = 1 戦で再現し、rayon でジョブ並列。
//! 1 戦は単一スレッドで逐次 (探索も逐次)。結果はジョブ順で、スレッド数・実行順に依存しない。
#![allow(unused_variables, dead_code)] // 実装時に外す

use std::sync::Arc;
use std::time::Instant;

use arrayvec::ArrayVec;
use fj_core::{Pokemon, PokemonBuild};

use crate::policy::{BotPolicy, DecisionTrace};

/// 構築済みチーム (jpoke `add_pokemon` と同手順: 構築 → evs 部分上書き → ivs)。1 回作って使い回す。
#[derive(Clone, Debug)]
pub struct PreparedTeam {
    pub builds: ArrayVec<PokemonBuild, 6>,
    pub mons: ArrayVec<Pokemon, 6>,
}

impl PreparedTeam {
    pub fn new(builds: &[PokemonBuild]) -> PreparedTeam {
        todo!("S4-POL")
    }
}

/// 1 席ぶん (席順で SimJob に並べる)。
#[derive(Clone, Debug)]
pub struct SimSide {
    pub team: Arc<PreparedTeam>,
    /// 選出 (team 添字。Python `choose_selection` の結果)。
    pub selection: ArrayVec<u8, 6>,
    pub policy: Arc<BotPolicy>,
}

/// `play(team, opp, seat, seed)` の 1 戦 (`Battle(..., n_selected=3, terastal=False, mega_evolution=True)`)。
#[derive(Clone, Debug)]
pub struct SimJob {
    pub sides: [SimSide; 2],
    pub seed: u32,
    pub max_turns: i32,
    /// 毎判断のトレースを返す (A/B 用)。
    pub trace: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SimStatus {
    Ok,
    /// 本物・探索 sim のどちらかで未移植ハンドラ到達 (推測で勝率を埋めない)。
    Unsupported,
    InvalidCommand,
    Panic(String),
}

#[derive(Clone, Debug)]
pub struct SimOutcome {
    pub status: SimStatus,
    pub winner: Option<u8>,
    pub turns: i32,
    pub top_calls: [u32; 2],
    pub blind_calls: [u32; 2],
    pub nanos: u64,
    pub trace: Option<Vec<DecisionTrace>>,
}

/// 1 戦 (`start(sel)` → `play_out(max_turns)`)。panic は catch_unwind で `SimStatus::Panic`。
pub fn play(job: &SimJob) -> SimOutcome {
    todo!("S4-POL")
}

/// ジョブ並列 (`threads` = None なら rayon 既定プール)。`deadline` 超過後に始まるジョブは None。
pub fn play_many(
    jobs: &[SimJob],
    threads: Option<usize>,
    deadline: Option<Instant>,
) -> Vec<Option<SimOutcome>> {
    todo!("S4-POL")
}
