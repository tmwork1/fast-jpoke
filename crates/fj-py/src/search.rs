//! `SearchConfig` / `ProbeResult` / `BotParams` / `BotPolicy` (PHASE4_5 §3.2)。所有: S5-PY。

use std::sync::Arc;
use std::time::Duration;

use fj_core::{CriticalMode, InvalidCommand};
use fj_search::{
    matrix_game, Aggregate, BotParams, BotPolicy, ChanceExpect, CmdKindMask, FvParams, InnerValue,
    InterruptMode, PolicyKind, ProbeResult, Scores, SearchConfig, SearchError, SimOverrides,
    Threads,
};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDict;

use crate::battle::extract_team;
use crate::{convert, errors};

fn bad(msg: impl Into<String>) -> PyErr {
    PyValueError::new_err(msg.into())
}

/// 価値関数の特徴量の版の番号 → `Version` (未知の版は ValueError)。
pub fn feature_version(n: u32) -> PyResult<fj_search::value_net::Version> {
    fj_search::value_net::Version::from_number(n)
        .ok_or_else(|| bad(format!("特徴量の版 {n} は無い (1 か 2)")))
}

/// 価値関数の特徴量の名前 (陣営あたり。`Battle.vf_samples` の並び)。
#[pyfunction]
#[pyo3(signature = (version = 1))]
fn value_feature_names(version: u32) -> PyResult<Vec<&'static str>> {
    Ok(feature_version(version)?.names())
}

/// `{"FV_HORIZON": 3.0, ...}` (bot の TUNABLE 名) → `FvParams` (無いキーは既定、未知のキーは ValueError)。
pub fn fv_params_from(m: Option<&Bound<'_, PyAny>>) -> PyResult<FvParams> {
    let mut p = FvParams::default();
    if let Some(m) = m.filter(|m| !m.is_none()) {
        for (k, v) in convert::mapping_items(m)? {
            let k: String = k.extract()?;
            if !p.set(&k, v.extract::<f64>()?) {
                return Err(bad(format!("fv_params: 未知のキー {k:?}")));
            }
        }
    }
    Ok(p)
}

/// fj-search のエラー → Python 例外。
pub fn search_err(e: SearchError) -> PyErr {
    match e {
        SearchError::InvalidCommand { seat, cmd } => {
            errors::invalid_command(InvalidCommand { seat, cmd })
        }
        SearchError::Config(m) => bad(m),
        SearchError::Engine(m) => errors::engine(m),
        SearchError::MoveSlot(e) => errors::move_index(e),
    }
}

