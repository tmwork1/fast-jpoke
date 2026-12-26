//! 盤面から最後まで続ける高速な対戦 (価値関数の学習の正解と、根の手の評価に使う)。
//!
//! 両席とも「全部見えている盤面での 1 手読み minimax」で打つ: 葉 = `cfg` の評価 (HP 差 + 将来価値 Φ、または学習した価値関数)、
//! メガシンカの加点・一撃で倒される交代の減点は本番と同じ量、同点は簡易ダメージの大きい技。倒れた後などの交代は
//! 簡易ダメージで対面が最も良い個体。乱数 (命中・急所・ダメージ) は本物。

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

use fj_core::rng::Random;
use fj_core::{Battle, BattleOption, Command, CommandType, Phase, SwitchPolicy};

use crate::config::SearchConfig;
use crate::future_value::{future_value_terms, FvCtx};
use crate::search::{Abort, SearchCtl, SearchError, Searcher};
use crate::value_net::{self, Version};

/// 本番の後処理と同じ量 (`MEGA_BONUS`, `SWITCH_OHKO_PENALTY`)。
const MEGA: f64 = 0.15;
const OHKO: f64 = 3.0;
const MAX_TURNS: i32 = 100;

/// 出せる個体のうち、相手の場の個体 (いなければ相手の生存個体の平均) との簡易対面が最も良いもの。
fn best_switch(b: &Battle, seat: u8, cmds: &[Command]) -> Command {
    let op = b.state(1 - seat);
    let foes: Vec<u8> = match op.active.filter(|&a| op.team[a as usize].hp > 0) {
        Some(a) => vec![a],
        None => (0..op.team.len() as u8)
            .filter(|&i| op.selected.contains(&i) && op.team[i as usize].hp > 0)
            .collect(),
    };
    let key = |c: &Command| -> f64 {
        let Command::Switch(i) = *c else {
            return f64::NEG_INFINITY;
        };
        let hp = |s: u8, k: u8| {
            let m = &b.state(s).team[k as usize];
            m.hp as f64 / m.max_hp() as f64
        };
        let top = |v: [f64; 4]| v.into_iter().fold(0.0, f64::max);
        let v: f64 = foes
            .iter()
            .map(|&j| {
                let out = top(value_net::slot_damage(b, seat, i, j)) / hp(1 - seat, j);
                let taken = top(value_net::slot_damage(b, 1 - seat, j, i)) / hp(seat, i);
                out.min(1.2) - taken.min(1.2)
            })
            .sum();
        v / foes.len().max(1) as f64
    };
    let mut best = (cmds[0], f64::NEG_INFINITY);
    for c in cmds {
        let k = key(c);
        if k > best.1 {
            best = (*c, k);
        }
    }
    best.0
}

fn switch_policy() -> SwitchPolicy {
    SwitchPolicy::External(Arc::new(|b: &mut Battle, seat: u8| {
        let cmds = b.available_commands(seat);
        match cmds.first() {
            Some(_) => best_switch(b, seat, &cmds),
            None => *b
                .state(seat)
                .last_available
                .first()
                .unwrap_or(&Command::Struggle),
        }
    }))
}

/// 行動フェーズの手 (両席の合法手は `last_available` に入っていること)。
fn choose(b: &Battle, seat: u8, cfg: &SearchConfig, sw: &SwitchPolicy) -> Result<Command, Abort> {
    let mut obs = b.branch_nth(0);
    obs.from_observation = true;
    obs.phase = Phase::Action;
    obs.policies = [sw.clone(), sw.clone()];
    let my = obs.available_commands(seat);
    let opp = obs.available_commands(1 - seat);
    if my.len() == 1 {
        return Ok(my[0]);
    }
    let mut ctl = SearchCtl::new(None);
    if cfg.fv_w != 0.0 || cfg.use_vf() {
        ctl.fv = Some(Arc::new(FvCtx::new(&obs, seat, cfg.fv_w, cfg.fv)));
    }
    let mut s = Searcher {
        me: seat,
        max_plies: 1,
        cfg,
        ctl: &ctl,
        belief: None,
        searching: false,
        nodes: 0,
    };
    let scores = s.score_commands(&mut obs, &my, &opp, 1, false)?;
    let foe = b.state(1 - seat).active;
    let dmg = match (b.state(seat).active, foe) {
        (Some(a), Some(f)) => value_net::slot_damage(b, seat, a, f),
        _ => [0.0; 4],
    };
    let mut best = (my[0], (f64::NEG_INFINITY, f64::NEG_INFINITY));
    for &(c, v) in scores.0.iter() {
        let (adj, h) = match c {
            Command::Megaevol(k) => (MEGA, dmg[k as usize & 3]),
            Command::Move(k) => (0.0, dmg[k as usize & 3]),
            Command::Switch(i) => {
                let m = &b.state(seat).team[i as usize];
                let t = foe.map_or([0.0; 4], |f| value_net::slot_damage(b, 1 - seat, f, i));
                let t = t.into_iter().fold(0.0, f64::max) * m.max_hp() as f64;
                (if t >= m.hp as f64 { -OHKO } else { 0.0 }, -1.0)
            }
            _ => (0.0, -1.0),
        };
        let key = (v + adj, h);
        if key.0 > best.1 .0 || (key.0 == best.1 .0 && key.1 > best.1 .1) {
            best = (c, key);
        }
    }
    Ok(best.0)
}

