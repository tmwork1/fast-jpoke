//! S5-BENCH (PHASE4_5 §5.3): `cargo run --release -p fj-search --example bench_search -- <cmd> [path]`。
//!
//! - `sim [bench/data/sim_jobs.json]`: sim_eval 1 戦 (policy=bot, depth 1, 3 体選出) の 1 スレッド中央値 / p90、
//!   8 スレッドのスループット、18,200 戦 (ジョブを seed 違いで複製) の 8 スレッド wall time、
//!   判断ごとの内訳 (観測・探索 (分岐+step+評価)・switch_risks、分岐数)。ジョブは `python -m bench.common` で生成。
//! - `probe [bench/data/positions.json]`: decision probe (`fj_search::probe`, Nested・minimax) の depth 1 中央値と
//!   jpoke の scores 一致、depth 2 完走時間 (≤1.5 s の率)、time_limit 1.5 s での depth 3 到達率 (逐次 / 8 並列)。
//!   局面は `python -m bench.make_positions` (jpoke の所要時間も記録)。
//! - `clone`: 局面の Battle clone / branch (ns)。

#[path = "../tests/position/mod.rs"]
mod position;
#[cfg(windows)]
#[path = "support/sampler.rs"]
mod sampler;

use std::hint::black_box;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use arrayvec::ArrayVec;
use fj_core::fj_data::{Ability, Item, Move, Nature, Species};
use fj_core::log::json::J;
use fj_core::{Battle, PokemonBuild, Stat, SwitchPolicy};
use fj_search::policy::{
    switch_risks, Belief, BeliefBuild, BotParams, BotPolicy, PolicyKind, PolicyStats,
};
use fj_search::{
    evaluate_commands, play, play_many, probe, PreparedTeam, SearchConfig, SearchCtl, SimJob,
    SimSide, Threads,
};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../");

fn s<'a>(j: &'a J, k: &str) -> &'a str {
    j.get(k).and_then(J::as_str).unwrap_or("")
}

fn evs_of(j: &J) -> ArrayVec<(Stat, u8), 6> {
    match j.get("evs") {
        Some(J::Obj(kv)) => kv
            .iter()
            .map(|(k, v)| (Stat::from_name(k).unwrap(), v.as_i64().unwrap() as u8))
            .collect(),
        _ => ArrayVec::new(),
    }
}

fn moves_of(j: &J) -> ArrayVec<Move, 4> {
    j.get("moves")
        .and_then(J::as_arr)
        .map(|a| {
            a.iter()
                .map(|m| Move::from_name(m.as_str().unwrap()).unwrap())
                .collect()
        })
        .unwrap_or_default()
}

fn nature_of(j: &J) -> Nature {
    match s(j, "nature") {
        "" => Nature::Serious,
        n => Nature::from_name(n).unwrap(),
    }
}

/// bot `to_kwargs` 形 → PokemonBuild (fj-py `convert` と同じ: evs は既定 0 に部分上書き)。
fn build_of(j: &J) -> PokemonBuild {
    let mut b = PokemonBuild::new(Species::from_name(s(j, "name")).unwrap());
    b.nature = nature_of(j);
    b.ability = Ability::from_name(s(j, "ability")).unwrap_or(Ability::None);
    b.item = Item::from_name(s(j, "item")).unwrap_or(Item::None);
    let mv = moves_of(j);
    if !mv.is_empty() {
        b.moves = mv;
    }
    for (st, v) in evs_of(j) {
        b.evs[st.idx()] = v;
    }
    b
}

fn belief_of(j: &J) -> Belief {
    Belief {
        by_name: j
            .as_arr()
            .unwrap()
            .iter()
            .map(|kv| {
                let kv = kv.as_arr().unwrap();
                let v = &kv[1];
                (
                    Species::from_name(kv[0].as_str().unwrap()).unwrap(),
                    BeliefBuild {
                        moves: moves_of(v),
                        item: Item::from_name(s(v, "item")).unwrap_or(Item::None),
                        ability: Ability::from_name(s(v, "ability")).unwrap_or(Ability::None),
                        nature: nature_of(v),
                        evs: evs_of(v),
                    },
                )
            })
            .collect(),
    }
}

