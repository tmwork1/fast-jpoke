//! 並列 sim_eval (PHASE4_5 §1.3, §2.6)。所有: S4-POL。
//!
//! bot `JpokeSimulator.play` (`party/sim_eval.py:553-586`) を 1 ジョブ = 1 戦で再現し、rayon でジョブ並列。
//! 1 戦は単一スレッドで逐次 (探索も逐次)。結果はジョブ順で、スレッド数・実行順に依存しない。

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use arrayvec::ArrayVec;
use fj_core::{Battle, BattleOption, Pokemon, PokemonBuild};
use rayon::prelude::*;

use crate::policy::{BotPolicy, DecisionTrace, PolicySink};
use crate::search::SearchError;

/// 構築済みチーム (jpoke `add_pokemon` と同手順: 構築 → evs 部分上書き → ivs)。1 回作って使い回す。
///
/// `PokemonBuild` の evs/ivs は部分上書き適用済みの 6 要素 (Python 側で既定 0/31 に重ねる)。
/// jpoke は既定値で構築 → `set_evs`/`set_ivs` (keep_absolute, 満タンのまま) なので `Pokemon::new` と同値。
#[derive(Clone, Debug)]
pub struct PreparedTeam {
    pub builds: ArrayVec<PokemonBuild, 6>,
    pub mons: ArrayVec<Pokemon, 6>,
}

impl PreparedTeam {
    pub fn new(builds: &[PokemonBuild]) -> PreparedTeam {
        PreparedTeam {
            builds: builds.iter().cloned().collect(),
            mons: builds.iter().map(Pokemon::new).collect(),
        }
    }
}

/// 1 席ぶん (席順で SimJob に並べる)。
#[derive(Clone, Debug)]
pub struct SimSide {
    pub team: Arc<PreparedTeam>,
    /// 選出 (team 添字。Python `choose_selection` の結果)。
    pub selection: ArrayVec<u8, 6>,
    pub policy: Arc<BotPolicy>,
}

