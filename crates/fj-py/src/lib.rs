//! fast-jpoke の PyO3 バインディング (`fast_jpoke._native`)。

use pyo3::prelude::*;

// Phase 4/5 で使用する。
use fj_search as _;

/// ネイティブ拡張のバージョン。
#[pyfunction]
fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// `fast_jpoke._native` モジュール。
#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(version, m)?)?;
    Ok(())
}
