//! 致死率計算 (Phase 6) の PyO3 面: `calc_lethal` / `LethalHitResult` / 差分テスト用 `run_lethal_scenario`。
//!
//! jpoke `Battle.calc_lethal(attacker, moves, critical, move_secondary, max_attack, resume_from, monitor)` 相当を
//! モジュール関数 `calc_lethal(battle, seat, moves, ...)` で提供する (攻撃側は席 `seat` の場のポケモン)。
//! 頻度は Python int (任意精度)、`lethal_probability` は jpoke と同じ int / int の値。

use fj_core::fj_data::Move;
use fj_core::lethal::{Dist, Freq, LethalHitResult, LethalMonitor};
use fj_core::log::json::J;
use fj_core::{Battle, Pokemon, Stat};
use pyo3::exceptions::{PyIndexError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyString, PyTuple};

use crate::battle::PyBattle;
use crate::convert;
use crate::errors::catch_engine;

fn freq_py<'py>(py: Python<'py>, f: &Freq) -> PyResult<Bound<'py, PyAny>> {
    match f.to_u128() {
        Some(v) if v <= u64::MAX as u128 => Ok((v as u64).into_pyobject(py)?.into_any()),
        _ => py
            .import("builtins")?
            .getattr("int")?
            .call1((f.to_string(),)),
    }
}

/// 分布 → {(hp, ability_enabled, item_enabled): 頻度}。
fn dist_py<'py>(py: Python<'py>, d: &Dist) -> PyResult<Bound<'py, PyDict>> {
    let out = PyDict::new(py);
    for (s, f) in d.iter() {
        out.set_item(
            (s.value, s.ability_enabled, s.item_enabled),
            freq_py(py, f)?,
        )?;
    }
    Ok(out)
}

fn counter_py<'py>(py: Python<'py>, c: &[(i32, Freq)]) -> PyResult<Bound<'py, PyDict>> {
    let out = PyDict::new(py);
    for (v, f) in c {
        out.set_item(*v, freq_py(py, f)?)?;
    }
    Ok(out)
}

/// jpoke `LethalHitResult` (1 ヒットごとの結果)。
#[pyclass(name = "LethalHitResult", module = "fast_jpoke", frozen)]
pub struct PyLethalHitResult {
    pub inner: LethalHitResult,
}

#[pymethods]
impl PyLethalHitResult {
    #[getter]
    fn initial_hp(&self) -> i32 {
        self.inner.initial_hp
    }
    /// 技名。
    #[getter(r#move)]
    fn move_name(&self) -> &'static str {
        self.inner.mv.name()
    }
    #[getter]
    fn attack_count(&self) -> u32 {
        self.inner.attack_count
    }
    #[getter]
    fn hit_count(&self) -> u32 {
        self.inner.hit_count
    }
    /// {(hp, ability_enabled, item_enabled): 頻度}。
    #[getter]
    fn hp_dist<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        dist_py(py, &self.inner.hp_dist)
    }
    /// {(damage, ability_enabled, item_enabled): 頻度}。
    #[getter]
    fn damage_dist<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        dist_py(py, &self.inner.damage_dist)
    }
    /// {hp: 頻度} (hp 昇順)。
    #[getter]
    fn hp_counter<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        counter_py(py, &self.inner.hp_counter())
    }
    /// {damage: 頻度} (昇順)。
    #[getter]
    fn damage_counter<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        counter_py(py, &self.inner.damage_counter())
    }
    #[getter]
    fn min_damage(&self) -> i32 {
        self.inner.min_damage()
    }
    #[getter]
    fn max_damage(&self) -> i32 {
        self.inner.max_damage()
    }
    #[getter]
    fn lethal_probability(&self) -> f64 {
        self.inner.lethal_probability()
    }
    fn __add__(&self, other: &Bound<'_, PyAny>) -> PyResult<PyObject_> {
        let Ok(o) = other.cast::<PyLethalHitResult>() else {
            return Ok(PyObject_::NotImplemented);
        };
        Ok(PyObject_::Result(PyLethalHitResult {
            inner: self.inner.add(&o.get().inner),
        }))
    }
    fn __repr__(&self) -> String {
        format!(
            "LethalHitResult(move={:?}, attack_count={}, hit_count={}, lethal_probability={:?})",
            self.inner.mv.name(),
            self.inner.attack_count,
            self.inner.hit_count,
            self.inner.lethal_probability()
        )
    }
}

/// `__add__` の戻り値 (NotImplemented か結果)。
pub enum PyObject_ {
    NotImplemented,
    Result(PyLethalHitResult),
}