fn load_jobs(path: &str) -> Vec<SimJob> {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{path}: {e} (python -m bench.common で生成)"));
    let jobs = J::parse(&text).unwrap();
    jobs.as_arr()
        .unwrap()
        .iter()
        .map(|j| {
            let teams = j.get("team").and_then(J::as_arr).unwrap();
            let sels = j.get("sel").and_then(J::as_arr).unwrap();
            let bys = j.get("by").and_then(J::as_arr).unwrap();
            let sides = std::array::from_fn(|i| {
                let builds: Vec<PokemonBuild> =
                    teams[i].as_arr().unwrap().iter().map(build_of).collect();
                SimSide {
                    team: Arc::new(PreparedTeam::new(&builds)),
                    selection: sels[i]
                        .as_arr()
                        .unwrap()
                        .iter()
                        .map(|x| x.as_i64().unwrap() as u8)
                        .collect(),
                    policy: Arc::new(BotPolicy {
                        own_builds: builds.into(),
                        belief: Some(Arc::new(belief_of(&bys[i]))),
                        params: BotParams::default(),
                        search: SearchConfig::bot_policy(),
                        kind: PolicyKind::Bot,
                    }),
                }
            });
            SimJob {
                sides,
                seed: j.get("seed").and_then(J::as_i64).unwrap() as u32,
                max_turns: j.get("max_turns").and_then(J::as_i64).unwrap() as i32,
                trace: false,
            }
        })
        .collect()
}

fn pct(v: &mut [f64], q: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    v[((v.len() as f64 * q) as usize).min(v.len() - 1)]
}

/// 判断直前の本物の盤面 (盤面, 席, 方策)。
type Decision = (Battle, u8, Arc<BotPolicy>);

/// 判断直前の本物の盤面を集める (External 方策で clone してから本来の BotPolicy::choose)。
fn capture_decisions(job: &SimJob) -> Vec<Decision> {
    let cap: Arc<Mutex<Vec<Decision>>> = Arc::default();
    let mut b = Battle::new(
        [
            job.sides[0].team.mons.clone(),
            job.sides[1].team.mons.clone(),
        ],
        job.seed,
        3,
        fj_core::BattleOption {
            terastal: false,
            mega_evolution: true,
            ..Default::default()
        },
    );
    for (seat, side) in job.sides.iter().enumerate() {
        let pol = side.policy.clone();
        let cap = cap.clone();
        b.policies[seat] = SwitchPolicy::External(Arc::new(move |b: &mut Battle, seat: u8| {
            cap.lock().unwrap().push((b.clone(), seat, pol.clone()));
            pol.choose(b, seat, &mut PolicyStats::default(), None)
                .unwrap()
        }));
    }
    b.start([&job.sides[0].selection, &job.sides[1].selection]);
    b.play_out(job.max_turns);
    let v = std::mem::take(&mut *cap.lock().unwrap());
    v
}

