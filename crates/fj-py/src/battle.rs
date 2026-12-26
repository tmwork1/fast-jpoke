//! `fast_jpoke.Battle` / `PreparedTeam` / `check_team` (PHASE4_5 §3.2)。所有: S5-PY。
//!
//! 重い処理 (`step`/`play_out`/`probe`) は入力を Rust 値に変換してから `py.detach(|| ..)` で GIL 解放。
//! GIL 解放中の同一オブジェクトへの再入は PyO3 の借用チェックで `RuntimeError: Already borrowed` (仕様)。
//! 全エントリの panic は `errors::catch_engine` で `EngineError` に変換する。

use std::sync::Arc;

use fj_core::engine::AilmentOpts;
use fj_core::event::gen_dispatch::is_ported;
use fj_core::event::{effect_handlers, EffectRef};
use fj_core::fj_data::{mega, Ailment, GlobalField, SideField, Type};
use fj_core::{Battle, BattleOption, MonRef, Phase, Stat, StatReason, SwitchPolicy, TypeList};
use fj_search::policy::PolicySink;
use fj_search::PreparedTeam;
use pyo3::exceptions::{PyIndexError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyString};

use crate::convert;
use crate::errors::{self, catch_engine};
use crate::search::{search_err, PyBotPolicy, PyProbeResult, PySearchConfig};

fn bad(msg: impl Into<String>) -> PyErr {
    PyValueError::new_err(msg.into())
}

/// 効果のハンドラが全て移植済みか (`Battle::check_supported` の 1 効果版)。
fn ported(e: EffectRef) -> bool {
    effect_handlers(e).iter().all(|&(_, k)| is_ported(k))
}

/// 評価不能理由 (名前不明・技 5 個以上・未移植効果 check_supported)。空 = OK。
/// 未移植判定は特性・道具・技に加え、持ち物でメガシンカする場合はメガ形態の特性も見る。
#[pyfunction]
pub fn check_team(py: Python<'_>, team: &Bound<'_, PyAny>) -> PyResult<Vec<String>> {
    let mut out = Vec::new();
    let xs = match convert::sequence_items(team, "team") {
        Ok(xs) => xs,
        Err(e) => return Ok(vec![e.value(py).to_string()]),
    };
    if xs.is_empty() || xs.len() > 6 {
        out.push(format!("team: 1〜6 体 ({} 体)", xs.len()));
    }
    for (i, x) in xs.iter().enumerate() {
        let b = match convert::build_from_mapping(x) {
            Ok(b) => b,
            Err(e) => {
                out.push(format!("{i}: {}", e.value(py)));
                continue;
            }
        };
        let name = b.species.name();
        if !ported(EffectRef::Ability(b.ability)) {
            out.push(format!(
                "{name}: 特性 {} は未移植の効果を含む",
                b.ability.name()
            ));
        }
        if !ported(EffectRef::Item(b.item)) {
            out.push(format!(
                "{name}: 道具 {} は未移植の効果を含む",
                b.item.name()
            ));
        }
        for m in &b.moves {
            if !ported(EffectRef::Move(*m)) {
                out.push(format!("{name}: 技 {} は未移植の効果を含む", m.name()));
            }
        }
        for (stone, mega_form) in mega::mega_forms(b.species) {
            if *stone == b.item {
                for a in mega_form.data().abilities.iter().take(1) {
                    if !ported(EffectRef::Ability(*a)) {
                        out.push(format!(
                            "{name}: メガ形態 {} の特性 {} は未移植の効果を含む",
                            mega_form.name(),
                            a.name()
                        ));
                    }
                }
            }
        }
    }
    Ok(out)
}

/// 1 回解析して使い回すチーム (`PreparedTeam(team: TeamSpec)`, UnknownNameError)。
#[pyclass(name = "PreparedTeam", module = "fast_jpoke", frozen)]
pub struct PyPreparedTeam {
    pub inner: Arc<PreparedTeam>,
}

/// TeamSpec を解析して PreparedTeam を作る (jpoke `add_pokemon` と同手順)。
pub fn prepare_team(team: &Bound<'_, PyAny>) -> PyResult<PreparedTeam> {
    let builds = convert::team_spec(team)?;
    let mons = builds.iter().map(convert::prepare_pokemon).collect();
    Ok(PreparedTeam {
        builds: builds.into_iter().collect(),
        mons,
    })
}

#[pymethods]
impl PyPreparedTeam {
    #[new]
    fn new(team: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(PyPreparedTeam {
            inner: Arc::new(prepare_team(team)?),
        })
    }
    fn __len__(&self) -> usize {
        self.inner.mons.len()
    }
    /// 種族名 (team 添字順)。
    #[getter]
    fn names(&self) -> Vec<&'static str> {
        self.inner.builds.iter().map(|b| b.species.name()).collect()
    }
    fn __repr__(&self) -> String {
        format!("PreparedTeam({:?})", self.names())
    }
}

/// TeamSpec | PreparedTeam → PreparedTeam。
pub fn extract_team(obj: &Bound<'_, PyAny>) -> PyResult<Arc<PreparedTeam>> {
    if let Ok(t) = obj.cast::<PyPreparedTeam>() {
        return Ok(Arc::clone(&t.get().inner));
    }
    Ok(Arc::new(prepare_team(obj)?))
}