impl<'py> IntoPyObject<'py> for PyObject_ {
    type Target = PyAny;
    type Output = Bound<'py, PyAny>;
    type Error = PyErr;
    fn into_pyobject(self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        match self {
            PyObject_::NotImplemented => Ok(py.NotImplemented().into_bound(py)),
            PyObject_::Result(r) => Ok(Bound::new(py, r)?.into_any()),
        }
    }
}

/// `moves`: 技名 | (技名, ヒット数) | それらのリスト → [(技, ヒット数)]。
fn parse_moves(obj: &Bound<'_, PyAny>) -> PyResult<Vec<(Move, u32)>> {
    fn one(x: &Bound<'_, PyAny>) -> PyResult<(Move, u32)> {
        if let Ok(s) = x.cast::<PyString>() {
            return Ok((convert::move_id(s.to_str()?)?, 1));
        }
        if let Ok(t) = x.cast::<PyTuple>() {
            if t.len() == 2 {
                let name: String = t.get_item(0)?.extract()?;
                let n: u32 = t.get_item(1)?.extract()?;
                return Ok((convert::move_id(&name)?, n));
            }
        }
        Err(PyTypeError::new_err(
            "moves: 技名 | (技名, ヒット数) | それらのリスト",
        ))
    }
    if let Ok(l) = obj.cast::<PyList>() {
        return l.iter().map(|x| one(&x)).collect();
    }
    Ok(vec![one(obj)?])
}

fn mon_py<'py>(py: Python<'py>, m: &Pokemon) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("name", m.name().name())?;
    d.set_item("hp", m.hp)?;
    let boosts = PyDict::new(py);
    for (s, n) in [
        (Stat::Atk, "atk"),
        (Stat::Def, "def"),
        (Stat::Spa, "spa"),
        (Stat::Spd, "spd"),
        (Stat::Spe, "spe"),
        (Stat::Accuracy, "acc"),
        (Stat::Evasion, "eva"),
    ] {
        boosts.set_item(n, m.boosts[s.idx()])?;
    }
    d.set_item("boosts", boosts)?;
    d.set_item("ailment", m.ailment.name().name())?;
    d.set_item(
        "volatiles",
        m.volatiles.iter().map(|v| v.id.name()).collect::<Vec<_>>(),
    )?;
    d.set_item("item", m.item.name().name())?;
    d.set_item("ability", m.ability.name().name())?;
    Ok(d)
}

/// 致死率計算 (jpoke `Battle.calc_lethal`)。`seat` の場のポケモンが攻撃側、相手の場のポケモンが防御側。
/// battle は変更しない。`monitor=True` なら `(results, {"attacker": {...}, "defender": {...}})`
/// (計算終了時点の状態。jpoke `LethalMonitor` 相当、テスト・デバッグ用)。GIL 解放。
#[pyfunction]
#[pyo3(signature = (battle, seat, moves, *, critical = false, move_secondary = false,
                    max_attack = 10, resume_from = None, monitor = false))]
pub fn calc_lethal<'py>(
    py: Python<'py>,
    battle: PyRef<'_, PyBattle>,
    seat: u8,
    moves: &Bound<'py, PyAny>,
    critical: bool,
    move_secondary: bool,
    max_attack: u32,
    resume_from: Option<PyRef<'_, PyLethalHitResult>>,
    monitor: bool,
) -> PyResult<Bound<'py, PyAny>> {
    if seat > 1 {
        return Err(PyIndexError::new_err(format!("seat: 0|1 ({seat})")));
    }
    let mv = parse_moves(moves)?;
    let b: &Battle = &battle.inner;
    if b.active(seat).is_none() || b.active(1 - seat).is_none() {
        return Err(PyValueError::new_err(
            "calc_lethal: 両席に場のポケモンが必要 (start() 前?)",
        ));
    }
    let resume = resume_from.as_ref().map(|r| r.inner.clone());
    let (results, mon): (Vec<LethalHitResult>, Option<LethalMonitor>) =
        catch_engine(b.seed, b.turn, || {
            Ok(py.detach(|| {
                if monitor {
                    let (r, m) = b.calc_lethal_monitor(
                        seat,
                        &mv,
                        critical,
                        move_secondary,
                        max_attack,
                        resume.as_ref(),
                    );
                    (r, Some(m))
                } else {
                    let r = b.calc_lethal(
                        seat,
                        &mv,
                        critical,
                        move_secondary,
                        max_attack,
                        resume.as_ref(),
                    );
                    (r, None)
                }
            }))
        })?;
    let list = PyList::empty(py);
    for r in results {
        list.append(Bound::new(py, PyLethalHitResult { inner: r })?)?;
    }
    match mon {
        None => Ok(list.into_any()),
        Some(m) => {
            let d = PyDict::new(py);
            d.set_item("attacker", mon_py(py, &m.attacker)?)?;
            d.set_item("defender", mon_py(py, &m.defender)?)?;
            Ok(PyTuple::new(py, [list.into_any(), d.into_any()])?.into_any())
        }
    }
}