fn cmd_sim(path: &str) {
    let jobs = load_jobs(path);
    // 1. 1 戦 (1 スレッド)
    let _ = play(&jobs[0]);
    let mut ms: Vec<f64> = Vec::new();
    let mut turns: Vec<f64> = Vec::new();
    let mut calls: Vec<f64> = Vec::new();
    for j in &jobs {
        let o = play(j);
        assert_eq!(o.status, fj_search::SimStatus::Ok, "{:?}", o.status);
        ms.push(o.nanos as f64 / 1e6);
        turns.push(o.turns as f64);
        calls.push((o.top_calls[0] + o.top_calls[1]) as f64);
    }
    let mean = ms.iter().sum::<f64>() / ms.len() as f64;
    println!(
        "[sim] 1 戦 1 スレッド (n={}): 中央値 {:.2} ms, p90 {:.2} ms, 平均 {:.2} ms (中央 {} ターン, {} 判断/戦)",
        jobs.len(),
        pct(&mut ms.clone(), 0.5),
        pct(&mut ms, 0.9),
        mean,
        pct(&mut turns, 0.5),
        pct(&mut calls, 0.5)
    );
    // 2. スループット
    for th in [1usize, 8] {
        let t = Instant::now();
        let r = play_many(&jobs, Some(th), None);
        let w = t.elapsed().as_secs_f64();
        println!(
            "[sim] {th} スレッド: {:.0} 戦/s ({} 戦 {:.2} s)",
            r.len() as f64 / w,
            r.len(),
            w
        );
    }
    // 3. 18,200 戦 (seed 違いで複製)
    let big: Vec<SimJob> = (0..18_200)
        .map(|k| {
            let mut j = jobs[k % jobs.len()].clone();
            j.seed = j.seed.wrapping_add((k / jobs.len()) as u32 * 7919);
            j
        })
        .collect();
    let t = Instant::now();
    let r = play_many(&big, Some(8), None);
    let bad = r
        .iter()
        .filter(|o| {
            o.as_ref()
                .map(|o| o.status != fj_search::SimStatus::Ok)
                .unwrap_or(true)
        })
        .count();
    println!(
        "[sim] 18,200 戦 8 スレッド: {:.1} s (status≠ok {bad})",
        t.elapsed().as_secs_f64()
    );

    // 4. 判断ごとの内訳 (先頭 100 戦の全判断を再実行して計時)
    let n = jobs.len().min(100);
    let mut dec = Vec::new();
    for j in &jobs[..n] {
        dec.extend(capture_decisions(j));
    }
    let (mut t_obs, mut t_eval, mut t_risk, mut t_choose) = (0.0, 0.0, 0.0, 0.0);
    let (mut branches, mut nodes) = (0u64, 0u64);
    let reps = 3;
    for _ in 0..reps {
        for (b, seat, pol) in &dec {
            let seat = *seat;
            let mut x = b.clone();
            let t = Instant::now();
            x.with_observation(seat, |o| {
                black_box(o.turn);
            });
            t_obs += t.elapsed().as_secs_f64();
            let mut x = b.clone();
            x.with_observation(seat, |o| {
                o.policies[seat as usize] = SwitchPolicy::FallbackCopy;
                let ctl = SearchCtl::new(None);
                let rc = o.reseed_count;
                let t = Instant::now();
                let _ = black_box(evaluate_commands(
                    o,
                    seat,
                    1,
                    &pol.search,
                    pol.belief.as_deref(),
                    &ctl,
                ));
                t_eval += t.elapsed().as_secs_f64();
                branches += (o.reseed_count - rc) as u64;
                nodes += ctl.nodes.load(std::sync::atomic::Ordering::Relaxed);
                let sel = o.state(seat).selected.clone();
                let t = Instant::now();
                black_box(switch_risks(o, seat, &sel));
                t_risk += t.elapsed().as_secs_f64();
            });
            let mut x = b.clone();
            let t = Instant::now();
            let _ = black_box(pol.choose(&mut x, seat, &mut PolicyStats::default(), None));
            t_choose += t.elapsed().as_secs_f64();
        }
    }
    let nd = (dec.len() * reps) as f64;
    let per_game = dec.len() as f64 / n as f64;
    println!(
        "[sim] 内訳 ({} 判断 / {n} 戦 = {:.1} 判断/戦): 1 判断 {:.1} µs = 観測 {:.1} + 探索 {:.1} + switch_risks {:.1} (+ tiebreak 等)。\
         分岐 {:.1}/判断 ({:.0}/戦)、探索 1 分岐 {:.2} µs (branch+configure+step+評価)",
        dec.len(),
        per_game,
        t_choose / nd * 1e6,
        t_obs / nd * 1e6,
        t_eval / nd * 1e6,
        t_risk / nd * 1e6,
        branches as f64 / nd,
        branches as f64 / nd * per_game,
        t_eval / branches as f64 * 1e6,
    );
    let _ = nodes;

    // 5. 1 分岐の内訳 (探索 sim と同じ: branch → configure_sim → try_step → evaluate)
    let (mut tb, mut ts, mut te, mut nb) = (0.0, 0.0, 0.0, 0u64);
    for (b, seat, pol) in &dec {
        let seat = *seat;
        let mut x = b.clone();
        x.with_observation(seat, |o| {
            o.policies[seat as usize] = SwitchPolicy::FallbackCopy;
            if let Some(by) = pol.belief.as_deref() {
                fj_search::policy::fill_from_belief(o, 1 - seat, by);
            }
            let my = o.available_commands(seat);
            let opp = o.available_commands(1 - seat);
            for &m in &my {
                for &op in &opp {
                    let t = Instant::now();
                    let mut sim = o.branch();
                    let t1 = Instant::now();
                    pol.search.configure_sim(&mut sim);
                    let cmds = if seat == 0 { [m, op] } else { [op, m] };
                    let _ = sim.try_step(cmds);
                    let t2 = Instant::now();
                    black_box(fj_search::eval::evaluate(&mut sim, seat, 0.0, 0.0));
                    let t3 = Instant::now();
                    tb += (t1 - t).as_secs_f64();
                    ts += (t2 - t1).as_secs_f64();
                    te += (t3 - t2).as_secs_f64();
                    nb += 1;
                    drop(black_box(sim));
                }
            }
        });
    }
    let nb = nb as f64;
    println!(
        "[sim] 1 分岐 ({nb} 件): branch {:.2} µs + step {:.2} µs + evaluate {:.2} µs",
        tb / nb * 1e6,
        ts / nb * 1e6,
        te / nb * 1e6
    );
}