fn phase_name(p: Phase) -> &'static str {
    match p {
        Phase::None => "",
        Phase::Selection => "selection",
        Phase::Action => "action",
        Phase::Switch => "switch",
    }
}

/// `fast_jpoke.Battle`。mon は (seat, team_index)。
#[pyclass(name = "Battle", module = "fast_jpoke")]
pub struct PyBattle {
    pub inner: Battle,
}

impl PyBattle {
    fn mon_ref(&self, seat: u8, idx: u8) -> PyResult<MonRef> {
        if seat > 1 {
            return Err(PyIndexError::new_err(format!("seat: 0|1 ({seat})")));
        }
        let n = self.inner.state(seat).team.len();
        if idx as usize >= n {
            return Err(PyIndexError::new_err(format!("team_index: 0..{n} ({idx})")));
        }
        Ok(MonRef::new(seat, idx))
    }
    /// 場に出ている個体だけを受け付ける `mon_ref` (登場時に消える状態の設定用)。
    fn active_ref(&self, seat: u8, idx: u8) -> PyResult<MonRef> {
        let r = self.mon_ref(seat, idx)?;
        if self.inner.active(seat) != Some(r) {
            return Err(bad(format!(
                "{}は場に出ていないため、設定できない",
                self.inner.mon(r).name().name()
            )));
        }
        Ok(r)
    }
    fn check_seat(seat: u8) -> PyResult<()> {
        if seat > 1 {
            return Err(PyIndexError::new_err(format!("seat: 0|1 ({seat})")));
        }
        Ok(())
    }
    fn require_started(&self) -> PyResult<()> {
        if self.inner.turn < 0 {
            return Err(errors::engine("Battle is not started. Call start() first."));
        }
        Ok(())
    }
    fn guard<R>(&mut self, f: impl FnOnce(&mut Battle) -> PyResult<R>) -> PyResult<R> {
        let (seed, turn) = (self.inner.seed, self.inner.turn);
        let b = &mut self.inner;
        catch_engine(seed, turn, || f(b))
    }
}

/// `set_ailment` の引数の変換と検査 (jpoke `Battle.set_ailment` の ValueError と同じ条件)。
pub(crate) fn ailment_args(
    name: &str,
    count: Option<i32>,
    elapsed: Option<i32>,
) -> PyResult<(Ailment, Option<i8>, Option<u8>)> {
    let a = convert::ailment(name)?;
    let count = count.map(count_i8).transpose()?;
    let sleep_over = a == Ailment::Sleep && count.is_none() && elapsed.is_some_and(|e| e >= 3);
    let elapsed = elapsed
        .map(|e| u8::try_from(e).ok().filter(|_| !sleep_over))
        .map(|e| e.ok_or_else(|| bad(format!("elapsed_turns: 指定が不正 ({name} {elapsed:?})"))))
        .transpose()?;
    Ok((a, count, elapsed))
}

/// `activate_side_field(amount=)` の検査。
pub(crate) fn side_amount(s: SideField, amount: i32) -> PyResult<u16> {
    let ok = matches!(
        s,
        SideField::Wish | SideField::FutureSight | SideField::DoomDesire
    );
    u16::try_from(amount)
        .ok()
        .filter(|_| ok)
        .ok_or_else(|| bad(format!("amount: 指定が不正 ({} {amount})", s.name())))
}