/// `play(team, opp, seat, seed)` の 1 戦 (`Battle(..., n_selected=3, terastal=False, mega_evolution=True)`)。
#[derive(Clone, Debug)]
pub struct SimJob {
    pub sides: [SimSide; 2],
    pub seed: u32,
    pub max_turns: i32,
    /// 毎判断のトレースを返す (A/B 用)。
    pub trace: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SimStatus {
    Ok,
    /// 本物・探索 sim のどちらかで未移植ハンドラ到達 (推測で勝率を埋めない)。
    Unsupported,
    InvalidCommand,
    Panic(String),
}

#[derive(Clone, Debug)]
pub struct SimOutcome {
    pub status: SimStatus,
    pub winner: Option<u8>,
    pub turns: i32,
    pub top_calls: [u32; 2],
    pub blind_calls: [u32; 2],
    pub nanos: u64,
    pub trace: Option<Vec<DecisionTrace>>,
}

/// bot の sim_eval 対戦設定 (`sim_eval.py:579`)。
fn sim_option() -> BattleOption {
    BattleOption {
        terastal: false,
        mega_evolution: true,
        ..BattleOption::default()
    }
}

fn panic_message(p: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = p.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = p.downcast_ref::<String>() {
        s.clone()
    } else {
        "panic".to_string()
    }
}

/// 1 戦 (`start(sel)` → `play_out(max_turns)`)。panic は catch_unwind で `SimStatus::Panic`。
///
/// status の優先順: Panic > InvalidCommand (方策の探索で不正コマンド) > Unsupported > Ok。
pub fn play(job: &SimJob) -> SimOutcome {
    let t0 = Instant::now();
    let trace = job.trace.then(|| Arc::new(Mutex::new(Vec::new())));
    let sinks: [Arc<PolicySink>; 2] = std::array::from_fn(|_| {
        Arc::new(PolicySink {
            trace: trace.clone(),
            ..PolicySink::default()
        })
    });
    let r = catch_unwind(AssertUnwindSafe(|| {
        let teams = [
            job.sides[0].team.mons.clone(),
            job.sides[1].team.mons.clone(),
        ];
        let mut b = Battle::new(teams, job.seed, 3, sim_option());
        for (s, side) in job.sides.iter().enumerate() {
            b.policies[s] = side.policy.clone().into_switch_policy(sinks[s].clone());
        }
        b.start([&job.sides[0].selection, &job.sides[1].selection]);
        b.play_out(job.max_turns);
        (b.winner, b.turn, b.unsupported)
    }));
    let stats = sinks.each_ref().map(|s| *s.stats.lock().unwrap());
    let error = sinks.iter().find_map(|s| s.error.lock().unwrap().clone());
    let (status, winner, turns) = match r {
        Err(p) => (SimStatus::Panic(panic_message(&*p)), None, 0),
        Ok((w, t, unsupported)) => {
            let st = match error {
                Some(SearchError::InvalidCommand { .. }) => SimStatus::InvalidCommand,
                Some(e) => SimStatus::Panic(format!("{e:?}")),
                None if unsupported => SimStatus::Unsupported,
                None => SimStatus::Ok,
            };
            (st, w, t)
        }
    };
    SimOutcome {
        status,
        winner,
        turns,
        top_calls: stats.map(|s| s.top_calls),
        blind_calls: stats.map(|s| s.blind_calls),
        nanos: t0.elapsed().as_nanos() as u64,
        trace: trace.map(|t| std::mem::take(&mut *t.lock().unwrap())),
    }
}

/// ジョブ並列 (`threads` = None なら rayon 既定プール)。`deadline` 超過後に始まるジョブは None。
pub fn play_many(
    jobs: &[SimJob],
    threads: Option<usize>,
    deadline: Option<Instant>,
) -> Vec<Option<SimOutcome>> {
    let run = || -> Vec<Option<SimOutcome>> {
        jobs.par_iter()
            .map(|j| match deadline {
                Some(d) if Instant::now() >= d => None,
                _ => Some(play(j)),
            })
            .collect()
    };
    match threads {
        None => run(),
        Some(n) => rayon::ThreadPoolBuilder::new()
            .num_threads(n.max(1))
            .build()
            .expect("rayon ThreadPool の構築に失敗")
            .install(run),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::SearchConfig;
    use crate::policy::{Belief, BeliefBuild, BotParams, PolicyKind, PolicyStats};
    use fj_core::fj_data::{Ability, Item, Move as M, Nature, Species as S};
    use fj_core::Command;

    fn b(sp: S, moves: &[M], item: Item, ab: Ability) -> PokemonBuild {
        let mut x = PokemonBuild::new(sp);
        x.moves = moves.iter().copied().collect();
        x.item = item;
        x.ability = ab;
        x
    }

    fn teams() -> [Vec<PokemonBuild>; 2] {
        [
            vec![
                b(
                    S::Pikachu,
                    &[M::Thunderbolt, M::ThunderWave, M::Surf],
                    Item::FocusSash,
                    Ability::Static,
                ),
                b(
                    S::Gyarados,
                    &[M::Earthquake, M::Tackle],
                    Item::Leftovers,
                    Ability::Intimidate,
                ),
                b(
                    S::Dragonite,
                    &[M::DoubleEdge, M::DracoMeteor],
                    Item::None,
                    Ability::None,
                ),
            ],
            vec![
                b(
                    S::Golem,
                    &[M::Earthquake, M::DoubleEdge],
                    Item::None,
                    Ability::Sturdy,
                ),
                b(
                    S::Blissey,
                    &[M::Tackle, M::ThunderWave],
                    Item::Leftovers,
                    Ability::None,
                ),
                b(
                    S::Jolteon,
                    &[M::Thunderbolt, M::Thunder],
                    Item::None,
                    Ability::VoltAbsorb,
                ),
            ],
        ]
    }

    fn belief_of(t: &[PokemonBuild]) -> Belief {
        Belief {
            by_name: t
                .iter()
                .map(|x| {
                    (
                        x.species,
                        BeliefBuild {
                            moves: x.moves.clone(),
                            item: x.item,
                            ability: x.ability,
                            nature: Nature::Serious,
                            evs: ArrayVec::new(),
                        },
                    )
                })
                .collect(),
        }
    }

    fn job(seed: u32, kinds: [PolicyKind; 2], with_belief: bool) -> SimJob {
        let t = teams();
        let sides = std::array::from_fn(|s| SimSide {
            team: Arc::new(PreparedTeam::new(&t[s])),
            selection: [0u8, 1, 2].into_iter().collect(),
            policy: Arc::new(BotPolicy {
                own_builds: t[s].clone().into(),
                belief: with_belief.then(|| Arc::new(belief_of(&t[1 - s]))),
                params: BotParams::default(),
                search: SearchConfig::bot_policy(),
                kind: kinds[s],
            }),
        });
        SimJob {
            sides,
            seed,
            max_turns: 50,
            trace: true,
        }
    }

    fn key(o: &SimOutcome) -> String {
        format!(
            "{:?} {:?} {} {:?} {:?} {:?}",
            o.status, o.winner, o.turns, o.top_calls, o.blind_calls, o.trace
        )
    }

    #[test]
    fn prepared_team_matches_pokemon_new() {
        let t = teams();
        let p = PreparedTeam::new(&t[0]);
        assert_eq!(p.mons.len(), 3);
        for (m, x) in p.mons.iter().zip(&t[0]) {
            let n = Pokemon::new(x);
            assert_eq!(
                (m.species, m.hp, m.stats, m.item.id),
                (n.species, n.hp, n.stats, n.item.id)
            );
        }
    }

    #[test]
    fn play_many_after_deadline_returns_none() {
        let jobs = vec![job(1, [PolicyKind::Bot; 2], true); 3];
        let past = Instant::now();
        assert!(play_many(&jobs, Some(2), Some(past))
            .iter()
            .all(Option::is_none));
    }

    #[test]
    fn play_catches_panic() {
        let mut j = job(1, [PolicyKind::Bot; 2], true);
        j.sides[0].selection = [7u8].into_iter().collect();
        let o = play(&j);
        assert!(matches!(o.status, SimStatus::Panic(_)), "{:?}", o.status);
    }

    #[test]
    #[ignore = "S4-SRCH の evaluate_commands 実装後に外す"]
    fn play_is_deterministic_and_thread_independent() {
        let jobs: Vec<SimJob> = (0..6)
            .map(|k| {
                let kinds = if k % 3 == 2 {
                    [PolicyKind::PlainMinimax, PolicyKind::Bot]
                } else {
                    [PolicyKind::Bot; 2]
                };
                job(100 + k, kinds, k % 2 == 0)
            })
            .collect();
        let seq: Vec<String> = jobs.iter().map(|j| key(&play(j))).collect();
        for th in [None, Some(1), Some(4)] {
            let par: Vec<String> = play_many(&jobs, th, None)
                .iter()
                .map(|o| key(o.as_ref().unwrap()))
                .collect();
            assert_eq!(seq, par, "threads={th:?}");
        }
        let o = play(&jobs[0]);
        assert_eq!(o.status, SimStatus::Ok);
        assert!(o.winner.is_some() || o.turns == 50);
        let tr = o.trace.unwrap();
        assert_eq!(tr.len() as u32, o.top_calls[0] + o.top_calls[1]);
    }

    #[test]
    #[ignore = "S4-SRCH の evaluate_commands 実装後に外す"]
    fn choose_without_belief_is_blind_fallback_on_shared_rng() {
        // 初手: 相手の技・控えが未公開 → 相手候補が空 → fallback (本物の decision_rng を進める)
        let t = teams();
        let mut bt = Battle::new(
            [PreparedTeam::new(&t[0]).mons, PreparedTeam::new(&t[1]).mons],
            3,
            3,
            sim_option(),
        );
        bt.start([&[0, 1, 2], &[0, 1, 2]]);
        bt.phase = fj_core::Phase::Action;
        let pol = job(3, [PolicyKind::Bot; 2], false).sides[0].policy.clone();
        let mut rng = bt.decision_rng().clone();
        let mut obs = bt.build_observation(0);
        let cmds = obs.available_commands(0);
        let want = cmds[rng.choice_index(cmds.len())];
        let mut st = PolicyStats::default();
        let mut tr = Vec::new();
        let c = pol.choose(&mut bt, 0, &mut st, Some(&mut tr)).unwrap();
        assert_eq!(c, want);
        assert_eq!(
            st,
            PolicyStats {
                top_calls: 1,
                blind_calls: 1
            }
        );
        assert!(tr[0].scores.0.is_empty());
        // 本物の decision_rng が 1 回進んでいる
        assert_eq!(bt.decision_rng().clone().random(), rng.random());
        // 信念ありなら探索する
        let pol = job(3, [PolicyKind::Bot; 2], true).sides[0].policy.clone();
        let mut st = PolicyStats::default();
        let c = pol.choose(&mut bt, 0, &mut st, None).unwrap();
        assert_eq!(st.blind_calls, 0);
        assert!(matches!(c, Command::Move(_) | Command::Switch(_)));
    }
}
