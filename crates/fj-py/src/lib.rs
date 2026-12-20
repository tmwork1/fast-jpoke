//! fast-jpoke の PyO3 バインディング (`fast_jpoke._native`)。

// PyO3 のコンストラクタは Python のキーワード引数をそのまま並べる。
#![allow(clippy::too_many_arguments)]

use pyo3::prelude::*;

mod battle;
mod convert;
mod data;
mod diff;
mod errors;
mod lethal;
mod search;
mod sim;

/// ネイティブ拡張のバージョン。
#[pyfunction]
fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// `fast_jpoke._native` モジュール。
#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(version, m)?)?;
    m.add_function(wrap_pyfunction!(diff::run_diff_scenario, m)?)?;
    m.add_function(wrap_pyfunction!(diff::run_observe_scenario, m)?)?;
    errors::register(m)?;
    data::register(m)?;
    battle::register(m)?;
    search::register(m)?;
    sim::register(m)?;
    lethal::register(m)?;
    Ok(())
}
