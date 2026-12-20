//! ログ (DESIGN §5, `core/event_logger.py`, `core/battle.py:1871-1903`)。型は契約、本体は P2-F。
//!
//! 挙動に影響する部分 (`seq`, `last_code`) は常時保持。全文 (`entries`) は実行時フラグで有効化。

pub mod payload;

pub use payload::{Payload, ReasonStr};

use fj_data::Species;

use crate::state::{Battle, MonRef};

/// jpoke `LogCode` (`enums/logcode.py`, 定義順)。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LogCode {
    GameStarted,
    GameWon,
    GameLost,
    SwitchedIn,
    SwitchedOut,
    ActionBlocked,
    PpConsumed,
    MoveFailed,
    MoveReflected,
    MoveMissed,
    MoveImmuned,
    MoveRevealed,
    CriticalHit,
    HpChanged,
    HealBlocked,
    StatChanged,
    StatChangeBlocked,
    AbilityTriggered,
    AbilityEffectEnded,
    ItemTriggered,
    ItemGained,
    ItemLost,
    ItemRevealed,
    AilmentApplied,
    AilmentRemoved,
    AilmentPrevented,
    VolatileImmune,
    VolatileApplied,
    VolatileRemoved,
    VolatileDisplay,
    VolatilePrevented,
    ProtectSucceeded,
    ProtectFailed,
    SubstituteHit,
    FieldStarted,
    FieldStacked,
    FieldEnded,
    /// jpoke の綴りのまま `TERASALLIZED`。
    Terasallized,
    MegaEvolved,
}

impl LogCode {
    /// jpoke のメンバー名 (`"GAME_STARTED"` 等)。
    pub fn name(self) -> &'static str {
        todo!("P2-F: enums/logcode.py の名前 ({self:?})")
    }
}

/// `add_event_log(source, ...)` の source (`core/battle.py:1871-1889`)。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LogSrc {
    /// 席 index (pokemon=None)。
    Seat(u8),
    /// ポケモン (idx = 所属席, pokemon = 呼び出し時の `mon.name` = 現フォルム)。
    Mon(MonRef),
}

/// `core/event_logger.py:24-70` EventLog。
#[derive(Clone, Debug)]
pub struct EventLog {
    pub seq: u32,
    pub turn: i32,
    pub idx: u8,
    pub code: LogCode,
    pub payload: Payload,
    pub pokemon: Option<Species>,
}

/// `EventLogger` + 常時保持部分。`entries=None` で全文ログ無効 (clone コスト 0)。
#[derive(Clone, Debug, Default)]
pub struct LogSink {
    pub seq: u32,
    pub last_code: Option<LogCode>,
    pub entries: Option<Vec<EventLog>>,
}

impl Battle {
    /// `add_event_log` (`core/battle.py:1871-1889`)。無効時も seq / last_code は更新する。
    pub fn log(&mut self, src: LogSrc, code: LogCode, payload: Payload) {
        todo!("P2-F: core/battle.py:1871 ({src:?} {code:?} {payload:?})")
    }
    /// 全文ログの有効/無効 (DESIGN §5)。
    pub fn set_logging(&mut self, on: bool) {
        todo!("P2-F ({on})")
    }
    /// `get_event_logs(turn)` 相当 (`core/battle.py:1890`)。turn=None は全件。
    pub fn event_logs(&self, turn: Option<i32>) -> Vec<&EventLog> {
        todo!("P2-F: core/battle.py:1890 ({turn:?})")
    }
}

impl EventLog {
    /// jpoke `EventLog.to_dict()` (`core/event_logger.py:56`) と同じ JSON (名前は日本語)。
    pub fn to_json(&self) -> String {
        todo!("P2-F: core/event_logger.py:56")
    }
}
