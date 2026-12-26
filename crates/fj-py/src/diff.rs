//! 差分テスト用エントリ (`fast_jpoke._native.run_diff_scenario`)。所有: P2-F。
//!
//! シナリオ JSON (`tests/diff/scenario.py` の形式) を fj-core で実行し、
//! `tests/diff/normalize.py` と同じ Snapshot 列を JSON 文字列で返す。
//! jpoke 側 `tests/diff/jpoke_runner.run_jpoke` と同じ手順:
//!   選出 = 先頭 n_selected 体 → start → snap(turn 0) → while can_continue(max_turns) { step; snap }。
//! 方策 (行動・瀕死交代・割り込み交代) は席ごとの決定列を「問われた順」に消費 (尽きたら合法手の先頭)。

use std::sync::{Arc, Mutex};

use fj_core::fj_data::Type;
use fj_core::log::dump::RngTracker;
use fj_core::log::json::J;
use fj_core::{
    Battle, Command, EstimateEvs, ObservationEstimate, Pokemon, SwitchPolicy, TypeList,
    VolatileInit,
};
use pyo3::exceptions::{PyNotImplementedError, PyValueError};
use pyo3::prelude::*;

use crate::battle::{ailment_args, side_amount};
use crate::convert::{self, mon_from_json as build_pokemon, option_from_json as build_option};

fn bad(msg: impl Into<String>) -> PyErr {
    PyValueError::new_err(msg.into())
}

/// 席ごとの決定列と消費位置 (方策コールバックと行動選択で共有)。
struct Script {
    cmds: [Vec<Command>; 2],
    pos: [usize; 2],
    strict: bool,
    error: Option<String>,
}

impl Script {
    /// jpoke `ScriptedPlayer.choose_command` と同じ: 尽きたら合法手の先頭、非合法なら strict でエラー。
    fn next(&mut self, b: &Battle, seat: u8) -> Command {
        // 方策呼び出し直前に resolve_commands_at が記録した合法手 (自席は観測でも同一)。
        let available = b.state(seat).last_available.clone();
        let s = seat as usize;
        let first = available.first().copied().unwrap_or(Command::Struggle);
        if self.pos[s] >= self.cmds[s].len() {
            return first;
        }
        let c = self.cmds[s][self.pos[s]];
        self.pos[s] += 1;
        if available.contains(&c) {
            return c;
        }
        if self.strict && self.error.is_none() {
            self.error = Some(format!(
                "P{seat}: スクリプト {} 番目の {} は合法手でない (turn={}, available={:?})",
                self.pos[s] - 1,
                c.name(),
                b.turn,
                available.iter().map(|c| c.name()).collect::<Vec<_>>()
            ));
        }
        first
    }
}

