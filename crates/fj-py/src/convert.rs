//! 文字列 ↔ ID・TeamSpec・Command の変換を一本化 (PHASE4_5 §3.3)。所有: S5-PY。
//!
//! 日本語名、`""` = None。diff.rs の MonSpec 解析 (`build_pokemon`/`build_option`) はここへ移す。
#![allow(unused_variables, dead_code)] // 実装時に外す

use fj_core::fj_data::{Ability, Item, Move, Nature, Species, Type};
use fj_core::{Command, Pokemon, PokemonBuild, Stat};
use fj_search::{Belief, BeliefBuild};
use pyo3::prelude::*;

pub fn species(name: &str) -> PyResult<Species> {
    todo!("S5-PY")
}
pub fn move_id(name: &str) -> PyResult<Move> {
    todo!("S5-PY")
}
/// `""` → `Item::None`。
pub fn item(name: &str) -> PyResult<Item> {
    todo!("S5-PY")
}
/// `""` → `Ability::None`。
pub fn ability(name: &str) -> PyResult<Ability> {
    todo!("S5-PY")
}
/// `""` → まじめ (bot の正規化と同じ)。
pub fn nature(name: &str) -> PyResult<Nature> {
    todo!("S5-PY")
}
pub fn type_id(name: &str) -> PyResult<Type> {
    todo!("S5-PY")
}
/// jpoke の能力値キー ("H"/"A"/... または "hp"/"attack"/...: jpoke `PokemonBuild.to_kwargs` に合わせる)。
pub fn stat(name: &str) -> PyResult<Stat> {
    todo!("S5-PY")
}

/// jpoke `Command.name` ("MOVE_0", "SWITCH_2", "STRUGGLE" 等) → Command (`Command::from_name`)。
pub fn command(name: &str) -> PyResult<Command> {
    todo!("S5-PY")
}
pub fn command_name(c: Command) -> String {
    c.name()
}

/// 1 体の TeamSpec 要素 (`PokemonBuild.to_kwargs()` 形の Mapping: name, nature, level, ability, item, moves,
/// tera_type, gender, evs ({stat: 0..32} | [6]), ivs ({stat:int} | [6]))。
pub fn build_from_mapping(obj: &Bound<'_, PyAny>) -> PyResult<PokemonBuild> {
    todo!("S5-PY")
}

/// TeamSpec (Sequence[Mapping]) → 構築引数列 (1〜6 体)。
pub fn team_spec(obj: &Bound<'_, PyAny>) -> PyResult<Vec<PokemonBuild>> {
    todo!("S5-PY")
}

/// jpoke `add_pokemon` と同手順 (構築 → evs 部分上書き → ivs, keep_absolute)。
pub fn prepare_pokemon(b: &PokemonBuild) -> Pokemon {
    todo!("S5-PY")
}

/// BotPolicy の belief (`{mon 名: build kwargs}` = bot `fill_from_belief` の `by`) → Belief (挿入順保持)。
pub fn belief(obj: &Bound<'_, PyAny>) -> PyResult<Belief> {
    todo!("S5-PY")
}

/// build kwargs 1 つ → BeliefBuild。
pub fn belief_build(obj: &Bound<'_, PyAny>) -> PyResult<BeliefBuild> {
    todo!("S5-PY")
}
