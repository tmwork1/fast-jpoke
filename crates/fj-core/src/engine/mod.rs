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
pub mod immunity;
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
    /// 付与時点で既に経過しているターン数 (盤面の再現用。既定 0)。
    pub elapsed_turns: u8,
}

impl Default for AilmentOpts {
    fn default() -> Self {
        AilmentOpts {
            count: None,
            source: None,
            overwrite: false,
            allow_type_immunity_bypass: true,
            elapsed_turns: 0,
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

/// jpoke `resolve_move_at` の `attacker.moves[command.index]` の IndexError 相当
/// (`core/command_manager.py:171`)。`Battle::resolve_move_at` がこれを `panic_any` で送出する
/// (深い呼び出し階層を Result にしないため)。捕捉側 (fj-search `probe`, fj-py) が型で判別して
/// 専用のエラーに変換する。
///
/// 既知の発生経路 (jpoke も同じ局面で IndexError): 割り込み交代待ちの盤面から探索 sim が `step` すると、
/// 交代フェーズは `is_new_turn()==false` で予約済みの `Switch(i)` を消費せず、同じ step 内で割り込みが
/// 解消した後の行動順決定 (`resolve_action_order`) が `Switch(i)` を技スロット i として解決する
/// (i >= 技数ならこのエラー、i < 技数なら jpoke と同じくスロット i の技として扱う)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MoveSlotOutOfRange {
    pub seat: u8,
    pub cmd: Command,
    /// 攻撃側の技数。
    pub len: u8,
}

impl std::fmt::Display for MoveSlotOutOfRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "move slot out of range: P{} {} (moves={}; jpoke: resolve_move_at IndexError)",
            self.seat,
            self.cmd.name(),
            self.len
        )
    }
}

impl std::error::Error for MoveSlotOutOfRange {}

/// panic のペイロード → 文字列 (`&str` / `String` / `MoveSlotOutOfRange`)。
pub fn panic_message(p: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = p.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = p.downcast_ref::<String>() {
        s.clone()
    } else if let Some(e) = p.downcast_ref::<MoveSlotOutOfRange>() {
        e.to_string()
    } else {
        "panic".to_string()
    }
}
