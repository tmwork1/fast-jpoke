//! `SearchConfig` / `ProbeResult` / `BotParams` / `BotPolicy` (PHASE4_5 §3.2)。所有: S5-PY。
#![allow(unused_variables, dead_code)] // 実装時に外す

use std::collections::HashMap;
use std::sync::Arc;

use fj_search::{BotParams, BotPolicy, ProbeResult, SearchConfig};
use pyo3::prelude::*;

/// frozen。`threads=None` = 逐次。
#[pyclass(name = "SearchConfig", module = "fast_jpoke", frozen)]
pub struct PySearchConfig {
    pub inner: SearchConfig,
}

#[pymethods]
impl PySearchConfig {
    #[new]
    #[pyo3(signature = (*, max_depth = 2, time_limit = Some(1.5), growth = 100.0, max_nodes = None,
                        damage_roll = "average", accuracy_fix_threshold = Some(1),
                        opp_worst_weight = 1.0, win_value = 100.0, eval_boost_w = 0.0,
                        eval_status_w = 0.0, interrupt = "nested", threads = None))]
    fn new(
        max_depth: u8,
        time_limit: Option<f64>,
        growth: f64,
        max_nodes: Option<u64>,
        damage_roll: &str,
        accuracy_fix_threshold: Option<i32>,
        opp_worst_weight: f64,
        win_value: f64,
        eval_boost_w: f64,
        eval_status_w: f64,
        interrupt: &str,
        threads: Option<usize>,
    ) -> PyResult<Self> {
        todo!("S5-PY")
    }
}

/// `scores: dict[str, float]` (挿入順), `depth`, `nodes`, `depth_seconds`, `aborted_depth`。
#[pyclass(name = "ProbeResult", module = "fast_jpoke", frozen)]
pub struct PyProbeResult {
    pub inner: ProbeResult,
}

#[pymethods]
impl PyProbeResult {
    #[getter]
    fn scores(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        todo!("S5-PY")
    }
    #[getter]
    fn depth(&self) -> u8 {
        self.inner.depth_done
    }
    #[getter]
    fn nodes(&self) -> u64 {
        self.inner.nodes
    }
    #[getter]
    fn depth_seconds(&self) -> Vec<f64> {
        self.inner.depth_secs.to_vec()
    }
    #[getter]
    fn aborted_depth(&self) -> Option<u8> {
        self.inner.aborted_depth
    }
}

/// `BotParams(switch_ohko_penalty, mega_bonus, ability_immune: Mapping[str, str])`。
#[pyclass(name = "BotParams", module = "fast_jpoke", frozen)]
pub struct PyBotParams {
    pub inner: BotParams,
}

#[pymethods]
impl PyBotParams {
    #[new]
    #[pyo3(signature = (*, switch_ohko_penalty, mega_bonus, ability_immune))]
    fn new(
        switch_ohko_penalty: f64,
        mega_bonus: f64,
        ability_immune: HashMap<String, String>,
    ) -> PyResult<Self> {
        todo!("S5-PY")
    }
}

/// `BotPolicy(builds, belief, params, search=None, kind="bot")`。belief は Python で作った `by`。
#[pyclass(name = "BotPolicy", module = "fast_jpoke", frozen)]
pub struct PyBotPolicy {
    pub inner: Arc<BotPolicy>,
}

#[pymethods]
impl PyBotPolicy {
    #[new]
    #[pyo3(signature = (builds, belief, params, search = None, kind = "bot"))]
    fn new(
        builds: &Bound<'_, PyAny>,
        belief: Option<&Bound<'_, PyAny>>,
        params: &PyBotParams,
        search: Option<&PySearchConfig>,
        kind: &str,
    ) -> PyResult<Self> {
        todo!("S5-PY")
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    todo!("S5-PY")
}
