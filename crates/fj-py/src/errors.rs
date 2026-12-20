//! 例外 (PHASE4_5 §3.2-3.3)。所有: S5-PY。
//!
//! jpoke と同じく `UnknownNameError`/`InvalidCommandError` は ValueError、`EngineError` は RuntimeError も継承させる。
//! `create_exception!` は単一継承なので、`type(name, bases, dict)` で多重継承クラスを作り `PyOnceLock` に保持する
//! (register 前に送出されても遅延生成される)。
use std::panic::{catch_unwind, AssertUnwindSafe};

use fj_core::InvalidCommand;
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyDict, PyTuple, PyType};

/// 例外クラス `[FastJpokeError, UnknownNameError, InvalidCommandError, EngineError]` (添字は `Kind`)。
static TYPES: PyOnceLock<[Py<PyType>; 4]> = PyOnceLock::new();

#[derive(Clone, Copy)]
enum Kind {
    UnknownName = 1,
    InvalidCommand = 2,
    Engine = 3,
}

fn make_type(
    py: Python<'_>,
    name: &str,
    bases: Bound<'_, PyTuple>,
    doc: &str,
) -> PyResult<Py<PyType>> {
    let d = PyDict::new(py);
    d.set_item("__module__", "fast_jpoke")?;
    d.set_item("__doc__", doc)?;
    let t = py.get_type::<PyType>().call1((name, bases, d))?;
    Ok(t.cast_into::<PyType>()?.unbind())
}

fn types(py: Python<'_>) -> PyResult<&[Py<PyType>; 4]> {
    TYPES.get_or_try_init(py, || {
        let exc = py.get_type::<pyo3::exceptions::PyException>();
        let value = py.get_type::<pyo3::exceptions::PyValueError>();
        let runtime = py.get_type::<pyo3::exceptions::PyRuntimeError>();
        let base = make_type(
            py,
            "FastJpokeError",
            PyTuple::new(py, [exc])?,
            "fast-jpoke の例外の基底。",
        )?;
        let b = base.bind(py).clone();
        let unknown = make_type(
            py,
            "UnknownNameError",
            PyTuple::new(py, [b.clone(), value.clone()])?,
            "名前解決失敗 (種族/技/道具/特性/性格/タイプ/場/コマンド)。",
        )?;
        let invalid = make_type(
            py,
            "InvalidCommandError",
            PyTuple::new(py, [b.clone(), value])?,
            "jpoke InvalidCommandError 相当 (合法手でないコマンド)。",
        )?;
        let engine = make_type(
            py,
            "EngineError",
            PyTuple::new(py, [b, runtime])?,
            "エンジン内部エラー (Rust panic を変換したもの。メッセージに seed/turn)。",
        )?;
        Ok([base, unknown, invalid, engine])
    })
}

fn new_err(kind: Kind, msg: String) -> PyErr {
    Python::attach(|py| match types(py) {
        Ok(t) => PyErr::from_type(t[kind as usize].bind(py).clone(), msg),
        Err(e) => e,
    })
}

/// 名前解決失敗 (kind = "species"/"move"/"item"/"ability"/"nature"/"type"/"field"/"command" 等)。
pub fn unknown_name(kind: &str, name: &str) -> PyErr {
    new_err(Kind::UnknownName, format!("不明な{kind}名: {name:?}"))
}

/// jpoke `InvalidCommandError` 相当 (fj-core `Battle::try_step` / fj-search `SearchError::InvalidCommand`)。
pub fn invalid_command(e: InvalidCommand) -> PyErr {
    new_err(Kind::InvalidCommand, e.to_string())
}

/// `EngineError` (panic 以外の内部エラー)。
pub fn engine(msg: impl Into<String>) -> PyErr {
    new_err(Kind::Engine, msg.into())
}

/// panic のペイロード → 文字列。
pub fn panic_message(p: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = p.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = p.downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown panic".to_string()
    }
}

/// 全エントリ共通: `f` を catch_unwind し、panic を `EngineError` (メッセージに seed/turn) に変換する。
pub fn catch_engine<R>(seed: u32, turn: i32, f: impl FnOnce() -> PyResult<R>) -> PyResult<R> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(p) => Err(engine(format!(
            "{} (seed={seed}, turn={turn})",
            panic_message(&*p)
        ))),
    }
}

/// 例外クラスをモジュールに登録する。
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let t = types(py)?;
    for (name, ty) in [
        "FastJpokeError",
        "UnknownNameError",
        "InvalidCommandError",
        "EngineError",
    ]
    .into_iter()
    .zip(t.iter())
    {
        m.add(name, ty.bind(py))?;
    }
    Ok(())
}