fn cmd_probe(path: &str) {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{path}: {e} (python -m bench.make_positions)"));
    let cases = J::parse(&text).unwrap();
    let cases = cases.as_arr().unwrap();
    let mut d1 = Vec::new();
    let mut parity = (0, 0);
    let mut d2: Vec<f64> = Vec::new();
    let mut d2_par: Vec<f64> = Vec::new();
    let mut jp1 = Vec::new();
    let mut jp2: Vec<(f64, f64)> = Vec::new();
    let mut reach3 = [[0usize; 2]; 2]; // [growth 100 / growth 0][逐次 / 8 並列]
    for case in cases {
        let (b0, me) = position::build_position(case);
        let base = position::config(case, Threads::Sequential);
        // depth 1 (5 回の最小)
        let mut best = f64::INFINITY;
        let mut scores = None;
        for _ in 0..5 {
            let mut b = b0.clone();
            let c = SearchConfig {
                max_depth: 1,
                time_limit: None,
                ..base.clone()
            };
            let t = Instant::now();
            let r = probe(&mut b, me, &c);
            best = best.min(t.elapsed().as_secs_f64());
            scores = Some(r);
        }
        d1.push(best);
        if let Some(jt) = case.get("jpoke_secs").and_then(J::as_f64) {
            jp1.push(jt);
        }
        let exp: Vec<(String, u64)> = case
            .get("scores")
            .and_then(J::as_arr)
            .unwrap()
            .iter()
            .map(|kv| {
                let kv = kv.as_arr().unwrap();
                (
                    kv[0].as_str().unwrap().to_string(),
                    kv[1].as_str().unwrap().parse::<f64>().unwrap().to_bits(),
                )
            })
            .collect();
        let got: Option<Vec<(String, u64)>> = scores.unwrap().ok().map(|p| {
            p.scores
                .0
                .iter()
                .map(|(c, v)| (c.name(), v.to_bits()))
                .collect()
        });
        parity.1 += 1;
        if got.as_ref() == Some(&exp) {
            parity.0 += 1;
        }
        // depth 2 完走 (締切なし)
        for (th, out) in [
            (Threads::Sequential, &mut d2),
            (Threads::Rayon(8), &mut d2_par),
        ] {
            let mut b = b0.clone();
            let c = SearchConfig {
                max_depth: 2,
                time_limit: None,
                threads: th,
                ..base.clone()
            };
            let t = Instant::now();
            let _ = probe(&mut b, me, &c);
            let secs = t.elapsed().as_secs_f64();
            if th == Threads::Sequential {
                if let Some(j2) = case.get("jpoke_d2_secs").and_then(J::as_f64) {
                    jp2.push((j2, secs));
                }
            }
            out.push(secs);
        }
        // depth 3 到達 (time_limit 1.5 s)
        for (gi, growth) in [100.0, 0.0].into_iter().enumerate() {
            for (ti, th) in [Threads::Sequential, Threads::Rayon(8)]
                .into_iter()
                .enumerate()
            {
                let mut b = b0.clone();
                let c = SearchConfig {
                    max_depth: 3,
                    time_limit: Some(Duration::from_secs_f64(1.5)),
                    growth,
                    threads: th,
                    ..base.clone()
                };
                if let Ok(p) = probe(&mut b, me, &c) {
                    if p.depth_done >= 3 {
                        reach3[gi][ti] += 1;
                    }
                }
            }
        }
    }
    let n = cases.len();
    let le = |v: &[f64]| v.iter().filter(|&&x| x <= 1.5).count() as f64 / v.len() as f64 * 100.0;
    println!(
        "[probe] depth 1 (n={n}): 中央値 {:.0} µs, p95 {:.0} µs; jpoke 中央値 {:.1} ms; scores 一致 {}/{}",
        pct(&mut d1.clone(), 0.5) * 1e6,
        pct(&mut d1, 0.95) * 1e6,
        pct(&mut jp1, 0.5) * 1e3,
        parity.0,
        parity.1
    );
    println!(
        "[probe] depth 2 完走: 逐次 中央値 {:.1} ms / p95 {:.0} ms / max {:.0} ms / ≤1.5s {:.1}%; 8 並列 中央値 {:.1} ms / p95 {:.0} ms / ≤1.5s {:.1}%",
        pct(&mut d2.clone(), 0.5) * 1e3,
        pct(&mut d2.clone(), 0.95) * 1e3,
        pct(&mut d2.clone(), 1.0) * 1e3,
        le(&d2),
        pct(&mut d2_par.clone(), 0.5) * 1e3,
        pct(&mut d2_par.clone(), 0.95) * 1e3,
        le(&d2_par),
    );
    if !jp2.is_empty() {
        let mut j: Vec<f64> = jp2.iter().map(|x| x.0).collect();
        let mut f: Vec<f64> = jp2.iter().map(|x| x.1).collect();
        println!(
            "[probe] depth 2 jpoke (n={}): 中央値 {:.2} s / max {:.1} s (fj 同局面 中央値 {:.1} ms)",
            jp2.len(),
            pct(&mut j.clone(), 0.5),
            pct(&mut j, 1.0),
            pct(&mut f, 0.5) * 1e3
        );
    }
    println!(
        "[probe] depth 3 到達率 (time_limit 1.5 s): growth=100 逐次 {:.0}% / 8 並列 {:.0}%; growth=0 (締切のみ) 逐次 {:.0}% / 8 並列 {:.0}%",
        reach3[0][0] as f64 / n as f64 * 100.0,
        reach3[0][1] as f64 / n as f64 * 100.0,
        reach3[1][0] as f64 / n as f64 * 100.0,
        reach3[1][1] as f64 / n as f64 * 100.0,
    );
}

