//! ログ (DESIGN §5, `core/event_logger.py`, `core/battle.py:1871-1903`)。型は契約、本体は P2-F。
//!
//! 挙動に影響する部分 (`seq`, `last_code`) は常時保持。全文 (`entries`) は実行時フラグで有効化。

pub mod dump;
pub mod json;
pub mod payload;

pub use payload::{Payload, ReasonStr};

use fj_data::Species;

use crate::state::{Battle, MonRef};

use json::{obj, J};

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

const LOG_CODE_NAMES: [&str; 39] = [
    "GAME_STARTED",
    "GAME_WON",
    "GAME_LOST",
    "SWITCHED_IN",
    "SWITCHED_OUT",
    "ACTION_BLOCKED",
    "PP_CONSUMED",
    "MOVE_FAILED",
    "MOVE_REFLECTED",
    "MOVE_MISSED",
    "MOVE_IMMUNED",
    "MOVE_REVEALED",
    "CRITICAL_HIT",
    "HP_CHANGED",
    "HEAL_BLOCKED",
    "STAT_CHANGED",
    "STAT_CHANGE_BLOCKED",
    "ABILITY_TRIGGERED",
    "ABILITY_EFFECT_ENDED",
    "ITEM_TRIGGERED",
    "ITEM_GAINED",
    "ITEM_LOST",
    "ITEM_REVEALED",
    "AILMENT_APPLIED",
    "AILMENT_REMOVED",
    "AILMENT_PREVENTED",
    "VOLATILE_IMMUNE",
    "VOLATILE_APPLIED",
    "VOLATILE_REMOVED",
    "VOLATILE_DISPLAY",
    "VOLATILE_PREVENTED",
    "PROTECT_SUCCEEDED",
    "PROTECT_FAILED",
    "SUBSTITUTE_HIT",
    "FIELD_STARTED",
    "FIELD_STACKED",
    "FIELD_ENDED",
    "TERASALLIZED",
    "MEGA_EVOLVED",
];

impl LogCode {
    /// jpoke のメンバー名 (`"GAME_STARTED"` 等)。
    pub fn name(self) -> &'static str {
        LOG_CODE_NAMES[self as usize]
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
        let turn = self.turn;
        let states = &self.states;
        self.log.record(turn, code, payload, || match src {
            LogSrc::Seat(s) => (s, None),
            LogSrc::Mon(r) => (
                r.seat(),
                Some(states[r.seat() as usize].team[r.idx() as usize].name()),
            ),
        });
    }
    /// 全文ログの有効/無効 (DESIGN §5)。
    pub fn set_logging(&mut self, on: bool) {
        self.log.set_enabled(on);
    }
    /// `get_event_logs(turn)` 相当 (`core/battle.py:1890-1903`)。turn=None は**現在のターン** (jpoke と同じ)。
    /// jpoke は席ごとの dict だが、ここは記録順の平坦なリスト (席は `EventLog::idx`)。全件は `log.entries()`。
    pub fn event_logs(&self, turn: Option<i32>) -> Vec<&EventLog> {
        self.log.filter(Some(turn.unwrap_or(self.turn)))
    }
}

impl EventLog {
    /// jpoke `EventLog.to_dict()` (`core/event_logger.py:56`) と同じ JSON (名前は日本語)。
    pub fn to_json(&self) -> String {
        self.to_j().dump(false)
    }

    /// `to_dict()` の JSON 値。
    pub fn to_j(&self) -> J {
        obj([
            ("seq", J::Int(self.seq as i64)),
            ("turn", J::Int(self.turn as i64)),
            ("idx", J::Int(self.idx as i64)),
            ("log", self.code.name().into()),
            ("payload", self.payload.to_j()),
            ("pokemon", self.pokemon.map(|p| p.name()).into()),
        ])
    }

    /// 差分テストの正規化 1 行 (`tests/diff/normalize.py` `_log_str`):
    /// `idx|LogCode名|pokemon|payload(JSON, sort_keys)`。
    pub fn diff_line(&self) -> String {
        let payload = match self.payload {
            Payload::None => String::new(),
            ref p => p.to_j().dump(true),
        };
        format!(
            "{}|{}|{}|{}",
            self.idx,
            self.code.name(),
            self.pokemon.map_or("", |p| p.name()),
            payload
        )
    }
}