/// 両席の合法手を `last_available` に入れる (行動フェーズの準備)。
fn prepare(b: &mut Battle) {
    b.phase = Phase::Action;
    for i in 0..2u8 {
        let cs = b.available_commands(i);
        let st = b.state_mut(i);
        st.last_available = cs;
        st.required_command_type = Some(CommandType::Any);
    }
}

/// 最後まで続けた結果 (席 `me` の勝ち 1 / 引き分け 0.5 / 負け 0)。`b` は新しいターンの頭。
fn finish(mut b: Battle, me: u8, cfg: &SearchConfig, sw: &SwitchPolicy) -> Result<f64, Abort> {
    b.policies = [sw.clone(), sw.clone()];
    loop {
        if let Some(w) = b.judge_winner() {
            return Ok(if w == me { 1.0 } else { 0.0 });
        }
        if b.turn >= MAX_TURNS {
            return Ok(0.5);
        }
        prepare(&mut b);
        let cmds = [choose(&b, 0, cfg, sw)?, choose(&b, 1, cfg, sw)?];
        b.try_step(cmds).map_err(Abort::Invalid)?;
    }
}

/// 探索 sim の平均ダメージ・必中の上書きを外して、本物の乱数に戻す。
fn real_dice(b: &mut Battle, opt: &BattleOption) {
    b.opt.damage_roll = opt.damage_roll;
    b.opt.accuracy_fix_threshold = opt.accuracy_fix_threshold;
}

fn guard<T>(f: impl FnOnce() -> Result<T, Abort>) -> Result<T, SearchError> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(v)) => Ok(v),
        Ok(Err(Abort::Invalid(e))) => Err(e.into()),
        Ok(Err(Abort::Deadline)) => Err(SearchError::Engine("deadline".into())),
        Err(e) => Err(SearchError::Engine(fj_core::panic_message(&*e))),
    }
}

fn root_obs(b: &Battle, me: u8) -> Battle {
    let mut b = b.clone();
    prepare(&mut b);
    let mut obs = b.build_observation(me);
    prepare(&mut obs);
    obs.from_observation = true;
    obs
}

/// 探索の葉 1 つ: 根から何手目か、特徴量、生の盤面、続けた結果の平均 (席 me)。
#[derive(Clone, Debug)]
pub struct LeafSample {
    pub ply: u8,
    pub x: [Vec<f32>; 2],
    pub raw: (Vec<u16>, Vec<f32>),
    pub win: f32,
}

/// 根 `b` の探索木から葉を `n` 個標本し (両者の手は一様。深さ 1 と 2 が半々)、それぞれ `k` 回最後まで続ける。
/// 特徴量は版 `version` のもの。盤面は探索と同じ作り方 (平均ダメージ・必中扱い) で葉まで進め、続きは本物の乱数で打つ。決着した葉は除く。
pub fn leaf_samples(
    b: &Battle,
    me: u8,
    cfg: &SearchConfig,
    n: usize,
    k: u32,
    seed: u64,
    version: Version,
) -> Result<Vec<LeafSample>, SearchError> {
    guard(|| {
        let obs = root_obs(b, me);
        let fv = FvCtx::new(&obs, me, cfg.fv_w, cfg.fv);
        let sw = switch_policy();
        let mut rng = Random::new(seed);
        let mut out = Vec::new();
        'leaf: for q in 0..n {
            let mut sim = obs.branch_nth(q as u32);
            sim.policies = [sw.clone(), sw.clone()];
            let ply = 1 + (q % 2) as u8;
            for _ in 0..ply {
                cfg.configure_sim(&mut sim);
                prepare(&mut sim);
                let pick = |r: &mut Random, s: u8, b: &mut Battle| {
                    let c = b.available_commands(s);
                    c[r.choice_index(c.len())]
                };
                let cmds = [pick(&mut rng, 0, &mut sim), pick(&mut rng, 1, &mut sim)];
                sim.try_step(cmds).map_err(Abort::Invalid)?;
                if sim.judge_winner().is_some() {
                    continue 'leaf;
                }
            }
            let phi = future_value_terms(&sim, &fv.tables).1;
            let x = value_net::features_of(version, &sim, &fv.tables, &phi);
            let raw = value_net::raw_board(&sim, &fv.tables);
            real_dice(&mut sim, &obs.opt);
            let mut w = 0.0;
            for i in 0..k {
                w += finish(sim.branch_nth(i), me, cfg, &sw)?;
            }
            out.push(LeafSample {
                ply,
                x,
                raw,
                win: (w / k as f64) as f32,
            });
        }
        Ok(out)
    })
}