/// `Scores` → `{cmd 名: score}` (挿入順)。
pub fn scores_dict<'py>(py: Python<'py>, s: &Scores) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    for (c, v) in s.0.iter() {
        d.set_item(convert::command_name(*c), *v)?;
    }
    Ok(d)
}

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
                        eval_status_w = 0.0, interrupt = "nested", threads = None,
                        fv_w = 0.0, fv_params = None, inner_nash_k = None, inner_center = 0.0, inner_worst_w = 0.0,
                        inner_iters = 100, collect_matrix = false, prune = false,
                        vf_w = 0.0, vf_path = None, root_adj = None,
                        critical_mode = None, effect_chance_threshold = None, chance_k = None, chance_center = 0.0,
                        common_rng = false, likely_events = false, root_commands = None))]
    #[allow(clippy::too_many_arguments)]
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
        fv_w: f64,
        fv_params: Option<&Bound<'_, PyAny>>,
        inner_nash_k: Option<f64>,
        inner_center: f64,
        inner_worst_w: f64,
        inner_iters: u32,
        collect_matrix: bool,
        prune: bool,
        vf_w: f64,
        vf_path: Option<&str>,
        root_adj: Option<std::collections::HashMap<String, f64>>,
        critical_mode: Option<&str>,
        effect_chance_threshold: Option<f64>,
        chance_k: Option<f64>,
        chance_center: f64,
        common_rng: bool,
        likely_events: bool,
        root_commands: Option<Vec<String>>,
    ) -> PyResult<Self> {
        let vf = match vf_path {
            Some(p) if vf_w != 0.0 => Some(fj_search::ValueNet::load(p).map_err(bad)?),
            None if vf_w != 0.0 => return Err(bad("vf_w != 0 には vf_path が必要")),
            _ => None,
        };
        let fv = fv_params_from(fv_params)?;
        if !(1..=8).contains(&max_depth) {
            return Err(bad(format!("max_depth: 1..8 ({max_depth})")));
        }
        let time_limit = match time_limit {
            None => None,
            Some(t) if t.is_finite() && t >= 0.0 => Some(Duration::from_secs_f64(t)),
            Some(t) => return Err(bad(format!("time_limit: 0 以上の有限値 ({t})"))),
        };
        let interrupt = match interrupt {
            "fallback" => InterruptMode::Fallback,
            "nested" => InterruptMode::Nested,
            _ => {
                return Err(bad(format!(
                    "interrupt: \"fallback\"|\"nested\" ({interrupt:?})"
                )))
            }
        };
        let critical_mode = match critical_mode {
            None => None,
            Some("normal") => Some(CriticalMode::Normal),
            Some("always") => Some(CriticalMode::Always),
            Some("guaranteed_only") => Some(CriticalMode::GuaranteedOnly),
            Some(m) => {
                return Err(bad(format!(
                    "critical_mode: \"normal\"|\"always\"|\"guaranteed_only\" ({m:?})"
                )))
            }
        };
        let threads = match threads {
            None => Threads::Sequential,
            Some(0) => return Err(bad("threads: 1 以上")),
            Some(n) => Threads::Rayon(n),
        };
        if matches!(threads, Threads::Rayon(_)) && max_nodes.is_some() {
            return Err(bad("max_nodes は逐次 (threads=None) のみ"));
        }
        Ok(PySearchConfig {
            inner: SearchConfig {
                max_depth,
                time_limit,
                growth,
                max_nodes,
                sim: SimOverrides {
                    damage_roll: Some(convert::damage_roll(damage_roll)?),
                    accuracy_fix_threshold: Some(accuracy_fix_threshold),
                    critical_mode,
                    effect_chance_threshold: effect_chance_threshold.map(Some),
                    likely_events,
                },
                common_rng,
                aggregate: Aggregate::from_weight(opp_worst_weight, win_value),
                boost_w: eval_boost_w,
                status_w: eval_status_w,
                interrupt,
                threads,
                fv_w,
                fv,
                inner: match inner_nash_k {
                    None => InnerValue::MaxMin,
                    Some(k) if k.is_finite() && k > 0.0 => InnerValue::Nash {
                        k,
                        center: inner_center,
                        worst_w: inner_worst_w,
                        iters: inner_iters,
                    },
                    Some(k) => return Err(bad(format!("inner_nash_k: 正の有限値 ({k})"))),
                },
                collect_matrix,
                prune,
                root_adj: root_adj
                    .map(|d| {
                        d.iter()
                            .map(|(k, v)| Ok((convert::command(k)?, *v)))
                            .collect::<PyResult<Vec<_>>>()
                    })
                    .transpose()?,
                root_commands: root_commands
                    .map(|v| {
                        v.iter()
                            .map(|k| convert::command(k))
                            .collect::<PyResult<_>>()
                    })
                    .transpose()?,
                chance: match chance_k {
                    None => None,
                    Some(k) if k.is_finite() && k > 0.0 && chance_center.is_finite() => {
                        Some(ChanceExpect {
                            k,
                            center: chance_center,
                        })
                    }
                    Some(k) => return Err(bad(format!("chance_k: 正の有限値 ({k})"))),
                },
                vf_w,
                vf,
            },
        })
    }

    /// 学習した価値関数の logit (`Battle.leaf_samples` の特徴量と生の盤面から。検査用)。
    fn vf_logit(&self, me: Vec<f32>, op: Vec<f32>, ids: Vec<u16>, num: Vec<f32>) -> PyResult<f32> {
        use fj_search::value_net::{RAW_GLOBAL, RAW_IDS, RAW_MON};
        let net = self.inner.vf.as_ref().ok_or_else(|| bad("vf_w = 0"))?;
        let n = net.version().n_side();
        if me.len() != n || op.len() != n {
            return Err(bad("特徴量の数が違う"));
        }
        if ids.len() != 6 * RAW_IDS || num.len() != 6 * RAW_MON + RAW_GLOBAL {
            return Err(bad("生の盤面の数が違う"));
        }
        Ok(net.logit_raw(&me, &op, Some(&(ids, num))))
    }

    /// 学習した価値関数の値 (`Battle.vf_samples` の (自分, 相手) の特徴量から。検査用)。
    fn vf_value(&self, me: Vec<f32>, op: Vec<f32>) -> PyResult<f64> {
        let net = self.inner.vf.as_ref().ok_or_else(|| bad("vf_w = 0"))?;
        let n = net.version().n_side();
        if me.len() != n || op.len() != n {
            return Err(bad("特徴量の数が違う"));
        }
        Ok(net.value(&me, &op))
    }

    #[getter]
    fn max_depth(&self) -> u8 {
        self.inner.max_depth
    }
    #[getter]
    fn time_limit(&self) -> Option<f64> {
        self.inner.time_limit.map(|d| d.as_secs_f64())
    }
    #[getter]
    fn growth(&self) -> f64 {
        self.inner.growth
    }
    #[getter]
    fn max_nodes(&self) -> Option<u64> {
        self.inner.max_nodes
    }
    #[getter]
    fn interrupt(&self) -> &'static str {
        match self.inner.interrupt {
            InterruptMode::Fallback => "fallback",
            InterruptMode::Nested => "nested",
        }
    }
    #[getter]
    fn fv_w(&self) -> f64 {
        self.inner.fv_w
    }
    #[getter]
    fn threads(&self) -> Option<usize> {
        match self.inner.threads {
            Threads::Sequential => None,
            Threads::Rayon(n) => Some(n),
        }
    }
    fn __repr__(&self) -> String {
        format!("SearchConfig({:?})", self.inner)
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
        Ok(scores_dict(py, &self.inner.scores)?.into_any().unbind())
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
    /// `fv_w != 0` のとき depth 1 の根の子での Φ の増分 `{cmd 名: 値}` (bot `fv_out`)。それ以外は空。
    #[getter]
    fn fv_delta(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let d = PyDict::new(py);
        for (c, v) in self.inner.fv_delta.iter() {
            d.set_item(convert::command_name(*c), *v)?;
        }
        Ok(d.into_any().unbind())
    }
    /// `collect_matrix=True` のとき `(自分の手, 相手の手, 行ごとの評価値)`、それ以外は None。`scores` と同じ深さ。
    #[getter]
    #[allow(clippy::type_complexity)]
    fn matrix(&self) -> Option<(Vec<String>, Vec<String>, Vec<Vec<f64>>)> {
        let m = self.inner.matrix.as_ref()?;
        let names = |cs: &[fj_search::fj_core::Command]| -> Vec<String> {
            cs.iter()
                .map(|c| convert::command_name(*c).to_string())
                .collect()
        };
        let rows = m
            .vals
            .chunks(m.opp.len().max(1))
            .map(|r| r.to_vec())
            .collect();
        Some((names(&m.my), names(&m.opp), rows))
    }
    fn __repr__(&self) -> String {
        format!(
            "ProbeResult(depth={}, nodes={}, aborted_depth={:?}, scores={:?})",
            self.inner.depth_done,
            self.inner.nodes,
            self.inner.aborted_depth,
            self.inner
                .scores
                .0
                .iter()
                .map(|(c, v)| (c.name(), *v))
                .collect::<Vec<_>>()
        )
    }
}