impl LogSink {
    /// 1 件記録する。seq / last_code は常に更新し、全文は有効時のみ (`who` も有効時のみ評価)。
    #[inline]
    pub fn record(
        &mut self,
        turn: i32,
        code: LogCode,
        payload: Payload,
        who: impl FnOnce() -> (u8, Option<Species>),
    ) {
        let seq = self.seq;
        self.seq += 1;
        self.last_code = Some(code);
        if let Some(entries) = self.entries.as_mut() {
            let (idx, pokemon) = who();
            entries.push(EventLog {
                seq,
                turn,
                idx,
                code,
                payload,
                pokemon,
            });
        }
    }

    /// 全文ログの有効/無効。無効化で既存の全文は捨てる。
    pub fn set_enabled(&mut self, on: bool) {
        match (on, self.entries.is_some()) {
            (true, false) => self.entries = Some(Vec::new()),
            (false, true) => self.entries = None,
            _ => {}
        }
    }

    /// 全文 (無効時は空)。
    pub fn entries(&self) -> &[EventLog] {
        self.entries.as_deref().unwrap_or(&[])
    }

    /// turn=None は全件。
    pub fn filter(&self, turn: Option<i32>) -> Vec<&EventLog> {
        self.entries()
            .iter()
            .filter(|e| turn.is_none_or(|t| e.turn == t))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::StatDelta;
    use crate::state::{HpReason, Stat};
    use fj_data::Move;

    #[test]
    fn log_code_names() {
        assert_eq!(LogCode::GameStarted.name(), "GAME_STARTED");
        assert_eq!(LogCode::CriticalHit.name(), "CRITICAL_HIT");
        assert_eq!(LogCode::Terasallized.name(), "TERASALLIZED");
        assert_eq!(LogCode::MegaEvolved.name(), "MEGA_EVOLVED");
    }

    #[test]
    fn sink_off_keeps_seq_and_last_code() {
        let mut s = LogSink::default();
        let mut called = false;
        s.record(1, LogCode::HpChanged, Payload::None, || {
            called = true;
            (0, None)
        });
        assert!(!called, "無効時は who を評価しない");
        assert_eq!((s.seq, s.last_code), (1, Some(LogCode::HpChanged)));
        assert!(s.entries().is_empty());
        s.set_enabled(true);
        s.record(2, LogCode::MoveMissed, Payload::None, || (1, None));
        s.record(3, LogCode::GameWon, Payload::None, || (0, None));
        assert_eq!(s.entries().len(), 2);
        assert_eq!(s.entries()[0].seq, 1);
        assert_eq!(s.filter(Some(3)).len(), 1);
        assert_eq!(s.filter(None).len(), 2);
        s.set_enabled(false);
        assert!(s.entries.is_none());
    }

    #[test]
    fn to_json_and_diff_line() {
        let mut stats = StatDelta::new();
        stats.push((Stat::Spe, 1));
        stats.push((Stat::Atk, -1));
        let e = EventLog {
            seq: 4,
            turn: 2,
            idx: 1,
            code: LogCode::StatChanged,
            payload: Payload::StatChange {
                stats,
                source: Some(Species::from_name("ピカチュウ").unwrap()),
                reason: ReasonStr::StatReason(crate::state::StatReason::Intimidate),
            },
            pokemon: Some(Species::from_name("コイキング").unwrap()),
        };
        // python: json.dumps(log.to_dict(), ensure_ascii=False)
        assert_eq!(
            e.to_json(),
            r#"{"seq": 4, "turn": 2, "idx": 1, "log": "STAT_CHANGED", "payload": {"display_reason": "いかく", "stats": {"spe": 1, "atk": -1}, "source": "ピカチュウ"}, "pokemon": "コイキング"}"#
        );
        assert_eq!(
            e.diff_line(),
            r#"1|STAT_CHANGED|コイキング|{"display_reason": "いかく", "source": "ピカチュウ", "stats": {"atk": -1, "spe": 1}}"#
        );
        let h = EventLog {
            seq: 0,
            turn: 1,
            idx: 0,
            code: LogCode::HpChanged,
            payload: Payload::HpChange {
                value: -10,
                hp: 90,
                max_hp: 100,
                source: None,
                internal_reason: HpReason::MoveDamage,
            },
            pokemon: None,
        };
        assert_eq!(
            h.diff_line(),
            r#"0|HP_CHANGED||{"display_reason": "", "hp": 90, "internal_reason": "move_damage", "max_hp": 100, "source": null, "value": -10}"#
        );
        let f = Payload::Failure {
            mv: Some(Move::from_name("はねる").unwrap()),
            reason: ReasonStr::Static("タイプ無効"),
        };
        assert_eq!(
            f.to_j().dump(true),
            r#"{"display_reason": "タイプ無効", "move": "はねる"}"#
        );
    }
}