fn cmd_clone(path: &str) {
    let text = std::fs::read_to_string(path).unwrap();
    let cases = J::parse(&text).unwrap();
    let (mut b, _) = position::build_position(&cases.as_arr().unwrap()[0]);
    let n = 200_000;
    let t = Instant::now();
    for _ in 0..n {
        black_box(b.clone());
    }
    let c = t.elapsed().as_nanos() as f64 / n as f64;
    let t = Instant::now();
    for _ in 0..n {
        black_box(b.branch());
    }
    let br = t.elapsed().as_nanos() as f64 / n as f64;
    let t = Instant::now();
    for i in 0..n {
        let mut r = fj_core::rng::Random::new(i as u64 * 2_654_435_761);
        black_box(r.random());
    }
    let rs = t.elapsed().as_nanos() as f64 / n as f64;
    let t = Instant::now();
    for i in 0..n / 4 {
        let x = i as u32 * 4;
        black_box(fj_core::rng::Random::new_many([x, x + 1, x + 2, x + 3]));
    }
    let r4 = t.elapsed().as_nanos() as f64 / (n / 4 * 4) as f64;
    let t = Instant::now();
    for i in 0..n / 8 {
        let x = i as u32 * 8;
        black_box(fj_core::rng::Random::new_many([
            x,
            x + 1,
            x + 2,
            x + 3,
            x + 4,
            x + 5,
            x + 6,
            x + 7,
        ]));
    }
    let r8 = t.elapsed().as_nanos() as f64 / (n / 8 * 8) as f64;
    println!("[clone] MT 初期化 1 本あたり: new_many::<4> {r4:.0} ns / <8> {r8:.0} ns");
    {
        use std::mem::size_of;
        let st = &b.states[0];
        println!(
            "[clone] size: Pokemon {} / PlayerState {} / Registry {} / log {} / policies {} / MoveSlot {} / mem_switch {}",
            size_of::<fj_core::Pokemon>(),
            size_of_val(st),
            size_of_val(&b.reg),
            size_of_val(&b.log),
            size_of_val(&b.policies),
            size_of::<fj_core::MoveSlot>(),
            size_of_val(&st.team[0].mem_switch),
        );
    }
    println!(
        "[clone] clone {c:.0} ns / branch {br:.0} ns (size_of::<Battle>() = {} B); MT seed+1 draw {rs:.0} ns",
        std::mem::size_of::<Battle>()
    );
}

