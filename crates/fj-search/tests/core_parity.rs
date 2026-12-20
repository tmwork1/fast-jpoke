//! jpoke MinimaxPlayer (decision `_ProbePlayer` 相当) との scores ビット一致 (S4-SRCH)。
//!
//! 局面と期待値は `tests/search/core_parity_gen.py` (jpoke) が生成する JSON。
//! - 既定: リポジトリの `tests/search/data/core_parity.json` (小さな固定セット)。
//! - `FJ_CORE_PARITY=<path>`: 任意の JSON (`tests/search/test_core_parity.py` が多数局面で使う)。
//!
//! 各局面: 同じチーム・seed で `start` → k ターン (自分 = 合法手の先頭、相手 = 記録した手を Scripted で再生)
//! → `fj_search::probe` (締切なし、depth=1..D)。逐次と並列 (Rayon) の両方で比較する。

use std::path::PathBuf;
use std::time::Instant;

use fj_core::fj_data::{Ability, Item, Move, Nature, Species, Type};
use fj_core::log::json::J;
use fj_core::{Battle, BattleOption, Command, HpPolicy, Pokemon, PokemonBuild, SwitchPolicy};
use fj_search::{probe, Aggregate, InterruptMode, SearchConfig, SearchError, Threads};

fn name<T>(j: Option<&J>, f: impl Fn(&str) -> Option<T>, default: T) -> T {
    match j.and_then(J::as_str) {
        None | Some("") => default,
        Some(s) => f(s).unwrap_or_else(|| panic!("不明な名前 {s:?}")),
    }
}

fn six(j: &J) -> [u8; 6] {
    let a = j.as_arr().unwrap();
    std::array::from_fn(|i| a[i].as_i64().unwrap() as u8)
}

/// MonSpec → Pokemon (`tests/diff/jpoke_runner.build_pokemon` と同じ手順)。
fn build_pokemon(spec: &J) -> Pokemon {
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

fn build_position(case: &J) -> (Battle, u8) {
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

fn config(case: &J, threads: Threads) -> SearchConfig {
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

#[derive(Debug, PartialEq)]
enum Outcome {
    Scores(Vec<(String, u64)>),
    Invalid,
}

fn expected(case: &J) -> Outcome {
    if case.get("error").is_some() {
        return Outcome::Invalid;
    }
    Outcome::Scores(
        case.get("scores")
            .and_then(J::as_arr)
            .unwrap()
            .iter()
            .map(|kv| {
                let kv = kv.as_arr().unwrap();
                let v: f64 = kv[1].as_str().unwrap().parse().unwrap();
                (kv[0].as_str().unwrap().to_string(), v.to_bits())
            })
            .collect(),
    )
}

/// None = 未移植ハンドラ到達 (比較対象外)。
fn actual(case: &J, threads: Threads) -> Option<(Outcome, f64)> {
    let (mut b, me) = build_position(case);
    if b.unsupported {
        return None;
    }
    let cfg = config(case, threads);
    let t = Instant::now();
    let r = probe(&mut b, me, &cfg);
    let secs = t.elapsed().as_secs_f64();
    let out = match r {
        Ok(p) => Outcome::Scores(
            p.scores
                .0
                .iter()
                .map(|(c, v)| (c.name(), v.to_bits()))
                .collect(),
        ),
        Err(SearchError::InvalidCommand { .. }) => Outcome::Invalid,
        Err(e) => panic!("{}: {e:?}", case.get("id").and_then(J::as_str).unwrap()),
    };
    Some((out, secs))
}

fn show(o: &Outcome) -> String {
    match o {
        Outcome::Invalid => "Invalid".into(),
        Outcome::Scores(v) => v
            .iter()
            .map(|(c, b)| format!("{c}={:?}", f64::from_bits(*b)))
            .collect::<Vec<_>>()
            .join(", "),
    }
}

#[test]
fn core_parity() {
    let path = std::env::var("FJ_CORE_PARITY")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/search/data/core_parity.json")
        });
    let Ok(text) = std::fs::read_to_string(&path) else {
        eprintln!("core_parity: {} が無いのでスキップ", path.display());
        return;
    };
    let cases = J::parse(&text).unwrap();
    let cases = cases.as_arr().unwrap();
    let threads: Vec<Threads> = match std::env::var("FJ_CORE_PARITY_THREADS").as_deref() {
        Ok("seq") => vec![Threads::Sequential],
        _ => vec![Threads::Sequential, Threads::Rayon(4)],
    };
    let (mut ok, mut unsupported, mut bad) = (0, 0, Vec::new());
    let mut secs: Vec<(u8, f64)> = Vec::new();
    for case in cases {
        let id = case.get("id").and_then(J::as_str).unwrap();
        let exp = expected(case);
        let mut skip = false;
        for &th in &threads {
            match actual(case, th) {
                None => {
                    skip = true;
                    break;
                }
                Some((got, s)) => {
                    if th == Threads::Sequential {
                        secs.push((config(case, th).max_depth, s));
                    }
                    if got != exp {
                        bad.push(format!(
                            "{id} ({th:?}):\n  jpoke: {}\n  fj:    {}",
                            show(&exp),
                            show(&got)
                        ));
                    }
                }
            }
        }
        if skip {
            unsupported += 1;
        } else {
            ok += 1;
        }
    }
    for d in 1..=3u8 {
        let mut v: Vec<f64> = secs.iter().filter(|x| x.0 == d).map(|x| x.1).collect();
        if v.is_empty() {
            continue;
        }
        v.sort_by(f64::total_cmp);
        eprintln!(
            "core_parity depth {d}: n={} median={:.1}µs p95={:.1}µs (逐次, probe 全体)",
            v.len(),
            v[v.len() / 2] * 1e6,
            v[(v.len() * 95 / 100).min(v.len() - 1)] * 1e6
        );
    }
    eprintln!(
        "core_parity: {} 局面 (比較 {ok}, 未移植で除外 {unsupported}), 不一致 {}",
        cases.len(),
        bad.len()
    );
    for b in bad.iter().take(10) {
        eprintln!("{b}");
    }
    assert!(bad.is_empty(), "{} 件不一致", bad.len());
}