/// シナリオの `obs_estimates` (`[席0の観測 | null, 席1の観測 | null]`、各 `{"<相手 team の添字>": {nature, evs, item,
/// ability, moves, selected}}`) → 席ごとの `(添字, ObservationEstimate)`。
fn estimates_from_json(scenario: &J) -> PyResult<[Vec<(u8, ObservationEstimate)>; 2]> {
    let mut out: [Vec<(u8, ObservationEstimate)>; 2] = Default::default();
    let Some(arr) = scenario.get("obs_estimates").and_then(J::as_arr) else {
        return Ok(out);
    };
    let name = |e: &J, k: &str| {
        e.get(k)
            .and_then(J::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    for (dst, seat_j) in out.iter_mut().zip(arr) {
        let J::Obj(kv) = seat_j else { continue };
        for (k, e) in kv {
            let i: u8 = k
                .parse()
                .map_err(|_| bad(format!("obs_estimates: 添字 {k:?}")))?;
            let mut x = ObservationEstimate::default();
            if let Some(n) = name(e, "nature") {
                x.nature = Some(crate::convert::nature(&n)?);
            }
            if let Some(n) = name(e, "item") {
                x.item = Some(crate::convert::item(&n)?);
            }
            if let Some(n) = name(e, "ability") {
                x.ability = Some(crate::convert::ability(&n)?);
            }
            match e.get("evs") {
                Some(J::Arr(v)) => {
                    let mut a = [0u8; 6];
                    for (o, x) in a.iter_mut().zip(v) {
                        *o = x.as_i64().unwrap_or(0) as u8;
                    }
                    x.evs = Some(EstimateEvs::Full(a));
                }
                Some(J::Obj(m)) => {
                    let mut p = [None; 6];
                    for (st, v) in m {
                        p[crate::convert::stat(st)?.idx()] = Some(v.as_i64().unwrap_or(0) as u8);
                    }
                    x.evs = Some(EstimateEvs::Partial(p));
                }
                _ => {}
            }
            for m in e.get("moves").and_then(J::as_arr).unwrap_or(&[]) {
                x.moves
                    .push(crate::convert::move_id(m.as_str().unwrap_or(""))?);
            }
            x.selected = e.get("selected").and_then(J::as_bool).unwrap_or(false);
            dst.push((i, x));
        }
    }
    Ok(out)
}

/// シナリオの `setup` (`tests/diff/scenario.py` の `SETUP_KEYS`) を開始直後の盤面に適用する。順は jpoke_runner と同じ。
fn apply_setup(b: &mut Battle, scenario: &J) -> PyResult<()> {
    let Some(arr) = scenario.get("setup").and_then(J::as_arr) else {
        return Ok(());
    };
    for (seat, s) in arr.iter().enumerate() {
        let Some(mon) = b.active(seat as u8) else {
            continue;
        };
        if let Some(a) = s.get("ailment") {
            let int = |k: &str| a.get(k).and_then(J::as_i64).map(|v| v as i32);
            let name = a.get("name").and_then(J::as_str).unwrap_or("");
            let (id, count, elapsed) = ailment_args(name, int("count"), int("elapsed_turns"))?;
            b.force_ailment(mon, id, count, elapsed);
        }
        for f in s.get("side").and_then(J::as_arr).into_iter().flatten() {
            let f = f
                .as_arr()
                .ok_or_else(|| bad("side: [名前, count, amount]"))?;
            let int = |k: usize| f.get(k).and_then(J::as_i64).map(|v| v as i32);
            let side = convert::side_field(f.first().and_then(J::as_str).unwrap_or(""))?;
            let count = int(1).unwrap_or(0) as i8;
            match int(2) {
                Some(a) => {
                    b.activate_side_field_amount(seat as u8, side, count, side_amount(side, a)?)
                }
                None => b.activate_side_field(seat as u8, side, count),
            };
        }
        if let Some(l) = s.get("last_move") {
            let name = l.get("name").and_then(J::as_str);
            let ok = l.get("succeeded").and_then(J::as_bool).unwrap_or(true);
            b.set_last_move(mon, name.map(convert::move_id).transpose()?, ok);
        }
        for v in s.get("volatiles").and_then(J::as_arr).into_iter().flatten() {
            let id = convert::volatile(v.get("name").and_then(J::as_str).unwrap_or(""))?;
            let mut init = VolatileInit {
                count: v.get("count").and_then(J::as_i64).map(|c| c as i16),
                move_name: v
                    .get("move_name")
                    .and_then(J::as_str)
                    .map(convert::move_id)
                    .transpose()?,
                hp: v.get("hp").and_then(J::as_i64).unwrap_or(0) as u16,
                source: b.active(1 - seat as u8),
                ..Default::default()
            };
            if v.get("bind_band").and_then(J::as_bool) == Some(true) {
                init.bind_damage_ratio = 1.0 / 6.0;
            }
            b.apply_volatile(mon, id, init);
        }
        if let Some(n) = s.get("fainted_count").and_then(J::as_i64) {
            b.state_mut(seat as u8).total_fainted_count = n as u8;
        }
        if let Some(n) = s.get("ability_count").and_then(J::as_i64) {
            b.set_ability_count(mon, n as u8);
        }
        if let Some(n) = s.get("times_hit").and_then(J::as_i64) {
            b.mon_mut(mon).mem_switch.times_hit = n as u8;
        }
        let m = b.mon_mut(mon);
        match s.get("types") {
            Some(J::Arr(ts)) => {
                let mut v = TypeList::new();
                for t in ts {
                    let n = t.as_str().unwrap_or("");
                    v.push(Type::from_name(n).ok_or_else(|| bad(format!("types: {n:?}")))?);
                }
                m.set_type_override(Some(v));
            }
            Some(J::Null) => m.set_type_override(None),
            _ => {}
        }
        if let Some(a) = s.get("ability_activated").and_then(J::as_bool) {
            m.ability.activated_since_switch_in = a;
        }
    }
    Ok(())
}

fn run(scenario: &J, obs_log: Option<Arc<Mutex<Vec<J>>>>) -> PyResult<J> {
    Ok(run_battle(scenario, obs_log, true)?.1)
}

/// シナリオを最後まで実行した Battle (と `snaps` なら Snapshot 列)。致死率差分 (`lethal.rs`) も使う。
pub(crate) fn run_battle(
    scenario: &J,
    obs_log: Option<Arc<Mutex<Vec<J>>>>,
    snaps_on: bool,
) -> PyResult<(Battle, J)> {
    let seed = scenario
        .get("seed")
        .and_then(J::as_i64)
        .ok_or_else(|| bad("seed (int) が必要"))? as u32;
    let teams_j = scenario
        .get("teams")
        .and_then(J::as_arr)
        .filter(|t| t.len() == 2)
        .ok_or_else(|| bad("teams: 2 チーム必要"))?;
    let mut teams: [Vec<Pokemon>; 2] = Default::default();
    for (team, tj) in teams.iter_mut().zip(teams_j) {
        let specs = tj.as_arr().ok_or_else(|| bad("team: リスト"))?;
        if specs.is_empty() || specs.len() > 6 {
            return Err(bad("team: 1〜6 体"));
        }
        for spec in specs {
            team.push(build_pokemon(spec)?);
        }
    }
    let mut cmds: [Vec<Command>; 2] = Default::default();
    if let Some(cj) = scenario.get("commands").and_then(J::as_arr) {
        for (dst, seq) in cmds.iter_mut().zip(cj) {
            for c in seq.as_arr().ok_or_else(|| bad("commands: リスト"))? {
                let s = c.as_str().ok_or_else(|| bad("commands: 文字列"))?;
                dst.push(Command::from_name(s).ok_or_else(|| bad(format!("command: {s:?}")))?);
            }
        }
    }
    let max_turns = scenario.get("max_turns").and_then(J::as_i64).unwrap_or(50) as i32;
    let strict = scenario.get("strict").and_then(J::as_bool).unwrap_or(true);
    let options = scenario.get("options");
    let opt = build_option(options)?;
    let n_selected = match options
        .and_then(|o| o.get("n_selected"))
        .and_then(J::as_i64)
    {
        Some(n) => n as u8,
        None => 3.min(teams[0].len().min(teams[1].len())) as u8,
    };

    let script = Arc::new(Mutex::new(Script {
        cmds,
        pos: [0, 0],
        strict,
        error: None,
    }));
    let mut b = Battle::new(
        teams.map(|t| t.into_iter().collect()),
        seed,
        n_selected,
        opt,
    );
    let policy = |seat: u8| {
        let sc = Arc::clone(&script);
        let ol = obs_log.clone();
        SwitchPolicy::External(Arc::new(move |b: &mut Battle, s: u8| {
            debug_assert_eq!(s, seat);
            if let Some(ol) = &ol {
                let rec = observe_record(b, s);
                ol.lock().unwrap().push(rec);
            }
            sc.lock().unwrap().next(b, s)
        }))
    };
    b.policies = [policy(0), policy(1)];
    for (seat, est) in estimates_from_json(scenario)?.iter().enumerate() {
        b.set_observation_estimates(seat as u8, est).map_err(bad)?;
    }
    b.set_logging(true);

    let sel: Vec<u8> = (0..n_selected).collect();
    let take_err = |script: &Arc<Mutex<Script>>| -> PyResult<()> {
        match script.lock().unwrap().error.take() {
            Some(e) => Err(bad(e)),
            None => Ok(()),
        }
    };
    let mut tracker = RngTracker::new(seed);
    b.start([&sel, &sel]);
    take_err(&script)?;
    apply_setup(&mut b, scenario)?;
    let mut snaps = Vec::new();
    if snaps_on {
        snaps.push(b.diff_snapshot(0, Some(tracker.update(&b.rng))));
    }
    let mut seen = b.log.entries().len();
    while b.can_continue_mut(max_turns) {
        // jpoke `battle.step()` (commands=None) と同じく方策で行動を解決する。
        b.step_auto();
        take_err(&script)?;
        if snaps_on {
            snaps.push(b.diff_snapshot(seen, Some(tracker.update(&b.rng))));
            seen = b.log.entries().len();
        }
    }
    if b.unsupported {
        // 未移植ハンドラを素通しした結果は jpoke と一致する保証が無い (DESIGN §8.3)。
        return Err(PyNotImplementedError::new_err(
            "unported: 未移植ハンドラに到達 (Battle.unsupported)",
        ));
    }
    Ok((b, J::Arr(snaps)))
}

/// シナリオ JSON → Snapshot 列 (JSON 文字列)。未実装 (`todo!`) に当たると PanicException。
#[pyfunction]
pub fn run_diff_scenario(scenario_json: &str) -> PyResult<String> {
    let scenario = J::parse(scenario_json).map_err(bad)?;
    let out = run(&scenario, None)?;
    Ok(out.dump(false))
}

/// 観測差分テスト (`tests/diff/test_observe.py`, S4-OBS) の 1 レコード: 方策呼び出しごとに
/// `build_observation(seat)` の状態ダンプと、観測の複製を両席の合法手の先頭で 1 step 進めた結果。
/// 自席の `last_available` は本体の記録値 (External 呼び出し中は方策用に差し替わっているため再計算)。
fn observe_record(b: &mut Battle, seat: u8) -> J {
    let real = b.clone().available_commands(seat);
    let shown = std::mem::replace(&mut b.states[seat as usize].last_available, real);
    let mut obs = b.build_observation(seat);
    b.states[seat as usize].last_available = shown;
    let mut cont = obs.copy(false);
    let dump = obs.obs_diff_dump();
    let a0 = obs.available_commands(0).first().copied();
    let a1 = obs.available_commands(1).first().copied();
    let cont_j = match (a0, a1) {
        (Some(c0), Some(c1)) => {
            cont.policies[seat as usize] = SwitchPolicy::FirstLegal;
            match cont.try_step([c0, c1]) {
                Err(e) => J::Obj(vec![("invalid".into(), J::Int(e.seat as i64))]),
                Ok(()) => J::Obj(vec![
                    ("snap".into(), cont.diff_snapshot(0, None)),
                    ("dump".into(), cont.obs_diff_dump()),
                ]),
            }
        }
        _ => J::Null,
    };
    // 方策が見た合法手 (`policy_commands`: 観測を省略する近道を含む) = 観測上の自席の available_commands。
    let policy = J::Arr(
        b.state(seat)
            .last_available
            .iter()
            .map(|c| J::Str(c.name()))
            .collect(),
    );
    J::Obj(vec![
        ("seat".into(), J::Int(seat as i64)),
        ("policy".into(), policy),
        ("obs".into(), dump),
        ("cont".into(), cont_j),
    ])
}

/// シナリオ JSON → 観測レコード列 (JSON 文字列)。差分テスト用 (S4-OBS)。
#[pyfunction]
pub fn run_observe_scenario(scenario_json: &str) -> PyResult<String> {
    let scenario = J::parse(scenario_json).map_err(bad)?;
    let log = Arc::new(Mutex::new(Vec::new()));
    run(&scenario, Some(Arc::clone(&log)))?;
    let recs = std::mem::take(&mut *log.lock().unwrap());
    Ok(J::Arr(recs).dump(false))
}