/// `BotParams(switch_ohko_penalty, mega_bonus, ability_immune: Mapping[str, str])`。
#[pyclass(name = "BotParams", module = "fast_jpoke", frozen)]
pub struct PyBotParams {
    pub inner: BotParams,
}

#[pymethods]
impl PyBotParams {
    /// ability_immune は bot `_ABILITY_IMMUNE` ({特性: 無効タイプ}, 挿入順保持, 16 件まで)。
    #[new]
    #[pyo3(signature = (*, switch_ohko_penalty, mega_bonus, ability_immune))]
    fn new(
        switch_ohko_penalty: f64,
        mega_bonus: f64,
        ability_immune: &Bound<'_, PyAny>,
    ) -> PyResult<Self> {
        let items = convert::mapping_items(ability_immune)?;
        if items.len() > 16 {
            return Err(bad(format!("ability_immune: 16 件まで ({})", items.len())));
        }
        let mut imm = Vec::with_capacity(items.len());
        for (k, v) in items {
            imm.push((
                convert::ability(&k.extract::<String>()?)?,
                convert::type_id(&v.extract::<String>()?)?,
            ));
        }
        Ok(PyBotParams {
            inner: BotParams {
                switch_ohko_penalty,
                mega_bonus,
                ability_immune: imm.into_iter().collect(),
                kinds: CmdKindMask::BOT,
            },
        })
    }
    #[getter]
    fn switch_ohko_penalty(&self) -> f64 {
        self.inner.switch_ohko_penalty
    }
    #[getter]
    fn mega_bonus(&self) -> f64 {
        self.inner.mega_bonus
    }
}

