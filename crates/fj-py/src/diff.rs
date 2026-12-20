//! 差分テスト用エントリ (`fast_jpoke._native.run_diff_scenario`)。所有: P2-F。
//!
//! シナリオ JSON (`tests/diff/scenario.py` の形式) を fj-core で実行し、
//! `tests/diff/normalize.py` と同じ Snapshot 列を JSON 文字列で返す。
//! jpoke 側 `tests/diff/jpoke_runner.run_jpoke` と同じ手順:
//!   選出 = 先頭 n_selected 体 → start → snap(turn 0) → while can_continue(max_turns) { step; snap }。
//! 方策 (行動・瀕死交代・割り込み交代) は席ごとの決定列を「問われた順」に消費 (尽きたら合法手の先頭)。

use std::sync::{Arc, Mutex};

use fj_core::fj_data::{Ability, Item, Move, Nature, Species, Type};
use fj_core::log::dump::RngTracker;
use fj_core::log::json::J;
use fj_core::{Battle, BattleOption, Command, CriticalMode, DamageRoll, Gender, HpPolicy};
use fj_core::{Pokemon, PokemonBuild, SwitchPolicy};
use pyo3::exceptions::{PyNotImplementedError, PyValueError};
use pyo3::prelude::*;

fn bad(msg: impl Into<String>) -> PyErr {
    PyValueError::new_err(msg.into())
}

fn name_of<T>(j: Option<&J>, key: &str, f: impl Fn(&str) -> Option<T>, default: T) -> PyResult<T> {
    match j {
        None | Some(J::Null) => Ok(default),
        Some(J::Str(s)) => f(s).ok_or_else(|| bad(format!("{key}: 不明な名前 {s:?}"))),
        Some(v) => Err(bad(format!("{key}: 文字列でない {v:?}"))),
    }
}

fn six(j: &J, key: &str) -> PyResult<[u8; 6]> {
    let a = j
        .as_arr()
        .filter(|a| a.len() == 6)
        .ok_or_else(|| bad(format!("{key}: 6 要素のリストが必要")))?;
    let mut out = [0u8; 6];
    for (o, v) in out.iter_mut().zip(a) {
        *o = v
            .as_i64()
            .and_then(|x| u8::try_from(x).ok())
            .ok_or_else(|| bad(format!("{key}: 整数が必要")))?;
    }
    Ok(out)
}

/// MonSpec → Pokemon (jpoke `build_pokemon`: 構築 → set_evs → set_ivs, いずれも keep_absolute)。
fn build_pokemon(spec: &J) -> PyResult<Pokemon> {
    let species = name_of(
        spec.get("name"),
        "name",
        |s| Species::from_name(s).map(Some),
        None,
    )?
    .ok_or_else(|| bad("MonSpec.name が必要"))?;
    let mut b = PokemonBuild::new(species);
    b.gender = match spec.get("gender").and_then(J::as_str).unwrap_or("") {
        "" => Gender::None,
        "male" => Gender::Male,
        "female" => Gender::Female,
        g => return Err(bad(format!("gender: {g:?}"))),
    };
    b.nature = name_of(spec.get("nature"), "nature", Nature::from_name, b.nature)?;
    if let Some(l) = spec.get("level").and_then(J::as_i64) {
        b.level = u8::try_from(l).map_err(|_| bad("level"))?;
    }
    b.ability = name_of(
        spec.get("ability"),
        "ability",
        Ability::from_name,
        Ability::None,
    )?;
    b.item = name_of(spec.get("item"), "item", Item::from_name, Item::None)?;
    if let Some(ms) = spec.get("moves").filter(|m| !m.is_null()) {
        let ms = ms.as_arr().ok_or_else(|| bad("moves: リストが必要"))?;
        if ms.len() > 4 {
            return Err(bad("moves: 5 個以上"));
        }
        let mut v = Vec::new();
        for m in ms {
            let id = name_of(Some(m), "moves", |s| Move::from_name(s).map(Some), None)?;
            v.push(id.ok_or_else(|| bad("moves: 空"))?);
        }
        b.moves = v.into_iter().collect();
    }
    b.tera_type = match spec.get("tera_type") {
        None | Some(J::Null) => None,
        t => Some(name_of(t, "tera_type", Type::from_name, Type::None)?),
    };
    let mut mon = Pokemon::new(&b);
    if let Some(e) = spec.get("evs") {
        mon.set_evs(six(e, "evs")?, HpPolicy::KeepAbsolute);
    }
    if let Some(i) = spec.get("ivs") {
        mon.set_ivs(six(i, "ivs")?, HpPolicy::KeepAbsolute);
    }
    Ok(mon)
}

fn build_option(o: Option<&J>) -> PyResult<BattleOption> {
    let mut opt = BattleOption::default();
    let Some(o) = o.filter(|o| !o.is_null()) else {
        return Ok(opt);
    };
    let J::Obj(kv) = o else {
        return Err(bad("options: dict が必要"));
    };
    for (k, v) in kv {
        let b = || v.as_bool().ok_or_else(|| bad(format!("options.{k}: bool")));
        match k.as_str() {
            "n_selected" => {}
            "mega_evolution" => opt.mega_evolution = b()?,
            "terastal" => opt.terastal = b()?,
            "double_battle" => opt.double_battle = b()?,
            "open_sheet" => opt.open_sheet = b()?,
            "critical_mode" => {
                opt.critical_mode = match v.as_str() {
                    Some("normal") => CriticalMode::Normal,
                    Some("always") => CriticalMode::Always,
                    _ => return Err(bad(format!("options.critical_mode: {v:?}"))),
                }
            }
            "damage_roll" => {
                opt.damage_roll = match v.as_str() {
                    Some("normal") => DamageRoll::Normal,
                    Some("average") => DamageRoll::Average,
                    Some("max") => DamageRoll::Max,
                    Some("min") => DamageRoll::Min,
                    _ => return Err(bad(format!("options.damage_roll: {v:?}"))),
                }
            }
            "accuracy_fix_threshold" => {
                opt.accuracy_fix_threshold = v.as_i64().map(|x| x as i32);
            }
            "effect_chance_threshold" => opt.effect_chance_threshold = v.as_f64(),
            _ => return Err(bad(format!("options: 未対応のキー {k:?}"))),
        }
    }
    Ok(opt)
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

fn run(scenario: &J, obs_log: Option<Arc<Mutex<Vec<J>>>>) -> PyResult<J> {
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
    let mut snaps = vec![b.diff_snapshot(0, Some(tracker.update(&b.rng)))];
    let mut seen = b.log.entries().len();
    while b.can_continue_mut(max_turns) {
        // jpoke `battle.step()` (commands=None) と同じく方策で行動を解決する。
        b.step_auto();
        take_err(&script)?;
        snaps.push(b.diff_snapshot(seen, Some(tracker.update(&b.rng))));
        seen = b.log.entries().len();
    }
    if b.unsupported {
        // 未移植ハンドラを素通しした結果は jpoke と一致する保証が無い (DESIGN §8.3)。
        return Err(PyNotImplementedError::new_err(
            "unported: 未移植ハンドラに到達 (Battle.unsupported)",
        ));
    }
    Ok(J::Arr(snaps))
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
