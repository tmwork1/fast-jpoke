//! `sim_eval_many` / `SimOutcome` (PHASE4_5 §3.2)。所有: S5-PY。GIL 解放。
#![allow(unused_variables, dead_code)] // 実装時に外す

use fj_search::SimOutcome;
use pyo3::prelude::*;

/// status: "ok"|"unsupported"|"invalid_command"|"panic", winner, turns, top_calls, blind_calls, seconds, message, trace。
#[pyclass(name = "SimOutcome", module = "fast_jpoke", frozen)]
pub struct PySimOutcome {
    pub inner: SimOutcome,
}

#[pymethods]
impl PySimOutcome {
    #[getter]
    fn status(&self) -> String {
        todo!("S5-PY")
    }
    #[getter]
    fn winner(&self) -> Option<u8> {
        self.inner.winner
    }
    #[getter]
    fn turns(&self) -> i32 {
        self.inner.turns
    }
    #[getter]
    fn top_calls(&self) -> (u32, u32) {
        (self.inner.top_calls[0], self.inner.top_calls[1])
    }
    #[getter]
    fn blind_calls(&self) -> (u32, u32) {
        (self.inner.blind_calls[0], self.inner.blind_calls[1])
    }
    #[getter]
    fn seconds(&self) -> f64 {
        self.inner.nanos as f64 * 1e-9
    }
    #[getter]
    fn message(&self) -> Option<String> {
        todo!("S5-PY")
    }
    /// trace=True 時の `[(turn, seat, {cmd: score}, cmd)]`。
    #[getter]
    fn trace(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        todo!("S5-PY")
    }
}

/// jobs: `(team0, team1, sel0, sel1, pol0, pol1, seed)` の列 (席順)。deadline (perf_counter 秒) 超過分は None。
#[pyfunction]
#[pyo3(signature = (jobs, *, max_turns = 100, threads = None, deadline = None, trace = false))]
pub fn sim_eval_many(
    py: Python<'_>,
    jobs: &Bound<'_, PyAny>,
    max_turns: i32,
    threads: Option<usize>,
    deadline: Option<f64>,
    trace: bool,
) -> PyResult<Vec<Option<PySimOutcome>>> {
    todo!("S5-PY")
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    todo!("S5-PY")
}