// ---- 差分テスト用 ---------------------------------------------------------------

/// 差分テストの正規化文字列 (tests/diff/lethal_diff.py の `canon` と同形式)。
fn canon_dist(d: &Dist) -> String {
    let tf = |x: bool| if x { 'T' } else { 'F' };
    d.iter()
        .map(|(s, f)| {
            format!(
                "{}{}{}*{}",
                s.value,
                tf(s.ability_enabled),
                tf(s.item_enabled),
                f
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn canon(rs: &[LethalHitResult]) -> String {
    rs.iter()
        .map(|r| {
            format!(
                "{}.{}[{}][{}]",
                r.attack_count,
                r.hit_count,
                canon_dist(&r.hp_dist),
                canon_dist(&r.damage_dist)
            )
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn canon_mon(m: &Pokemon) -> String {
    let boosts = [
        (Stat::Atk, "atk"),
        (Stat::Def, "def"),
        (Stat::Spa, "spa"),
        (Stat::Spd, "spd"),
        (Stat::Spe, "spe"),
    ]
    .iter()
    .filter(|(s, _)| m.boosts[s.idx()] != 0)
    .map(|(s, n)| format!("{n}{}", m.boosts[s.idx()]))
    .collect::<Vec<_>>()
    .join(",");
    let vols = m
        .volatiles
        .iter()
        .map(|v| v.id.name())
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "hp{} b[{boosts}] a[{}] v[{vols}] i[{}]",
        m.hp,
        m.ailment.name().name(),
        m.item.name().name()
    )
}

fn bad(msg: impl Into<String>) -> PyErr {
    PyValueError::new_err(msg.into())
}

/// シナリオ (tests/diff/scenario.py 形式) を最後まで実行し、その局面で致死率クエリ列を計算する。
/// クエリ: `{"seat", "moves": [[名, n]...], "critical", "secondary", "max_attack", "resume"?: 前クエリ添字}`。
/// 戻り値 (JSON): クエリごとに `{"results": canon, "monitor": canon}` (攻撃側・防御側が場に居なければ null)。
#[pyfunction]
pub fn run_lethal_scenario(scenario_json: &str, queries_json: &str) -> PyResult<String> {
    let scenario = J::parse(scenario_json).map_err(bad)?;
    let queries = J::parse(queries_json).map_err(bad)?;
    let (b, _) = crate::diff::run_battle(&scenario, None, false)?;
    let mut out = Vec::new();
    let mut last: Vec<Option<LethalHitResult>> = Vec::new();
    for q in queries.as_arr().ok_or_else(|| bad("queries: リスト"))? {
        let seat = q
            .get("seat")
            .and_then(J::as_i64)
            .ok_or_else(|| bad("seat"))? as u8;
        let mut mv = Vec::new();
        for m in q
            .get("moves")
            .and_then(J::as_arr)
            .ok_or_else(|| bad("moves"))?
        {
            let a = m.as_arr().ok_or_else(|| bad("moves: [名, n]"))?;
            let name = a
                .first()
                .and_then(J::as_str)
                .ok_or_else(|| bad("move name"))?;
            let n = a.get(1).and_then(J::as_i64).unwrap_or(1) as u32;
            mv.push((convert::move_id(name)?, n));
        }
        let flag = |k: &str| q.get(k).and_then(J::as_bool).unwrap_or(false);
        let max_attack = q.get("max_attack").and_then(J::as_i64).unwrap_or(10) as u32;
        let resume = q
            .get("resume")
            .and_then(J::as_i64)
            .and_then(|i| last.get(i as usize).cloned().flatten());
        if b.active(seat).is_none() || b.active(1 - seat).is_none() {
            out.push(J::Null);
            last.push(None);
            continue;
        }
        let (rs, mon) = catch_engine(b.seed, b.turn, || {
            Ok(b.calc_lethal_monitor(
                seat,
                &mv,
                flag("critical"),
                flag("secondary"),
                max_attack,
                resume.as_ref(),
            ))
        })?;
        out.push(J::Obj(vec![
            ("results".into(), J::Str(canon(&rs))),
            (
                "monitor".into(),
                J::Str(format!(
                    "A:{} D:{}",
                    canon_mon(&mon.attacker),
                    canon_mon(&mon.defender)
                )),
            ),
        ]));
        last.push(rs.last().cloned());
    }
    Ok(J::Arr(out).dump(false))
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyLethalHitResult>()?;
    m.add_function(wrap_pyfunction!(calc_lethal, m)?)?;
    m.add_function(wrap_pyfunction!(run_lethal_scenario, m)?)?;
    Ok(())
}
