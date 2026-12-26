//! fast-jpoke の探索 (jpoke TreeSearchPlayer/MinimaxPlayer の再現・bot 方策・並列 sim_eval)。
//!
//! 設計は docs/PHASE4_5.md §1-2、ストリーム別の担当は docs/CONTRACT4.md。
//! 参照 `path:line` は jpoke = `jpoke/src/jpoke/`、bot = 利用側アプリの `src/<app>/` 起点 (bot `d5589d2`)。

pub mod config;
pub mod eval;
pub mod fork;
pub mod future_value;
pub mod matrix_game;
mod ordered;
pub mod playout;
pub mod policy;
pub mod search;
pub mod sim_eval;
pub mod value_ext;
pub mod value_net;

pub use config::{
    Aggregate, ChanceExpect, InnerValue, InterruptMode, SearchConfig, SimOverrides, Threads,
};
pub use fj_core;
pub use future_value::{future_value, future_value_terms, FvCtx, FvParams, RootTables, FV_KEYS};
pub use policy::{
    Belief, BeliefBuild, BotParams, BotPolicy, CmdKind, CmdKindMask, PolicyKind, PolicyStats,
};
pub use search::{
    evaluate_commands, probe, vf_samples, Abort, ProbeResult, RootMatrix, Scores, SearchCtl,
    SearchError,
};
pub use sim_eval::{play, play_many, PreparedTeam, SimJob, SimOutcome, SimSide, SimStatus};
pub use value_net::{ValueNet, N_SIDE, SIDE_FEATURES};