/// `BotPolicy(builds, belief, params, search=None, kind="bot")`。belief は Python で作った `by`。
#[pyclass(name = "BotPolicy", module = "fast_jpoke", frozen)]
pub struct PyBotPolicy {
    pub inner: Arc<BotPolicy>,
}

#[pymethods]
impl PyBotPolicy {
    /// builds: 自チーム (TeamSpec | PreparedTeam)。search 既定 = max_depth=1, fallback, 締切なし。
    /// kind: "bot" (BotPolicyPlayer) | "minimax" (toplevel best_command そのまま)。
    #[new]
    #[pyo3(signature = (builds, belief, params, search = None, kind = "bot"))]
    fn new(
        builds: &Bound<'_, PyAny>,
        belief: Option<&Bound<'_, PyAny>>,
        params: &PyBotParams,
        search: Option<&PySearchConfig>,
        kind: &str,
    ) -> PyResult<Self> {
        let team = extract_team(builds)?;
        let belief = match belief {
            Some(b) if !b.is_none() => Some(Arc::new(convert::belief(b)?)),
            _ => None,
        };
        let kind = match kind {
            "bot" => PolicyKind::Bot,
            "minimax" => PolicyKind::PlainMinimax,
            _ => return Err(bad(format!("kind: \"bot\"|\"minimax\" ({kind:?})"))),
        };
        Ok(PyBotPolicy {
            inner: Arc::new(BotPolicy {
                own_builds: team.builds.iter().cloned().collect(),
                belief,
                params: params.inner.clone(),
                search: search.map_or_else(SearchConfig::bot_policy, |s| s.inner.clone()),
                kind,
            }),
        })
    }
    #[getter]
    fn kind(&self) -> &'static str {
        match self.inner.kind {
            PolicyKind::Bot => "bot",
            PolicyKind::PlainMinimax => "minimax",
        }
    }
}

/// 同時手番ゲームの混合均衡。`worlds` は相手の型ごとの利得行列 (勝率、行 = 自分の手で全世界共通、列数は世界ごと)、
/// `weights` はその重み。返り値 `(p, [q], row_values, lo, hi)` (`matrix_game::Solution`)。
#[pyfunction]
#[pyo3(signature = (worlds, weights = None, iters = 1000, tol = 1e-4))]
#[allow(clippy::type_complexity)]
fn solve_matrix_game(
    worlds: Vec<Vec<Vec<f64>>>,
    weights: Option<Vec<f64>>,
    iters: usize,
    tol: f64,
) -> PyResult<(Vec<f64>, Vec<Vec<f64>>, Vec<f64>, f64, f64)> {
    let rows = worlds.first().map_or(0, |w| w.len());
    let weights = weights.unwrap_or_else(|| vec![1.0; worlds.len()]);
    if rows == 0 || weights.len() != worlds.len() || weights.iter().any(|w| w.is_nan() || *w <= 0.0)
    {
        return Err(bad("worlds が空、または weights が不正"));
    }
    let mut flat = Vec::with_capacity(worlds.len());
    for w in &worlds {
        let cols = w.first().map_or(0, |r| r.len());
        if w.len() != rows || cols == 0 || w.iter().any(|r| r.len() != cols) {
            return Err(bad("行列の形が不揃い"));
        }
        if w.iter().flatten().any(|x| !x.is_finite()) {
            return Err(bad("利得は有限値 (勝率) で渡す"));
        }
        flat.push((cols, w.concat()));
    }
    let ws: Vec<matrix_game::World> = flat
        .iter()
        .zip(&weights)
        .map(|((cols, pay), &weight)| matrix_game::World {
            weight,
            cols: *cols,
            pay,
        })
        .collect();
    let s = matrix_game::solve(rows, &ws, iters, tol);
    Ok((s.p, s.q, s.row_values, s.lo, s.hi))
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PySearchConfig>()?;
    m.add_class::<PyProbeResult>()?;
    m.add_class::<PyBotParams>()?;
    m.add_class::<PyBotPolicy>()?;
    m.add_function(wrap_pyfunction!(solve_matrix_game, m)?)?;
    m.add_function(wrap_pyfunction!(value_feature_names, m)?)?;
    Ok(())
}