/// 根の (自分の手 × 相手の手) ごとに、その 1 手を本物の乱数で打ってから最後まで続けた勝率 (`k` 回の平均)。
/// `opp` を渡すと相手の手をそれだけに絞る。
#[allow(clippy::type_complexity)]
pub fn rollout_matrix(
    b: &Battle,
    me: u8,
    cfg: &SearchConfig,
    k: u32,
    opp: Option<&[Command]>,
) -> Result<(Vec<Command>, Vec<Command>, Vec<f64>), SearchError> {
    guard(|| {
        let mut obs = root_obs(b, me);
        let sw = switch_policy();
        obs.policies = [sw.clone(), sw.clone()];
        let my: Vec<Command> = obs.available_commands(me).to_vec();
        let mut op: Vec<Command> = obs.available_commands(1 - me).to_vec();
        if let Some(o) = opp {
            op.retain(|c| o.contains(c));
        }
        let mut vals = Vec::with_capacity(my.len() * op.len());
        for &m in &my {
            for (j, &o) in op.iter().enumerate() {
                let mut w = 0.0;
                for i in 0..k {
                    // 同じ (相手の手, 回) には同じ種を使う (手どうしの比較の分散を減らす)
                    let mut sim = obs.branch_nth(j as u32 * k + i);
                    let cmds = if me == 0 { [m, o] } else { [o, m] };
                    sim.try_step(cmds).map_err(Abort::Invalid)?;
                    w += finish(sim, me, cfg, &sw)?;
                }
                vals.push(w / k as f64);
            }
        }
        Ok((my, op, vals))
    })
}

/// 相手 (席 `1 - me`) が続きの対戦と同じ方策で選ぶ手 (`rollout_matrix` の `opp` 用)。
pub fn playout_move(
    b: &Battle,
    me: u8,
    seat: u8,
    cfg: &SearchConfig,
) -> Result<Command, SearchError> {
    guard(|| choose(&root_obs(b, me), seat, cfg, &switch_policy()))
}

/// `b` から `k` 回続けた勝率 (席 me)。
pub fn playouts(b: &Battle, me: u8, cfg: &SearchConfig, k: u32) -> Result<f64, SearchError> {
    guard(|| {
        let obs = root_obs(b, me);
        let sw = switch_policy();
        let mut w = 0.0;
        for i in 0..k {
            w += finish(obs.branch_nth(i), me, cfg, &sw)?;
        }
        Ok(w / k as f64)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use fj_core::fj_data::{Move, Species};
    use fj_core::{Pokemon, PokemonBuild};

    fn battle() -> Battle {
        let mon = |s: &str, m: &[&str]| {
            let mut b = PokemonBuild::new(Species::from_name(s).unwrap());
            b.moves = m.iter().map(|x| Move::from_name(x).unwrap()).collect();
            Pokemon::new(&b)
        };
        let a = [
            mon("ガブリアス", &["じしん", "つるぎのまい"]),
            mon("カイリュー", &["しんそく"]),
        ];
        let c = [
            mon("ドサイドン", &["ドリルライナー"]),
            mon("ハッサム", &["シザークロス"]),
        ];
        let opt = BattleOption {
            open_sheet: true,
            terastal: false,
            ..BattleOption::default()
        };
        let mut b = Battle::new(
            [a.into_iter().collect(), c.into_iter().collect()],
            7,
            2,
            opt,
        );
        b.start([&[0, 1], &[0, 1]]);
        b
    }

    #[test]
    fn matrix_leaves_and_playouts() {
        let mut cfg = SearchConfig::bot_policy();
        cfg.fv_w = 0.5;
        let mut b = battle();
        for m in b.state_mut(1).team.iter_mut() {
            m.revealed = true;
        }
        let (my, opp, v) = rollout_matrix(&b, 0, &cfg, 4, None).unwrap();
        assert_eq!((my.len(), opp.len(), v.len()), (3, 2, 6));
        assert!(v.iter().all(|x| (0.0..=1.0).contains(x)));
        // 相手の手を絞っても、同じ種なので最初の列は同じ
        let (_, o1, w) = rollout_matrix(&b, 0, &cfg, 4, Some(&opp[..1])).unwrap();
        assert_eq!(o1, opp[..1]);
        assert_eq!(w, [v[0], v[2], v[4]]);
        let l = leaf_samples(&b, 0, &cfg, 4, 2, 1, Version::V1).unwrap();
        assert!(l
            .iter()
            .all(|s| s.raw.1.len() == 6 * value_net::RAW_MON + value_net::RAW_GLOBAL));
        // 相手が瀕死寸前なら勝率は高い
        let mut c = b.clone();
        for m in c.state_mut(1).team.iter_mut() {
            m.hp = 1;
        }
        assert!(playouts(&c, 0, &cfg, 8).unwrap() > 0.9);
    }
}
