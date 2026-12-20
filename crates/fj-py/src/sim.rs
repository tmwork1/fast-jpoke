//! `sim_eval_many` / `SimOutcome` (PHASE4_5 §3.2)。所有: S5-PY。GIL 解放。

use std::sync::Arc;
use std::time::{Duration, Instant};

use fj_search::{SimJob, SimOutcome, SimSide, SimStatus};
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyList;

use crate::battle::extract_team;
use crate::convert;
use crate::errors::catch_engine;
use crate::search::{scores_dict, PyBotPolicy};

/// status: "ok"|"unsupported"|"invalid_command"|"panic", winner, turns, top_calls, blind_calls, seconds, message, trace。
#[pyclass(name = "SimOutcome", module = "fast_jpoke", frozen)]
pub struct PySimOutcome {
    pub inner: SimOutcome,
}

#[pymethods]
impl PySimOutcome {
    #[getter]
    fn status(&self) -> &'static str {
        match self.inner.status {
            SimStatus::Ok => "ok",
            SimStatus::Unsupported => "unsupported",
            SimStatus::InvalidCommand => "invalid_command",
            SimStatus::Panic(_) => "panic",
        }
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
        match &self.inner.status {
            SimStatus::Panic(m) => Some(m.clone()),
            _ => None,
        }
    }
    /// trace=True 時の `[(turn, seat, {cmd: score}, cmd)]` (それ以外は None)。
    #[getter]
    fn trace(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let Some(tr) = &self.inner.trace else {
            return Ok(py.None());
        };
        let out = PyList::empty(py);
        for t in tr {
            out.append((
                t.turn,
                t.seat,
                scores_dict(py, &t.scores)?,
                convert::command_name(t.cmd),
            ))?;
        }
        Ok(out.into_any().unbind())
    }
    fn __repr__(&self) -> String {
        format!(
            "SimOutcome(status={:?}, winner={:?}, turns={})",
            self.status(),
            self.inner.winner,
            self.inner.turns
        )
    }
}

fn selection(obj: &Bound<'_, PyAny>, n: usize) -> PyResult<Vec<u8>> {
    let sel: Vec<u8> = obj.extract()?;
    if sel.is_empty() || sel.len() > n {
        return Err(PyValueError::new_err(format!(
            "selection: 1..{n} 体 ({sel:?})"
        )));
    }
    for (k, &i) in sel.iter().enumerate() {
        if i as usize >= n || sel[..k].contains(&i) {
            return Err(PyValueError::new_err(format!("selection: 不正な添字 {i}")));
        }
    }
    Ok(sel)
}

fn policy(obj: &Bound<'_, PyAny>) -> PyResult<Arc<fj_search::BotPolicy>> {
    let p = obj
        .cast::<PyBotPolicy>()
        .map_err(|_| PyTypeError::new_err("SimJob: 方策は BotPolicy"))?;
    Ok(Arc::clone(&p.get().inner))
}

/// `(team0, team1, sel0, sel1, pol0, pol1, seed)` → SimJob。
fn job(obj: &Bound<'_, PyAny>, max_turns: i32, trace: bool) -> PyResult<SimJob> {
    let xs = convert::sequence_items(obj, "SimJob")?;
    if xs.len() != 7 {
        return Err(PyValueError::new_err(
            "SimJob: (team0, team1, sel0, sel1, pol0, pol1, seed) の 7 要素",
        ));
    }
    let t0 = extract_team(&xs[0])?;
    let t1 = extract_team(&xs[1])?;
    let s0 = selection(&xs[2], t0.mons.len())?;
    let s1 = selection(&xs[3], t1.mons.len())?;
    let side = |team, sel: Vec<u8>, pol| SimSide {
        team,
        selection: sel.into_iter().collect(),
        policy: pol,
    };
    Ok(SimJob {
        sides: [side(t0, s0, policy(&xs[4])?), side(t1, s1, policy(&xs[5])?)],
        seed: xs[6].extract()?,
        max_turns,
        trace,
    })
}

/// jobs: `(team0, team1, sel0, sel1, pol0, pol1, seed)` の列 (席順)。deadline (`time.perf_counter()` 秒) 超過後に
/// 始まるジョブは None。threads=None は rayon 既定プール。1 戦の panic はその戦の status="panic"。GIL 解放。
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
    if threads == Some(0) {
        return Err(PyValueError::new_err("threads: 1 以上"));
    }
    let jobs = convert::sequence_items(jobs, "jobs")?
        .iter()
        .map(|j| job(j, max_turns, trace))
        .collect::<PyResult<Vec<_>>>()?;
    if jobs.is_empty() {
        return Ok(Vec::new());
    }
    let deadline = match deadline {
        None => None,
        Some(d) => {
            let now_pc: f64 = py.import("time")?.call_method0("perf_counter")?.extract()?;
            let now = Instant::now();
            let rest = d - now_pc;
            Some(if rest > 0.0 && rest.is_finite() {
                now + Duration::from_secs_f64(rest)
            } else if rest > 0.0 {
                now + Duration::from_secs(86_400 * 365)
            } else {
                now
            })
        }
    };
    let out = catch_engine(0, 0, || {
        Ok(py.detach(|| fj_search::play_many(&jobs, threads, deadline)))
    })?;
    Ok(out
        .into_iter()
        .map(|o| o.map(|inner| PySimOutcome { inner }))
        .collect())
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PySimOutcome>()?;
    m.add_function(wrap_pyfunction!(sim_eval_many, m)?)?;
    Ok(())
}
