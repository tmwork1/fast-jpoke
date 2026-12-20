//! `fast_jpoke.Battle` / `PreparedTeam` / `check_team` (PHASE4_5 §3.2)。所有: S5-PY。
//!
//! 重い処理 (`step`/`play_out`/`probe`) は入力を Rust 値に変換してから `py.detach(|| ..)` で GIL 解放。
//! GIL 解放中の同一オブジェクトへの再入は PyO3 の借用チェックで `RuntimeError: Already borrowed` (仕様)。
#![allow(unused_variables, dead_code)] // 実装時に外す

use std::collections::HashMap;
use std::sync::Arc;

use fj_core::Battle;
use fj_search::PreparedTeam;
use pyo3::prelude::*;

use crate::search::{PyProbeResult, PySearchConfig};

/// 評価不能理由 (名前不明・技 5 個以上・未移植効果 check_supported)。空 = OK。
#[pyfunction]
pub fn check_team(team: &Bound<'_, PyAny>) -> PyResult<Vec<String>> {
    todo!("S5-PY")
}

/// 1 回解析して使い回すチーム (`PreparedTeam(team: TeamSpec)`, UnknownNameError)。
#[pyclass(name = "PreparedTeam", module = "fast_jpoke", frozen)]
pub struct PyPreparedTeam {
    pub inner: Arc<PreparedTeam>,
}

#[pymethods]
impl PyPreparedTeam {
    #[new]
    fn new(team: &Bound<'_, PyAny>) -> PyResult<Self> {
        todo!("S5-PY")
    }
    fn __len__(&self) -> usize {
        todo!("S5-PY")
    }
}

/// TeamSpec | PreparedTeam → PreparedTeam。
pub fn extract_team(obj: &Bound<'_, PyAny>) -> PyResult<Arc<PreparedTeam>> {
    todo!("S5-PY")
}

/// `fast_jpoke.Battle`。mon は (seat, team_index)。
#[pyclass(name = "Battle", module = "fast_jpoke")]
pub struct PyBattle {
    pub inner: Battle,
}

#[pymethods]
impl PyBattle {
    #[new]
    #[pyo3(signature = (team0, team1, *, seed = 0, n_selected = 3, terastal = false,
                        mega_evolution = true, open_sheet = false, logging = false))]
    fn new(
        team0: &Bound<'_, PyAny>,
        team1: &Bound<'_, PyAny>,
        seed: u32,
        n_selected: u8,
        terastal: bool,
        mega_evolution: bool,
        open_sheet: bool,
        logging: bool,
    ) -> PyResult<Self> {
        todo!("S5-PY")
    }

    fn start(&mut self, selections: (Vec<u8>, Vec<u8>)) -> PyResult<()> {
        todo!("S5-PY")
    }
    /// InvalidCommandError (`Battle::try_step`)。GIL 解放。
    fn step(&mut self, py: Python<'_>, cmd0: &str, cmd1: &str) -> PyResult<()> {
        todo!("S5-PY")
    }
    /// policies: "first" | "random" | BotPolicy の 2 要素。GIL 解放。
    #[pyo3(signature = (max_turns = 100, policies = None))]
    fn play_out(
        &mut self,
        py: Python<'_>,
        max_turns: i32,
        policies: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<()> {
        todo!("S5-PY")
    }
    /// jpoke `Command.name` のリスト。
    fn available_commands(&mut self, seat: u8) -> PyResult<Vec<String>> {
        todo!("S5-PY")
    }

    // --- 同期 (decision._probe 用, bot `decision.py` `_sync_mon`/`_apply_field`)
    /// 直接代入 (イベントなし, clamp(0, max_hp))。
    fn set_hp(&mut self, seat: u8, idx: u8, hp: i32) -> PyResult<()> {
        todo!("S5-PY")
    }
    /// 直接代入 (clamp(0, data.pp))。
    fn set_pp(&mut self, seat: u8, idx: u8, slot: u8, pp: i32) -> PyResult<()> {
        todo!("S5-PY")
    }
    fn set_ailment(&mut self, seat: u8, idx: u8, name: &str) -> PyResult<bool> {
        todo!("S5-PY")
    }
    /// イベント発火あり (非 0 のみ)。
    fn modify_stats(&mut self, seat: u8, idx: u8, boosts: HashMap<String, i32>) -> PyResult<bool> {
        todo!("S5-PY")
    }
    fn set_weather(&mut self, name: &str, count: i32) -> PyResult<bool> {
        todo!("S5-PY")
    }
    fn set_terrain(&mut self, name: &str, count: i32) -> PyResult<bool> {
        todo!("S5-PY")
    }
    fn activate_side_field(&mut self, seat: u8, name: &str, count: i32) -> PyResult<bool> {
        todo!("S5-PY")
    }
    fn activate_global_field(&mut self, name: &str, count: i32) -> PyResult<bool> {
        todo!("S5-PY")
    }

    // --- 参照
    #[getter]
    fn turn(&self) -> i32 {
        self.inner.turn
    }
    #[getter]
    fn winner(&self) -> Option<u8> {
        self.inner.winner
    }
    #[getter]
    fn finished(&self) -> bool {
        todo!("S5-PY")
    }
    #[getter]
    fn phase(&self) -> String {
        todo!("S5-PY")
    }
    #[getter]
    fn seed(&self) -> u32 {
        self.inner.seed
    }
    #[getter]
    fn unsupported(&self) -> bool {
        self.inner.unsupported
    }
    /// `[{name, hp, max_hp, ailment, boosts, moves:[{name,pp,revealed}], item, ability, megaevolved, revealed, stats}]`。
    fn team(&self, py: Python<'_>, seat: u8) -> PyResult<Py<PyAny>> {
        todo!("S5-PY")
    }
    fn active_index(&self, seat: u8) -> Option<u8> {
        todo!("S5-PY")
    }
    fn selected(&self, seat: u8) -> Vec<u8> {
        todo!("S5-PY")
    }
    /// `{weather:(name,count), terrain:(..), global:{..}, sides:[{..},{..}]}` (bot_adapter._field_state 互換)。
    fn field(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        todo!("S5-PY")
    }
    /// move は技名またはスロット番号。
    #[pyo3(signature = (atk, dfn, r#move, critical = false))]
    fn calc_damages(
        &mut self,
        atk: (u8, u8),
        dfn: (u8, u8),
        r#move: &Bound<'_, PyAny>,
        critical: bool,
    ) -> PyResult<Vec<i64>> {
        todo!("S5-PY")
    }
    /// fj-search `policy::switch_risks`。
    fn switch_risks(&mut self, seat: u8, sel: Vec<u8>) -> PyResult<HashMap<u8, f64>> {
        todo!("S5-PY")
    }
    /// fj-search `search::probe`。GIL 解放。
    fn probe(&mut self, py: Python<'_>, seat: u8, cfg: &PySearchConfig) -> PyResult<PyProbeResult> {
        todo!("S5-PY")
    }
    fn copy(&mut self) -> PyResult<PyBattle> {
        todo!("S5-PY")
    }
    /// logging=True 時。jpoke `EventLog.to_dict` 互換。turn=None は現在のターン (fj-core `event_logs`)。
    #[pyo3(signature = (turn = None))]
    fn event_logs(&self, py: Python<'_>, turn: Option<i32>) -> PyResult<Py<PyAny>> {
        todo!("S5-PY")
    }
}

/// クラス・関数をモジュールに登録する。
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    todo!("S5-PY")
}
