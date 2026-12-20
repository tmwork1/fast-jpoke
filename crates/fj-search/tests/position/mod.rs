//! jpoke 局面 JSON (`tests/search/core_parity_gen.py` 形式) から fj の盤面と探索設定を再構築する。
//! `core_parity.rs` (テスト) と `examples/bench_search.rs` (ベンチ, `#[path]` で取り込み) が共用。
#![allow(dead_code)]

use fj_core::fj_data::{Ability, Item, Move, Nature, Species, Type};
use fj_core::log::json::J;
use fj_core::{Battle, BattleOption, Command, HpPolicy, Pokemon, PokemonBuild, SwitchPolicy};
use fj_search::{Aggregate, InterruptMode, SearchConfig, Threads};

pub fn name<T>(j: Option<&J>, f: impl Fn(&str) -> Option<T>, default: T) -> T {
    match j.and_then(J::as_str) {
        None | Some("") => default,
        Some(s) => f(s).unwrap_or_else(|| panic!("不明な名前 {s:?}")),
    }
}

pub fn six(j: &J) -> [u8; 6] {
    let a = j.as_arr().unwrap();
    std::array::from_fn(|i| a[i].as_i64().unwrap() as u8)
}

/// MonSpec → Pokemon (`tests/diff/jpoke_runner.build_pokemon` と同じ手順)。
pub fn build_pokemon(spec: &J) -> Pokemon {
    let sp = Species::from_name(spec.get("name").and_then(J::as_str).unwrap()).unwrap();
    let mut b = PokemonBuild::new(sp);
    b.nature = name(spec.get("nature"), Nature::from_name, b.nature);
    b.ability = name(spec.get("ability"), Ability::from_name, Ability::None);
    b.item = name(spec.get("item"), Item::from_name, Item::None);
    if let Some(ms) = spec.get("moves").and_then(J::as_arr) {
        b.moves = ms
            .iter()
            .map(|m| Move::from_name(m.as_str().unwrap()).unwrap())
            .collect();
    }
    b.tera_type = spec
        .get("tera_type")
        .and_then(J::as_str)
        .map(|t| Type::from_name(t).unwrap());
    let mut mon = Pokemon::new(&b);
    if let Some(e) = spec.get("evs") {
        mon.set_evs(six(e), HpPolicy::KeepAbsolute);
    }
    if let Some(i) = spec.get("ivs") {
        mon.set_ivs(six(i), HpPolicy::KeepAbsolute);
    }
    mon
}

pub fn build_position(case: &J) -> (Battle, u8) {
    let teams = case.get("teams").and_then(J::as_arr).unwrap();
    let t: [Vec<Pokemon>; 2] = std::array::from_fn(|i| {
        teams[i]
            .as_arr()
            .unwrap()
            .iter()
            .map(build_pokemon)
            .collect()
    });
    let seed = case.get("seed").and_then(J::as_i64).unwrap() as u32;
    let me = case.get("me").and_then(J::as_i64).unwrap() as u8;
    let opt = BattleOption {
        open_sheet: true,
        terastal: false,
        mega_evolution: true,
        ..BattleOption::default()
    };
    let mut b = Battle::new(t.map(|v| v.into_iter().collect()), seed, 3, opt);
    let script: arrayvec::ArrayVec<Command, 16> = case
        .get("op_script")
        .and_then(J::as_arr)
        .unwrap()
        .iter()
        .map(|c| Command::from_name(c.as_str().unwrap()).unwrap())
        .collect();
    b.policies[me as usize] = SwitchPolicy::FirstLegal;
    b.policies[1 - me as usize] = SwitchPolicy::Scripted(script);
    b.start([&[0, 1, 2], &[0, 1, 2]]);
    for _ in 0..case.get("turns").and_then(J::as_i64).unwrap() {
        b.step_auto();
    }
    (b, me)
}

pub fn config(case: &J, threads: Threads) -> SearchConfig {
    let c = case.get("cfg").unwrap();
    let f = |k: &str| c.get(k).and_then(J::as_f64).unwrap();
    SearchConfig {
        max_depth: c.get("depth").and_then(J::as_i64).unwrap() as u8,
        time_limit: None,
        aggregate: Aggregate::from_weight(f("w"), f("win_value")),
        boost_w: f("boost_w"),
        status_w: f("status_w"),
        interrupt: match c.get("interrupt").and_then(J::as_str).unwrap() {
            "fallback" => InterruptMode::Fallback,
            _ => InterruptMode::Nested,
        },
        threads,
        ..SearchConfig::default()
    }
}