fn count_i8(count: i32) -> PyResult<i8> {
    i8::try_from(count).map_err(|_| bad(format!("count: -128..127 ({count})")))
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
        if !(1..=6).contains(&n_selected) {
            return Err(bad(format!("n_selected: 1..6 ({n_selected})")));
        }
        let t0 = extract_team(team0)?;
        let t1 = extract_team(team1)?;
        let opt = BattleOption {
            terastal,
            mega_evolution,
            open_sheet,
            ..BattleOption::default()
        };
        let mut b = Battle::new([t0.mons.clone(), t1.mons.clone()], seed, n_selected, opt);
        b.set_logging(logging);
        Ok(PyBattle { inner: b })
    }

    /// selections: 各席の選出 (team 添字)。
    fn start(&mut self, selections: (Vec<u8>, Vec<u8>)) -> PyResult<()> {
        if self.inner.turn >= 0 {
            return Err(errors::engine("Battle already started."));
        }
        let sels = [selections.0, selections.1];
        for (seat, sel) in sels.iter().enumerate() {
            let n = self.inner.state(seat as u8).team.len();
            if sel.is_empty() || sel.len() > n {
                return Err(bad(format!(
                    "selections[{seat}]: 1..{n} 体 ({} 体)",
                    sel.len()
                )));
            }
            for (k, &i) in sel.iter().enumerate() {
                if i as usize >= n || sel[..k].contains(&i) {
                    return Err(bad(format!("selections[{seat}]: 不正な添字 {i}")));
                }
            }
        }
        self.guard(|b| {
            b.start([&sels[0], &sels[1]]);
            Ok(())
        })
    }

    /// InvalidCommandError (`Battle::try_step`)。GIL 解放。
    fn step(&mut self, py: Python<'_>, cmd0: &str, cmd1: &str) -> PyResult<()> {
        let cmds = [convert::command(cmd0)?, convert::command(cmd1)?];
        self.require_started()?;
        // 範囲外の技スロット・交代先も try_step が実行前に弾く (盤面不変)。
        self.guard(|b| {
            py.detach(|| b.try_step(cmds))
                .map_err(errors::invalid_command)
        })
    }

    /// policies: "first" | "random" | BotPolicy の 2 要素 (既定 ("first", "first"))。GIL 解放。
    /// 方策は呼び出し中だけ差し替え、終了後に元へ戻す。
    #[pyo3(signature = (max_turns = 100, policies = None))]
    fn play_out(
        &mut self,
        py: Python<'_>,
        max_turns: i32,
        policies: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<()> {
        self.require_started()?;
        let mut pols = [SwitchPolicy::FirstLegal, SwitchPolicy::FirstLegal];
        let mut sinks = Vec::new();
        if let Some(p) = policies.filter(|p| !p.is_none()) {
            let xs = convert::sequence_items(p, "policies")?;
            if xs.len() != 2 {
                return Err(bad("policies: 2 要素が必要"));
            }
            for (dst, x) in pols.iter_mut().zip(&xs) {
                if let Ok(s) = x.cast::<PyString>() {
                    *dst = match s.to_str()? {
                        "first" => SwitchPolicy::FirstLegal,
                        "random" => SwitchPolicy::SharedRandom,
                        o => {
                            return Err(bad(format!(
                                "policies: \"first\"|\"random\"|BotPolicy ({o:?})"
                            )))
                        }
                    };
                } else if let Ok(bp) = x.cast::<PyBotPolicy>() {
                    let sink = Arc::new(PolicySink::default());
                    let pol = Arc::clone(&bp.get().inner);
                    let s2 = Arc::clone(&sink);
                    *dst = catch_engine(self.inner.seed, self.inner.turn, || {
                        Ok(pol.into_switch_policy(s2))
                    })?;
                    sinks.push(sink);
                } else {
                    return Err(PyTypeError::new_err(
                        "policies: \"first\"|\"random\"|BotPolicy",
                    ));
                }
            }
        }
        let old = std::mem::replace(&mut self.inner.policies, pols);
        let r = self.guard(|b| {
            py.detach(|| b.play_out(max_turns));
            Ok(())
        });
        self.inner.policies = old;
        r?;
        for s in sinks {
            if let Some(e) = s.error.lock().unwrap().take() {
                return Err(search_err(e));
            }
        }
        Ok(())
    }

    /// jpoke `Command.name` のリスト。ターン間 (phase="") は行動コマンド。
    fn available_commands(&mut self, seat: u8) -> PyResult<Vec<String>> {
        Self::check_seat(seat)?;
        self.require_started()?;
        self.guard(|b| {
            let cmds = if b.phase == Phase::None {
                b.available_action_commands(seat)
            } else {
                b.available_commands(seat)
            };
            Ok(cmds.iter().map(|c| c.name()).collect())
        })
    }

    // --- 同期 (decision._probe 用, bot `decision.py` `_sync_mon`/`_apply_field`)
    /// 直接代入 (イベントなし, clamp(0, max_hp))。
    fn set_hp(&mut self, seat: u8, idx: u8, hp: i32) -> PyResult<()> {
        let r = self.mon_ref(seat, idx)?;
        let mon = self.inner.mon_mut(r);
        mon.hp = hp.clamp(0, mon.max_hp() as i32) as u16;
        Ok(())
    }
    /// 直接代入 (clamp(0, data.pp))。
    fn set_pp(&mut self, seat: u8, idx: u8, slot: u8, pp: i32) -> PyResult<()> {
        let r = self.mon_ref(seat, idx)?;
        let mon = self.inner.mon_mut(r);
        let n = mon.moves.len();
        let m = mon
            .moves
            .get_mut(slot as usize)
            .ok_or_else(|| PyIndexError::new_err(format!("slot: 0..{n} ({slot})")))?;
        let max = m.id.data().pp.min(u8::MAX as u32) as i32;
        m.pp = pp.clamp(0, max) as u8;
        Ok(())
    }
    /// jpoke `set_ailment(mon, name)` (overwrite=True)。`""` は状態異常を解除。
    /// `force=True` は無効化の判定・イベント・ログなしでそのまま入れる (jpoke `set_ailment(force=True)`)。
    /// `elapsed_turns` は経過ターン (もうどく: ダメージを受けた回数、ねむり: 減ったカウント、こおり: 動けなかった回数)。
    /// ねむりで `count` (残り) を省くと、その経過でまだ眠っていることを条件に抽選する (3 以上は ValueError)。
    #[pyo3(signature = (seat, idx, name, force = false, count = None, elapsed_turns = None))]
    fn set_ailment(
        &mut self,
        seat: u8,
        idx: u8,
        name: &str,
        force: bool,
        count: Option<i32>,
        elapsed_turns: Option<i32>,
    ) -> PyResult<bool> {
        let r = self.mon_ref(seat, idx)?;
        let (a, count, elapsed) = ailment_args(name, count, elapsed_turns)?;
        self.guard(|b| {
            Ok(if force {
                b.force_ailment(r, a, count, elapsed)
            } else if a == Ailment::None {
                b.remove_ailment(r)
            } else {
                b.apply_ailment(
                    r,
                    a,
                    AilmentOpts {
                        count,
                        overwrite: true,
                        elapsed_turns: elapsed.unwrap_or(0),
                        ..Default::default()
                    },
                )
            })
        })
    }
    /// jpoke `set_volatile(mon, name, count)` (シナリオ構築用)。付与できたら True。
    /// `move_name` は こだわり・アンコール・かなしばり の技、`hp` は みがわり の残り HP、`bind_damage_ratio` は
    /// バインドのダメージの割合 (しめつけバンドなら 1/6)。`source` は原因の個体 `(seat, idx)` (ログと、付与を防ぐ効果の判定用)。
    /// 解除に使う「かけた側」は常に場の相手で、付与した時点の相手が場を離れると解ける。
    #[pyo3(signature = (seat, idx, name, count = None, move_name = None, hp = 0, bind_damage_ratio = 0.125, source = None))]
    #[allow(clippy::too_many_arguments)]
    fn set_volatile(
        &mut self,
        seat: u8,
        idx: u8,
        name: &str,
        count: Option<i16>,
        move_name: Option<&str>,
        hp: u16,
        bind_damage_ratio: f64,
        source: Option<(u8, u8)>,
    ) -> PyResult<bool> {
        let r = self.mon_ref(seat, idx)?;
        let v = convert::volatile(name)?;
        let init = fj_core::VolatileInit {
            count,
            move_name: move_name.map(convert::move_id).transpose()?,
            hp,
            bind_damage_ratio,
            source: source.map(|(s, i)| self.mon_ref(s, i)).transpose()?,
        };
        self.guard(|b| Ok(b.apply_volatile(r, v, init)))
    }
    /// jpoke `modify_stats(mon, boosts)`。イベント発火あり (0 は除く、挿入順)。実変化があれば True。
    fn modify_stats(&mut self, seat: u8, idx: u8, boosts: &Bound<'_, PyAny>) -> PyResult<bool> {
        let r = self.mon_ref(seat, idx)?;
        let mut v: Vec<(Stat, i8)> = Vec::new();
        for (k, x) in convert::mapping_items(boosts)? {
            let s = convert::stat(&k.extract::<String>()?)?;
            if s == Stat::Hp {
                return Err(bad("boosts: hp は指定できない"));
            }
            let x: i64 = x.extract()?;
            let x = i8::try_from(x).map_err(|_| bad(format!("boosts: {x}")))?;
            if x != 0 {
                v.push((s, x));
            }
        }
        if v.is_empty() {
            return Ok(false);
        }
        self.guard(|b| Ok(!b.modify_stats(r, &v, None, StatReason::None).is_empty()))
    }
    /// jpoke `set_boosts(mon, boosts)`: ランクを絶対値で設定 (無い能力は 0)。イベント・ログなし。
    /// `hp`・不明な能力名・-6〜+6 の範囲外は ValueError (盤面は変わらない)。
    fn set_boosts(&mut self, seat: u8, idx: u8, boosts: &Bound<'_, PyAny>) -> PyResult<()> {
        let r = self.mon_ref(seat, idx)?;
        let mut v: Vec<(Stat, i8)> = Vec::new();
        for (k, x) in convert::mapping_items(boosts)? {
            let s = convert::stat(&k.extract::<String>()?)?;
            if s == Stat::Hp {
                return Err(bad("boosts: hp は指定できない"));
            }
            let x: i64 = x.extract()?;
            if !(-6..=6).contains(&x) {
                return Err(bad(format!("boosts: -6..6 ({x})")));
            }
            v.push((s, x as i8));
        }
        self.inner.set_boosts(r, &v);
        Ok(())
    }
    /// jpoke `set_type_override(mon, types)`: 一時的に変わったタイプを指定値にする (盤面の再現用)。
    /// `types` は追加タイプを含む「いまのタイプ」全体 (空 = タイプなし)、None は元のタイプに戻す。イベント・ログなし。
    /// 場に出ていない個体・不正なタイプ (不明・ステラ・重複・5 つ以上) は ValueError (盤面は変わらない)。
    fn set_type_override(&mut self, seat: u8, idx: u8, types: Option<Vec<String>>) -> PyResult<()> {
        let r = self.active_ref(seat, idx)?;
        let v = match types {
            None => None,
            Some(names) => {
                let mut v = TypeList::new();
                for n in &names {
                    let t = Type::from_name(n)
                        .filter(|t| !matches!(t, Type::None | Type::Stellar) && !v.contains(t))
                        .filter(|_| v.len() < 4)
                        .ok_or_else(|| bad(format!("types: 指定が不正 ({names:?})")))?;
                    v.push(t);
                }
                Some(v)
            }
        };
        self.inner.mon_mut(r).set_type_override(v);
        Ok(())
    }
    /// jpoke `get_type_override(mon)`: 一時的に変わっているタイプ全体。変化していなければ None。
    fn get_type_override(&self, seat: u8, idx: u8) -> PyResult<Option<Vec<&'static str>>> {
        let r = self.mon_ref(seat, idx)?;
        let t = self.inner.mon(r).type_override();
        Ok(t.map(|t| t.iter().map(|t| t.name()).collect()))
    }
    /// jpoke `set_ability_activated(mon, activated)`: 1 回の登場で 1 度だけ発動する特性
    /// (へんげんじざい・リベロ・おもかげやどし) をこの登場で使用済みにする。イベント・ログなし。
    /// 退場するか特性が変わる (メガシンカを含む) と未使用に戻る。場に出ていない個体は ValueError。
    #[pyo3(signature = (seat, idx, activated = true))]
    fn set_ability_activated(&mut self, seat: u8, idx: u8, activated: bool) -> PyResult<()> {
        let r = self.active_ref(seat, idx)?;
        self.inner.mon_mut(r).ability.activated_since_switch_in = activated;
        Ok(())
    }
    /// jpoke `get_ability_activated(mon)`。
    fn get_ability_activated(&self, seat: u8, idx: u8) -> PyResult<bool> {
        let r = self.mon_ref(seat, idx)?;
        Ok(self.inner.mon(r).ability.activated_since_switch_in)
    }
    /// jpoke `set_ability_count(mon, count)`: 特性が登場後に数えている値 (盤面の再現用)。スロースタート は登場後に過ぎた
    /// ターン終了の回数、そうだいしょう は登場した時点で倒れていた味方の延べ回数 (最大 5)。イベント・ログなし。
    /// 退場するか特性が変わると 0 から数え直す。場に出ていない個体・負の値は ValueError。
    fn set_ability_count(&mut self, seat: u8, idx: u8, count: i32) -> PyResult<()> {
        let r = self.active_ref(seat, idx)?;
        let c = u8::try_from(count).map_err(|_| bad(format!("count: 0..255 ({count})")))?;
        self.inner.set_ability_count(r, c);
        Ok(())
    }
    /// jpoke `get_ability_count(mon)`。
    fn get_ability_count(&self, seat: u8, idx: u8) -> PyResult<i16> {
        let r = self.mon_ref(seat, idx)?;
        Ok(self.inner.mon(r).ability.count)
    }
    /// jpoke `set_fainted_count(player, count)`: その席のポケモンがひんしになった延べ回数。これから登場する
    /// そうだいしょう の威力が決まる (場に出ている個体の補正は変えない)。負の値は ValueError。
    fn set_fainted_count(&mut self, seat: u8, count: i32) -> PyResult<()> {
        Self::check_seat(seat)?;
        let c = u8::try_from(count).map_err(|_| bad(format!("count: 0..255 ({count})")))?;
        self.inner.state_mut(seat).total_fainted_count = c;
        Ok(())
    }
    /// jpoke `get_fainted_count(player)`。
    fn get_fainted_count(&self, seat: u8) -> PyResult<u8> {
        Self::check_seat(seat)?;
        Ok(self.inner.state(seat).total_fainted_count)
    }
    /// jpoke `set_times_hit(mon, count)`: この登場で攻撃技を受けた回数 (盤面の再現用)。ふんどのこぶし の威力が
    /// 1 回につき +50 (最大 350)。退場で 0。イベント・ログなし。場に出ていない個体・負の値は ValueError。
    fn set_times_hit(&mut self, seat: u8, idx: u8, count: i32) -> PyResult<()> {
        let r = self.active_ref(seat, idx)?;
        let c = u8::try_from(count).map_err(|_| bad(format!("count: 0..255 ({count})")))?;
        self.inner.mon_mut(r).mem_switch.times_hit = c;
        Ok(())
    }
    /// jpoke `get_times_hit(mon)`。
    fn get_times_hit(&self, seat: u8, idx: u8) -> PyResult<u8> {
        let r = self.mon_ref(seat, idx)?;
        Ok(self.inner.mon(r).mem_switch.times_hit)
    }
    /// jpoke `set_last_move(mon, name, succeeded)`: この登場で最後に行った行動 (盤面の再現用)。まもる系・みちづれの
    /// 連続使用、アンコール・かなしばり等の対象、であいがしら等の判定に効く。イベント・ログ・PP の消費なし。
    /// `name=None` は技を出していない (`succeeded=True` なら登場後に未行動)。場に出ていない個体・不明な技は ValueError。
    #[pyo3(signature = (seat, idx, name, succeeded = true))]
    fn set_last_move(
        &mut self,
        seat: u8,
        idx: u8,
        name: Option<&str>,
        succeeded: bool,
    ) -> PyResult<()> {
        let r = self.active_ref(seat, idx)?;
        let mv = name.map(convert::move_id).transpose()?;
        self.inner.set_last_move(r, mv, succeeded);
        Ok(())
    }
    /// jpoke `Pokemon.last_move_name`: この登場で最後に使った技 (無ければ None)。
    fn get_last_move(&self, seat: u8, idx: u8) -> PyResult<Option<&'static str>> {
        let r = self.mon_ref(seat, idx)?;
        Ok(self.inner.mon(r).last_move_name().map(|m| m.name()))
    }
    /// `overwrite=True` は同じ天候が既に有効なら残りターンを `count` に合わせる (イベントなし)。
    #[pyo3(signature = (name, count, overwrite = false))]
    fn set_weather(&mut self, name: &str, count: i32, overwrite: bool) -> PyResult<bool> {
        let w = convert::weather(name)?;
        let c = count_i8(count)?;
        self.guard(|b| Ok((overwrite && b.refresh_weather(w, c)) || b.set_weather(w, c)))
    }
    #[pyo3(signature = (name, count, overwrite = false))]
    fn set_terrain(&mut self, name: &str, count: i32, overwrite: bool) -> PyResult<bool> {
        let t = convert::terrain(name)?;
        let c = count_i8(count)?;
        self.guard(|b| Ok((overwrite && b.refresh_terrain(t, c)) || b.set_terrain(t, c)))
    }
    /// `amount` は ねがいごとの回復量、みらいよち・はめつのねがいのダメージ (HP の実数値)。`count` は発動までに残る
    /// ターン終了の回数。ほかの効果への `amount` は ValueError。
    #[pyo3(signature = (seat, name, count, amount = None))]
    fn activate_side_field(
        &mut self,
        seat: u8,
        name: &str,
        count: i32,
        amount: Option<i32>,
    ) -> PyResult<bool> {
        Self::check_seat(seat)?;
        let s = convert::side_field(name)?;
        let c = count_i8(count)?;
        let amount = amount.map(|a| side_amount(s, a)).transpose()?;
        self.guard(|b| {
            Ok(match amount {
                Some(a) => b.activate_side_field_amount(seat, s, c, a),
                None => b.activate_side_field(seat, s, c),
            })
        })
    }
    fn activate_global_field(&mut self, name: &str, count: i32) -> PyResult<bool> {
        let g = convert::global_field(name)?;
        let c = count_i8(count)?;
        self.guard(|b| Ok(b.activate_global_field(g, c)))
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
        self.inner.finished()
    }
    #[getter]
    fn phase(&self) -> &'static str {
        phase_name(self.inner.phase)
    }
    #[getter]
    fn seed(&self) -> u32 {
        self.inner.seed
    }
    #[getter]
    fn unsupported(&self) -> bool {
        self.inner.unsupported
    }
    #[getter]
    fn n_selected(&self) -> u8 {
        self.inner.n_selected
    }
    /// `[{name, hp, max_hp, ailment, boosts, moves:[{name,pp,revealed}], item, ability, megaevolved, revealed,
    /// stats, types, terastallized, tera_type, item_revealed, ability_revealed}]`。
    fn team(&self, py: Python<'_>, seat: u8) -> PyResult<Py<PyAny>> {
        Self::check_seat(seat)?;
        let out = PyList::empty(py);
        for mon in &self.inner.state(seat).team {
            let d = PyDict::new(py);
            d.set_item("name", mon.species.name())?;
            d.set_item("hp", mon.hp)?;
            d.set_item("max_hp", mon.max_hp())?;
            d.set_item("ailment", mon.ailment.id.name())?;
            let boosts = PyDict::new(py);
            for s in &Stat::ALL[1..] {
                boosts.set_item(s.name(), mon.boosts[s.idx()])?;
            }
            d.set_item("boosts", boosts)?;
            let moves = PyList::empty(py);
            for m in &mon.moves {
                let md = PyDict::new(py);
                md.set_item("name", m.id.name())?;
                md.set_item("pp", m.pp)?;
                md.set_item("revealed", m.revealed)?;
                moves.append(md)?;
            }
            d.set_item("moves", moves)?;
            d.set_item("item", mon.item.id.name())?;
            d.set_item("item_revealed", mon.item.revealed)?;
            d.set_item("ability", mon.ability.id.name())?;
            d.set_item("ability_revealed", mon.ability.revealed)?;
            d.set_item("megaevolved", mon.megaevolved())?;
            d.set_item("terastallized", mon.is_terastallized)?;
            d.set_item("tera_type", mon.tera_type.name())?;
            d.set_item("revealed", mon.revealed)?;
            d.set_item("stats", PyList::new(py, mon.stats)?)?;
            d.set_item(
                "types",
                PyList::new(py, mon.types().iter().map(|t| t.name()))?,
            )?;
            out.append(d)?;
        }
        Ok(out.into_any().unbind())
    }
    fn active_index(&self, seat: u8) -> PyResult<Option<u8>> {
        Self::check_seat(seat)?;
        Ok(self.inner.state(seat).active)
    }
    fn selected(&self, seat: u8) -> PyResult<Vec<u32>> {
        Self::check_seat(seat)?;
        // Vec<u8> は bytes になるため u32 で返す。
        Ok(self
            .inner
            .state(seat)
            .selected
            .iter()
            .map(|&i| i as u32)
            .collect())
    }
    /// `{weather:(name,count), terrain:(name,count), global:{name:count}, sides:[{name:count},{..}]}`
    /// (bot_adapter._field_state 互換: 有効な場のみ。天候・地形なしは ("", 0))。
    fn field(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let b = &self.inner;
        let out = PyDict::new(py);
        let w = b.weather.current;
        let wc = b.weather.slots[w as usize].count;
        out.set_item(
            "weather",
            (w.name(), if w.name().is_empty() { 0 } else { wc }),
        )?;
        let t = b.terrain.current;
        let tc = b.terrain.slots[t as usize].count;
        out.set_item(
            "terrain",
            (t.name(), if t.name().is_empty() { 0 } else { tc }),
        )?;
        let g = PyDict::new(py);
        for f in GlobalField::ALL {
            let s = &b.global.slots[f as usize];
            if s.is_active() {
                g.set_item(f.name(), s.count)?;
            }
        }
        out.set_item("global", g)?;
        let sides = PyList::empty(py);
        for side in &b.sides {
            let d = PyDict::new(py);
            for f in SideField::ALL {
                let s = &side.slots[f as usize];
                if s.is_active() {
                    d.set_item(f.name(), s.count)?;
                }
            }
            sides.append(d)?;
        }
        out.set_item("sides", sides)?;
        Ok(out.into_any().unbind())
    }
    /// jpoke `calc_damages(attacker, defender, move, critical)`。move は技名または攻撃側の技スロット番号。
    #[pyo3(signature = (atk, dfn, r#move, critical = false))]
    fn calc_damages(
        &mut self,
        atk: (u8, u8),
        dfn: (u8, u8),
        r#move: &Bound<'_, PyAny>,
        critical: bool,
    ) -> PyResult<Vec<i64>> {
        let a = self.mon_ref(atk.0, atk.1)?;
        let d = self.mon_ref(dfn.0, dfn.1)?;
        let mv = if let Ok(s) = r#move.cast::<PyString>() {
            convert::move_id(s.to_str()?)?
        } else {
            let slot: usize = r#move
                .extract()
                .map_err(|_| PyTypeError::new_err("move: 技名 (str) かスロット番号 (int)"))?;
            let mon = self.inner.mon(a);
            mon.moves
                .get(slot)
                .ok_or_else(|| PyIndexError::new_err(format!("move slot: {slot}")))?
                .id
        };
        self.guard(|b| {
            b.try_query_calc_damages(a, d, mv, critical)
                .map(|r| r.to_vec())
                .map_err(PyValueError::new_err)
        })
    }
    /// 攻撃側 atk が dfn に使う技が、dfn の特性・持ち物で無効になるか (相性による無効は含まない。控えどうしでもよい)。
    fn move_nullified(&self, atk: (u8, u8), dfn: (u8, u8), r#move: &str) -> PyResult<bool> {
        let (a, d) = (self.mon_ref(atk.0, atk.1)?, self.mon_ref(dfn.0, dfn.1)?);
        Ok(fj_core::engine::immunity::move_nullified(
            self.inner.mon(a),
            self.inner.mon(d),
            convert::move_id(r#move)?,
        ))
    }
    /// jpoke `Battle.set_observation_estimates(observer, estimates)`: 席 `observer` の観測 (`probe` の探索を含む)
    /// で相手の未公開情報 (性格・努力値・未公開の特性/持ち物/技・未登場の選出) の代わりに入れる推定値を登録する。
    /// estimates: `{相手 team の添字: ObservationEstimate}` (jpoke の `ObservationEstimate`・`fast_jpoke.ObservationEstimate`・
    /// 同じキーの dict のいずれでもよい)。None / 空なら登録を消す。範囲外の添字は ValueError。
    #[pyo3(signature = (observer, estimates))]
    fn set_observation_estimates(
        &mut self,
        observer: u8,
        estimates: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<()> {
        Self::check_seat(observer)?;
        let est = convert::observation_estimates(estimates)?;
        self.inner
            .set_observation_estimates(observer, &est)
            .map_err(bad)
    }
    /// fj-search `policy::switch_risks` → `{team 添字: 被ダメ率}` (sel 順)。
    fn switch_risks(&mut self, py: Python<'_>, seat: u8, sel: Vec<u8>) -> PyResult<Py<PyAny>> {
        Self::check_seat(seat)?;
        self.require_started()?;
        let n = self.inner.state(seat).team.len();
        if let Some(i) = sel.iter().find(|&&i| i as usize >= n) {
            return Err(PyIndexError::new_err(format!("sel: 不正な添字 {i}")));
        }
        let risks = self.guard(|b| Ok(fj_search::policy::switch_risks(b, seat, &sel)))?;
        let d = PyDict::new(py);
        for (i, r) in risks {
            d.set_item(i, r)?;
        }
        Ok(d.into_any().unbind())
    }
    /// fj-search `search::probe` (decision `_probe` の `battle.step()` 以降)。GIL 解放。
    fn probe(&mut self, py: Python<'_>, seat: u8, cfg: &PySearchConfig) -> PyResult<PyProbeResult> {
        Self::check_seat(seat)?;
        self.require_started()?;
        let cfg = cfg.inner.clone();
        let r = self.guard(|b| Ok(py.detach(|| fj_search::probe(b, seat, &cfg))))?;
        Ok(PyProbeResult {
            inner: r.map_err(search_err)?,
        })
    }
    /// 状態ベースの将来価値 Φ(seat) - Φ(相手) (bot `future_value.future_value`)。表は `root` (省略時は self) で作る
    /// (bot `RootTables.build(root, seat, opp, params)`)。params は bot の TUNABLE 名 (`FV_HORIZON` ...)。
    #[pyo3(signature = (seat, params = None, root = None))]
    fn future_value(
        &self,
        seat: u8,
        params: Option<&Bound<'_, PyAny>>,
        root: Option<PyRef<'_, PyBattle>>,
    ) -> PyResult<f64> {
        Self::check_seat(seat)?;
        self.require_started()?;
        let p = crate::search::fv_params_from(params)?;
        let t = match &root {
            Some(r) => {
                r.require_started()?;
                fj_search::RootTables::build(&r.inner, seat, p)
            }
            None => fj_search::RootTables::build(&self.inner, seat, p),
        };
        Ok(fj_search::future_value(&self.inner, &t))
    }
    /// 学習価値関数 (fj_search::value_net) の学習データ用。席 `seat` の観測の特徴量 `(root, child)`。
    /// child は `cmds` (席順の Command 名) を探索と同じ設定で 1 手進めた盤面 (決着・不正な手・cmds なしは None)。
    /// 各要素は `(自分側の特徴量, 相手側の特徴量)`。`version` は特徴量の版 (`value_feature_names`)。
    #[allow(clippy::type_complexity)]
    #[pyo3(signature = (seat, cfg, cmds = None, version = 1))]
    fn vf_samples(
        &self,
        seat: u8,
        cfg: &PySearchConfig,
        cmds: Option<(String, String)>,
        version: u32,
    ) -> PyResult<((Vec<f32>, Vec<f32>), Option<(Vec<f32>, Vec<f32>)>)> {
        Self::check_seat(seat)?;
        self.require_started()?;
        let cmds = match cmds {
            Some((a, b)) => Some([convert::command(&a)?, convert::command(&b)?]),
            None => None,
        };
        let version = crate::search::feature_version(version)?;
        let v = |[a, b]: [Vec<f32>; 2]| (a, b);
        let (r, c) = fj_search::vf_samples(&self.inner, seat, &cfg.inner, cmds, version)
            .map_err(search_err)?;
        Ok((v(r), c.map(v)))
    }
    /// 探索の葉の標本 `n` 個 (深さ 1 / 2 半々) と、そこから `k` 回最後まで続けた席 `seat` の勝率 (fj_search::playout)。
    /// `(深さ, 自分側の特徴量, 相手側の特徴量, 生の盤面の ID, 生の盤面の数値, 勝率)` の列。
    /// `version` は `vf_samples` と同じ。
    #[allow(clippy::type_complexity)]
    #[pyo3(signature = (seat, cfg, n, k, seed, version = 1))]
    fn leaf_samples(
        &self,
        py: Python<'_>,
        seat: u8,
        cfg: &PySearchConfig,
        n: usize,
        k: u32,
        seed: u64,
        version: u32,
    ) -> PyResult<Vec<(u8, Vec<f32>, Vec<f32>, Vec<u16>, Vec<f32>, f32)>> {
        Self::check_seat(seat)?;
        self.require_started()?;
        let version = crate::search::feature_version(version)?;
        let (b, c) = (&self.inner, &cfg.inner);
        let r = py
            .detach(|| fj_search::playout::leaf_samples(b, seat, c, n, k.max(1), seed, version))
            .map_err(search_err)?;
        Ok(r.into_iter()
            .map(|s| {
                let ((i, v), [a, b]) = (s.raw, s.x);
                (s.ply, a, b, i, v, s.win)
            })
            .collect())
    }
    /// 根の手の組ごとに `k` 回最後まで続けた勝率 `(自分の手, 相手の手, 行列)`。`opp` で相手の手を絞る
    /// (`"auto"` = 相手が続きの対戦と同じ方策で選ぶ手だけ)。
    #[allow(clippy::type_complexity)]
    #[pyo3(signature = (seat, cfg, k, opp = None))]
    fn rollout_matrix(
        &self,
        py: Python<'_>,
        seat: u8,
        cfg: &PySearchConfig,
        k: u32,
        opp: Option<Vec<String>>,
    ) -> PyResult<(Vec<String>, Vec<String>, Vec<Vec<f64>>)> {
        use fj_search::playout as p;
        Self::check_seat(seat)?;
        self.require_started()?;
        let (b, c) = (&self.inner, &cfg.inner);
        let opp = match opp {
            Some(v) if v == ["auto"] => Some(vec![
                p::playout_move(b, seat, 1 - seat, c).map_err(search_err)?
            ]),
            Some(v) => Some(
                v.iter()
                    .map(|x| convert::command(x))
                    .collect::<PyResult<Vec<_>>>()?,
            ),
            None => None,
        };
        let (my, op, vals) = py
            .detach(|| p::rollout_matrix(b, seat, c, k.max(1), opp.as_deref()))
            .map_err(search_err)?;
        let n = op.len().max(1);
        let name = |v: Vec<fj_core::Command>| v.into_iter().map(convert::command_name).collect();
        Ok((
            name(my),
            name(op),
            vals.chunks(n).map(|r| r.to_vec()).collect(),
        ))
    }
    /// この盤面から `k` 回最後まで続けた席 `seat` の勝率。
    fn playouts(&self, py: Python<'_>, seat: u8, cfg: &PySearchConfig, k: u32) -> PyResult<f64> {
        Self::check_seat(seat)?;
        self.require_started()?;
        let (b, c) = (&self.inner, &cfg.inner);
        py.detach(|| fj_search::playout::playouts(b, seat, c, k.max(1)))
            .map_err(search_err)
    }
    /// 盤面の完全な複製 (RNG 状態・ログ込み, jpoke `copy(reseed=False)`)。
    fn copy(&mut self) -> PyBattle {
        PyBattle {
            inner: self.inner.copy(false),
        }
    }
    fn __copy__(&mut self) -> PyBattle {
        self.copy()
    }
    /// logging=True 時。jpoke `EventLog.to_dict` 互換の dict 列。turn=None は現在のターン。
    #[pyo3(signature = (turn = None))]
    fn event_logs(&self, py: Python<'_>, turn: Option<i32>) -> PyResult<Py<PyAny>> {
        let out = PyList::empty(py);
        for e in self.inner.event_logs(turn) {
            out.append(convert::j_to_py(py, &e.to_j())?)?;
        }
        Ok(out.into_any().unbind())
    }
    fn __repr__(&self) -> String {
        format!(
            "Battle(seed={}, turn={}, phase={:?}, winner={:?})",
            self.inner.seed,
            self.inner.turn,
            phase_name(self.inner.phase),
            self.inner.winner
        )
    }
}

/// クラス・関数をモジュールに登録する。
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(check_team, m)?)?;
    m.add_class::<PyPreparedTeam>()?;
    m.add_class::<PyBattle>()?;
    Ok(())
}
