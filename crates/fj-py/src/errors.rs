//! 例外 (PHASE4_5 §3.2-3.3)。所有: S5-PY。
//!
//! jpoke と同じく `UnknownNameError`/`InvalidCommandError` は ValueError、`EngineError` は RuntimeError も継承させる。
//! `create_exception!` は単一継承なので、`type(name, bases, dict)` で多重継承クラスを作り `PyOnceLock` に保持する
//! (register 前に送出されても遅延生成される)。
//!
//! panic フック: fj-* クレート内の panic は catch_unwind で例外に変換されるので、既定フックの stderr 出力を抑止する
//! (環境変数 `FAST_JPOKE_PANIC_TRACE` があれば従来どおり出力)。
use std::panic::{catch_unwind, AssertUnwindSafe};

use fj_core::{InvalidCommand, MoveSlotOutOfRange};
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyDict, PyTuple, PyType};

/// 例外クラス `[FastJpokeError, UnknownNameError, InvalidCommandError, EngineError, MoveIndexError]` (添字は `Kind`)。
static TYPES: PyOnceLock<[Py<PyType>; 5]> = PyOnceLock::new();

#[derive(Clone, Copy)]
enum Kind {
    UnknownName = 1,
    InvalidCommand = 2,
    Engine = 3,
    MoveIndex = 4,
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

fn types(py: Python<'_>) -> PyResult<&[Py<PyType>; 5]> {
    TYPES.get_or_try_init(py, || {
        let exc = py.get_type::<pyo3::exceptions::PyException>();
        let value = py.get_type::<pyo3::exceptions::PyValueError>();
        let runtime = py.get_type::<pyo3::exceptions::PyRuntimeError>();
        let index = py.get_type::<pyo3::exceptions::PyIndexError>();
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
        let e = engine.bind(py).clone();
        let move_index = make_type(
            py,
            "MoveIndexError",
            PyTuple::new(py, [e.into_any(), index.into_any()])?,
            "技スロット範囲外 (jpoke `resolve_move_at` の IndexError 相当)。EngineError かつ IndexError。",
        )?;
        Ok([base, unknown, invalid, engine, move_index])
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

/// 技スロット範囲外 → `MoveIndexError` (EngineError + IndexError。jpoke は IndexError)。
pub fn move_index(e: MoveSlotOutOfRange) -> PyErr {
    new_err(Kind::MoveIndex, e.to_string())
}

use fj_core::panic_message;

/// 全エントリ共通: `f` を catch_unwind し、panic を `EngineError` (メッセージに seed/turn) に変換する。
pub fn catch_engine<R>(seed: u32, turn: i32, f: impl FnOnce() -> PyResult<R>) -> PyResult<R> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(p) => match p.downcast_ref::<MoveSlotOutOfRange>() {
            Some(e) => Err(new_err(
                Kind::MoveIndex,
                format!("{e} (seed={seed}, turn={turn})"),
            )),
            None => Err(engine(format!(
                "{} (seed={seed}, turn={turn})",
                panic_message(&*p)
            ))),
        },
    }
}

/// fj-* クレート内の panic (catch_unwind で例外に変換される) の stderr 出力を抑止するフックを 1 度だけ入れる。
/// それ以外の panic と `FAST_JPOKE_PANIC_TRACE` 設定時は元のフックに委ねる。
fn install_panic_hook() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let ours = info.payload().is::<MoveSlotOutOfRange>()
                || info.location().is_some_and(|l| {
                    let f = l.file().replace('\\', "/");
                    f.contains("crates/fj-") || f.starts_with("fj-")
                });
            if !ours || std::env::var_os("FAST_JPOKE_PANIC_TRACE").is_some() {
                prev(info);
            }
        }));
    });
}

/// 例外クラスをモジュールに登録する (panic フックもここで入れる)。
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    install_panic_hook();
    let py = m.py();
    let t = types(py)?;
    for (name, ty) in [
        "FastJpokeError",
        "UnknownNameError",
        "InvalidCommandError",
        "EngineError",
        "MoveIndexError",
    ]
    .into_iter()
    .zip(t.iter())
    {
        m.add(name, ty.bind(py))?;
    }
    Ok(())
}
