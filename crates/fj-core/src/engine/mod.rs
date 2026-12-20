//! 対戦進行と各マネージャー (DESIGN §3, §4)。全て `impl Battle` を各ファイルに分散する。
//! 所有: mod.rs (共有引数型) は契約。各ファイルの所有ストリームは docs/CONTRACT.md。
//!
//! 規約: 各ファイルの非公開ヘルパは `fn` (非 pub) か、他ファイルと衝突しない名前にする
//! (`impl Battle` は全ファイル共通の名前空間)。

pub mod ability;
pub mod ailment;
pub mod command;
pub mod damage;
pub mod field;
pub mod item;
pub mod move_exec;
pub mod observe;
pub mod query;
pub mod speed;
pub mod status;
pub mod switch;
pub mod turn;
pub mod volatile;

use arrayvec::ArrayVec;

use crate::state::{Command, MonRef};

/// `modify_hp(target, v=, r=)` の量指定 (`core/battle.py:1400-1438`)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HpDelta {
    /// 固定量 `v`。
    Value(i32),
    /// 最大 HP 比 `r` (`raw=int(max_hp*r)`、r>0 → max(1,raw)、r<0 → min(-1,raw))。
    Ratio(f64),
}

/// `AilmentManager.apply` のキーワード引数 (`core/ailment_manager.py:51-58`)。
#[derive(Clone, Copy, Debug)]
pub struct AilmentOpts {
    pub count: Option<i8>,
    pub source: Option<MonRef>,
    /// 既定 false (`Battle.set_ailment` は true)。
    pub overwrite: bool,
    /// 既定 true。
    pub allow_type_immunity_bypass: bool,
}

impl Default for AilmentOpts {
    fn default() -> Self {
        AilmentOpts {
            count: None,
            source: None,
            overwrite: false,
            allow_type_immunity_bypass: true,
        }
    }
}

/// `calc_damages` の戻り値 (base_power 無しは長さ 1 の `[0]`)。
pub type DamageRolls = ArrayVec<i64, 16>;

/// jpoke `InvalidCommandError` (`exceptions.py:15`) 相当: `Battle::try_step` の検証失敗。
/// `seat` は最初に検証で落ちた席 (jpoke と同じく席 0 → 1 の順に検証)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidCommand {
    pub seat: u8,
    pub cmd: Command,
}

impl std::fmt::Display for InvalidCommand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // jpoke: f"Invalid command type for {player.username}: {command}."
        write!(
            f,
            "Invalid command type for P{}: {}.",
            self.seat,
            self.cmd.name()
        )
    }
}

impl std::error::Error for InvalidCommand {}
