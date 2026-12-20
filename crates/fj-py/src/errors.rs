//! 例外 (PHASE4_5 §3.2-3.3)。所有: S5-PY。
//!
//! jpoke と同じく `UnknownNameError`/`InvalidCommandError` は ValueError、`EngineError` は RuntimeError も継承させる
//! (create_exception! は単一継承なので、多重継承は `register` で `PyErr::new_type` 等を使うか Python 側で定義する)。
#![allow(unused_variables, dead_code)] // 実装時に外す

use fj_core::InvalidCommand;
use pyo3::prelude::*;

pyo3::create_exception!(fast_jpoke, FastJpokeError, pyo3::exceptions::PyException);
pyo3::create_exception!(fast_jpoke, UnknownNameError, FastJpokeError);
pyo3::create_exception!(fast_jpoke, InvalidCommandError, FastJpokeError);
pyo3::create_exception!(fast_jpoke, EngineError, FastJpokeError);

/// 名前解決失敗 (kind = "species"/"move"/"item"/"ability"/"nature"/"type"/"field")。
pub fn unknown_name(kind: &str, name: &str) -> PyErr {
    todo!("S5-PY")
}

/// jpoke `InvalidCommandError` 相当 (fj-core `Battle::try_step` / fj-search `SearchError::InvalidCommand`)。
pub fn invalid_command(e: InvalidCommand) -> PyErr {
    todo!("S5-PY")
}

/// 全エントリ共通: `f` を catch_unwind し、panic を `EngineError` (メッセージに seed/turn) に変換する。
pub fn catch_engine<R>(seed: u32, turn: i32, f: impl FnOnce() -> PyResult<R>) -> PyResult<R> {
    todo!("S5-PY")
}

/// 例外クラスをモジュールに登録する。
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    todo!("S5-PY")
}