/// 探索 1 分岐 (branch → configure → try_step → evaluate) の区間内訳 (`--features prof`)。
#[cfg(feature = "prof")]
fn cmd_prof(path: &str) {
    let jobs = load_jobs(path);
    let mut dec = Vec::new();
    for j in &jobs[..jobs.len().min(60)] {
        dec.extend(capture_decisions(j));
    }
    let _ = fj_core::prof::take();
    let mut nb = 0u64;
    let t0 = Instant::now();
    for (b, seat, pol) in &dec {
        let seat = *seat;
        let mut x = b.clone();
        x.with_observation(seat, |o| {
            o.policies[seat as usize] = SwitchPolicy::FallbackCopy;
            if let Some(by) = pol.belief.as_deref() {
                fj_search::policy::fill_from_belief(o, 1 - seat, by);
            }
            let my = o.available_commands(seat);
            let opp = o.available_commands(1 - seat);
            for &m in &my {
                for &op in &opp {
                    let mut sim = fj_core::prof!("branch", o.branch());
                    pol.search.configure_sim(&mut sim);
                    let cmds = if seat == 0 { [m, op] } else { [op, m] };
                    let _ = fj_core::prof!("try_step", sim.try_step(cmds));
                    black_box(fj_search::eval::evaluate(&mut sim, seat, 0.0, 0.0));
                    nb += 1;
                }
            }
        });
    }
    let wall = t0.elapsed().as_nanos() as f64;
    let mut v = fj_core::prof::take();
    v.sort_by_key(|x| std::cmp::Reverse(x.2));
    println!(
        "[prof] {nb} 分岐, wall {:.2} µs/分岐 (計測込み)。区間 (包含時間, 1 分岐あたり):",
        wall / nb as f64 / 1e3
    );
    for (name, n, ns) in v.iter().take(40) {
        println!(
            "  {name:<40} {:>8.2} 回 {:>8.3} µs  ({:.0} ns/回)",
            *n as f64 / nb as f64,
            *ns as f64 / nb as f64 / 1e3,
            *ns as f64 / *n as f64
        );
    }
}

/// 探索 1 分岐ループのサンプリングプロファイル (Windows)。
#[cfg(windows)]
fn cmd_sample(path: &str) {
    let jobs = load_jobs(path);
    let mut dec = Vec::new();
    for j in &jobs[..jobs.len().min(60)] {
        dec.extend(capture_decisions(j));
    }
    sampler::profile(|| {
        let t = Instant::now();
        while t.elapsed() < Duration::from_secs(6) {
            for (b, seat, pol) in &dec {
                let mut x = b.clone();
                let _ = black_box(pol.choose(&mut x, *seat, &mut PolicyStats::default(), None));
            }
        }
    });
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("sim");
    let def = |f: &str| format!("{ROOT}bench/data/{f}");
    match cmd {
        "sim" => cmd_sim(&args.get(2).cloned().unwrap_or_else(|| def("sim_jobs.json"))),
        "probe" => cmd_probe(
            &args
                .get(2)
                .cloned()
                .unwrap_or_else(|| def("positions.json")),
        ),
        "clone" => cmd_clone(
            &args
                .get(2)
                .cloned()
                .unwrap_or_else(|| def("positions.json")),
        ),
        #[cfg(windows)]
        "sample" => cmd_sample(&args.get(2).cloned().unwrap_or_else(|| def("sim_jobs.json"))),
        #[cfg(feature = "prof")]
        "prof" => cmd_prof(&args.get(2).cloned().unwrap_or_else(|| def("sim_jobs.json"))),
        c => panic!("不明なコマンド {c} (sim|probe|clone|prof)"),
    }
}
