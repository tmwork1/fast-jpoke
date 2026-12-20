//! `fast_jpoke.data` と mega API (PHASE4_5 §3.2)。所有: S5-PY。GIL 保持のまま (軽量)。
#![allow(unused_variables, dead_code)] // 実装時に外す

use std::collections::HashMap;

use pyo3::prelude::*;

/// bot `resolve_species` と同規則 (完全一致 → 括弧除去 → base+"(" 前方一致の最初 (POKEDEX 順) → そのまま)。
#[pyfunction]
pub fn resolve_species(name: &str) -> String {
    todo!("S5-PY")
}

/// `{"types": [...], "base": [6], "abilities": [...], "weight": float}`。
#[pyfunction]
pub fn species(py: Python<'_>, name: &str) -> PyResult<Py<PyAny>> {
    todo!("S5-PY")
}

/// `{"type","category","power","accuracy"(None 可),"pp","priority"}`。
#[pyfunction(name = "move")]
pub fn move_(py: Python<'_>, name: &str) -> PyResult<Py<PyAny>> {
    todo!("S5-PY")
}

/// jpoke `get_type_effectiveness` と同値。
#[pyfunction]
pub fn type_effectiveness(atk: &str, defs: Vec<String>) -> PyResult<f64> {
    todo!("S5-PY")
}

/// kind: "species"|"move"|"item"|"ability"|"nature"。
#[pyfunction]
pub fn is_known(kind: &str, name: &str) -> PyResult<bool> {
    todo!("S5-PY")
}

/// jpoke `MEGA_STONES` 互換 `{stone: {base: mega}}`。
#[pyfunction]
pub fn mega_stones() -> HashMap<String, HashMap<String, String>> {
    todo!("S5-PY")
}

/// jpoke `get_mega_base` と同値 (`(base, stone)` または None)。
#[pyfunction]
pub fn get_mega_base(mega_name: &str) -> Option<(String, String)> {
    todo!("S5-PY")
}

/// jpoke `get_mega_forms` と同値 (`{stone: mega}`)。`loose=True`: 括弧なし名で未登録なら
/// `strip_form(base)==name` の全フォルムの和 (指揮者決定 7)。
#[pyfunction]
#[pyo3(signature = (name, *, loose = false))]
pub fn get_mega_forms(name: &str, loose: bool) -> HashMap<String, String> {
    todo!("S5-PY")
}

/// `fast_jpoke._native.data` サブモジュールと top-level の mega API を登録する。
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    todo!("S5-PY")
}
