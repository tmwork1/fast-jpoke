//! jpoke 探索の再現 (PHASE4_5 §1.1, §1.2.2, §1.2.3, §2.3, §2.4)。所有: S4-SRCH。
//!
//! 逐次 (`Threads::Sequential`) は jpoke と scores ビット一致・同一 reseed 系列・同一 nodes。
//! 探索 sim の step は `Battle::try_step` (不正コマンドは `Abort::Invalid`)。
//!
//! Nested (§1.2.3) の入れ子探索は `SwitchPolicy::External` の closure 内で走る。closure は `'static`
//! なので `SearchCtl` を借用できない。入れ子の打ち切り・ノード数・unsupported はスレッドローカル
//! (`NESTED`) に記録し、外側は各 `try_step` 直後に回収する (方策は step と同じスレッドで同期的に
//! 呼ばれるので、並列タスク間でも混ざらない)。

use std::cell::{Cell, RefCell};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use arrayvec::ArrayVec;
use fj_core::rng::Random;
use fj_core::{
    Battle, ChanceScript, CmdList, Command, CommandType, InvalidCommand, LazyRandom, Phase,
    SwitchPolicy,
};

use crate::config::{Aggregate, ChanceExpect, InnerValue, InterruptMode, SearchConfig, Threads};
use crate::eval::{blend, evaluate, py_min};
use crate::future_value::{future_value_terms, FvCtx};
use crate::matrix_game::node_value;
use crate::ordered;
use crate::policy::Belief;
use crate::value_net::{self, Version};

/// 候補手ごとのスコア (挿入順 = my_commands 順。jpoke の dict と同順)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scores(pub ArrayVec<(Command, f64), 24>);

impl Scores {
    pub fn get(&self, c: Command) -> Option<f64> {
        self.0.iter().find(|(k, _)| *k == c).map(|(_, v)| *v)
    }
}

/// 根の利得行列 (評価値のまま。行 = 自分の手、列 = 相手の手、行優先)。枝刈りなしの全要素。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RootMatrix {
    pub my: Vec<Command>,
    pub opp: Vec<Command>,
    pub vals: Vec<f64>,
}

/// 探索の打ち切り (jpoke `_DeadlineExceeded` / sim 内の `InvalidCommandError`)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Abort {
    /// 締切超過: その深さを破棄 (`decision.py:130-135`)。
    Deadline,
    /// 探索 sim (Nested の入れ子交代) で不正コマンド。jpoke は `_probe` まで例外が抜ける (§1.2.3)。
    Invalid(InvalidCommand),
}

#[derive(Clone, Debug, PartialEq)]
pub enum SearchError {
    /// jpoke `InvalidCommandError` 相当。
    InvalidCommand { seat: u8, cmd: Command },
    /// 設定不正 (並列 + max_nodes 等)。
    Config(String),
    /// エンジン内部エラー (panic を捕捉した場合のメッセージ等)。
    Engine(String),
    /// 探索 sim 内の技スロット範囲外 (jpoke `resolve_move_at` の IndexError 相当)。
    MoveSlot(fj_core::MoveSlotOutOfRange),
}

impl From<InvalidCommand> for SearchError {
    fn from(e: InvalidCommand) -> Self {
        SearchError::InvalidCommand {
            seat: e.seat,
            cmd: e.cmd,
        }
    }
}

/// 探索全体 (入れ子・並列タスクを含む) で共有する制御 (PHASE4_5 §2.3)。atomics のみ (Sync)。
#[derive(Debug, Default)]
pub struct SearchCtl {
    pub deadline: Option<Instant>,
    /// 0 なし / 1 締切 / 2 不正コマンド (詳細は `invalid`)。
    pub abort: AtomicU8,
    pub invalid: Mutex<Option<InvalidCommand>>,
    /// 生成した探索ノード数 (jpoke `nodes_expanded`。入れ子探索のノードも含む)。
    pub nodes: AtomicU64,
    /// 探索 sim で `Battle::unsupported` が立った (sim_eval の SimStatus::Unsupported 集約, §2.6)。
    pub unsupported: AtomicBool,
    /// Φ (bot `FV_W > 0`): 根の表。None なら葉の評価は従来どおり。
    pub fv: Option<Arc<FvCtx>>,
    /// depth 1 の根の子での Φ の増分 (Command -> 相手の応手・入れ子の葉の平均)。bot `_ProbePlayer._fv_acc`。
    pub fv_delta: Mutex<ArrayVec<(Command, f64), 24>>,
    /// `cfg.collect_matrix` のとき、完走した根の利得行列。
    pub matrix: Mutex<Option<RootMatrix>>,
    /// 1 つ浅い深さの利得行列 (根の枝刈り `cfg.root_adj` の順番決めにだけ使う)。
    pub hint: Option<RootMatrix>,
    /// 覚えた値 (`ordered`) を使い回してよい範囲の番号。1 回の反復深化とその入れ子探索で共通。
    /// 値は席・設定・Φ の表で変わるので、`SearchCtl` はそれらが同じ探索にだけ使う。
    pub(crate) run: RunId,
}

/// 探索の番号 (`SearchCtl::run`)。`default()` は毎回新しい番号。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RunId(u64);

impl Default for RunId {
    fn default() -> RunId {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        RunId(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

impl SearchCtl {
    pub fn new(deadline: Option<Instant>) -> SearchCtl {
        SearchCtl {
            deadline,
            ..SearchCtl::default()
        }
    }
    /// 記録済みの打ち切り理由。
    pub fn aborted(&self) -> Option<Abort> {
        match self.abort.load(Ordering::Relaxed) {
            0 => None,
            1 => Some(Abort::Deadline),
            _ => self.invalid.lock().unwrap().map(Abort::Invalid),
        }
    }
    /// 打ち切りを記録する (締切は他の並列タスクも止める。不正コマンドは最初の 1 件を保持)。
    pub(crate) fn record(&self, a: Abort) {
        match a {
            Abort::Deadline => {
                let _ = self
                    .abort
                    .compare_exchange(0, 1, Ordering::Relaxed, Ordering::Relaxed);
            }
            Abort::Invalid(e) => {
                let mut g = self.invalid.lock().unwrap();
                if g.is_none() {
                    *g = Some(e);
                }
                drop(g);
                let _ = self
                    .abort
                    .compare_exchange(0, 2, Ordering::Relaxed, Ordering::Relaxed);
            }
        }
    }
    /// 締切の確認 (`_ProbePlayer._node_limit_reached` の前半, `decision.py:130-135`)。
    /// 締切なしなら常に Ok (他タスクの不正コマンドでは止めない = 並列でも最初の不正が決定的)。
    #[inline]
    pub(crate) fn check_deadline(&self) -> Result<(), Abort> {
        if let Some(d) = self.deadline {
            if self.abort.load(Ordering::Relaxed) == 1 {
                return Err(Abort::Deadline);
            }
            if Instant::now() > d {
                self.record(Abort::Deadline);
                return Err(Abort::Deadline);
            }
        }
        Ok(())
    }
}

/// decision `_probe` の結果 (PHASE4_5 §2.3)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProbeResult {
    /// 最後に完走した深さの scores。
    pub scores: Scores,
    pub depth_done: u8,
    pub nodes: u64,
    /// 完走した各深さの所要秒。
    pub depth_secs: ArrayVec<f64, 8>,
    /// 締切で破棄した深さ。
    pub aborted_depth: Option<u8>,
    /// `cfg.fv_w != 0` のとき、depth 1 の根の子での Φ の増分 (bot `fv_out` / `Action.fv_delta`)。
    /// 葉が全部決着 (±inf) の手は載らない。
    pub fv_delta: ArrayVec<(Command, f64), 24>,
    /// `cfg.collect_matrix` のとき、`scores` と同じ深さの利得行列。
    pub matrix: Option<RootMatrix>,
}

/// 入れ子探索 (External closure 内) から外側への持ち出し (スレッドローカル)。
#[derive(Clone, Copy, Default)]
struct NestedOut {
    abort: Option<Abort>,
    nodes: u64,
    unsupported: bool,
}

thread_local! {
    /// depth 1 の根の手を評価中なら Some: 葉 (入れ子の葉を含む) の `Φ - Φ根` を評価順に積む。
    static FV_ACC: RefCell<Option<Vec<f64>>> = const { RefCell::new(None) };
    static NESTED: Cell<NestedOut> = const {
        Cell::new(NestedOut { abort: None, nodes: 0, unsupported: false })
    };
}

/// 枝刈りしない窓。
const FULL: (f64, f64) = (f64::NEG_INFINITY, f64::INFINITY);

/// 確率分岐の期待値を勝率の尺度で積む (`cfg.chance`)。勝ちと負けの確率を別々に足すので、少しでも負けが混ざれば +inf にならない。
///
/// 窓 `(lo, hi)` は評価値の尺度。子には「残りが全部勝ち / 全部負けでも外れる」値を窓として渡す (勝率が [0, 1] に収まることを使う)。
struct Expect {
    cfg: ChanceExpect,
    win: f64,
    lose: f64,
    /// まだ足していない確率。
    left: f64,
    window: (f64, f64),
    window_p: (f64, f64),
}

/// 窓の外と言い切るための余裕 (勝率)。丸め誤差で枝刈りなしと食い違わないようにする。
const EXPECT_EPS: f64 = 1e-12;

impl Expect {
    fn new(cfg: ChanceExpect, window: (f64, f64)) -> Expect {
        let mut e = Expect {
            cfg,
            win: 0.0,
            lose: 0.0,
            left: 1.0,
            window,
            window_p: (0.0, 1.0),
        };
        e.window_p = (e.win_lose(window.0).0, e.win_lose(window.1).0);
        e
    }
    /// 評価値 → (勝率, 負け率)。決着は 1 / 0、NaN は互角。
    fn win_lose(&self, v: f64) -> (f64, f64) {
        if v.is_nan() {
            return (0.5, 0.5);
        }
        if v.is_infinite() {
            return if v > 0.0 { (1.0, 0.0) } else { (0.0, 1.0) };
        }
        let x = (self.cfg.k * (v - self.cfg.center)).clamp(-500.0, 500.0);
        (1.0 / (1.0 + (-x).exp()), 1.0 / (1.0 + x.exp()))
    }
    /// 勝ち・負けの確率 (合計は 1 でなくてよい) → 評価値。
    fn score(&self, win: f64, lose: f64) -> f64 {
        if lose <= 0.0 {
            f64::INFINITY
        } else if win <= 0.0 {
            f64::NEG_INFINITY
        } else {
            self.cfg.center + (win / lose).ln() / self.cfg.k
        }
    }
    /// 確率 `w` の子に渡す窓。
    fn child_window(&self, w: f64) -> (f64, f64) {
        let rest = (self.left - w).max(0.0);
        let to = |p: f64| self.score(p, 1.0 - p);
        (
            to((self.window_p.0 - EXPECT_EPS - self.win - rest) / w),
            to((self.window_p.1 + EXPECT_EPS - self.win) / w),
        )
    }
    /// 子の値を足す。全体が窓の外と決まったら、その値 (lo 以下の上界 / hi 以上の下界) を返す。
    fn add(&mut self, w: f64, v: f64, child: (f64, f64)) -> Option<f64> {
        let (p, q) = self.win_lose(v);
        self.win += w * p;
        self.lose += w * q;
        self.left = (self.left - w).max(0.0);
        let low = child.0 > f64::NEG_INFINITY && v <= child.0;
        if low || self.win + self.left <= self.window_p.0 - EXPECT_EPS {
            return Some(
                self.score(self.win + self.left, self.lose)
                    .min(self.window.0),
            );
        }
        let high = child.1 < f64::INFINITY && v >= child.1;
        if high || self.win >= self.window_p.1 + EXPECT_EPS {
            return Some(
                self.score(self.win, self.lose + self.left)
                    .max(self.window.1),
            );
        }
        None
    }
    fn value(&self) -> f64 {
        self.score(self.win, self.lose)
    }
}

/// Nested closure が捕捉する設定 (§2.4)。
struct NestedCtx {
    me: u8,
    max_plies: u8,
    cfg: SearchConfig,
    deadline: Option<Instant>,
    fv: Option<Arc<FvCtx>>,
    run: RunId,
}

impl NestedCtx {
    /// `TreeSearchPlayer.choose_command` (`_searching=False`) の入れ子探索:
    /// `obs2 = sim.build_observation(me)` → `_searching=True, nodes=0` → `_best_command(obs2, max_plies)`。
    fn choose(&self, b: &mut Battle, seat: u8) -> Command {
        let first = b
            .state(seat)
            .last_available
            .first()
            .copied()
            .unwrap_or(Command::Struggle);
        if let Some(c) = ordered::forced_choice(&b.state(seat).last_available) {
            return c;
        }
        // 確率分岐: 同じ道筋で選んだ交代先は読み直さない
        if let Some(c) = b.chance.as_mut().and_then(|s| s.replay_choice()) {
            return c;
        }
        // 同じ step 内の先行呼び出しの記録を退避 (入れ子の step_and_eval が NESTED を回収するため)。
        let prev = NESTED.with(|n| n.take());
        if prev.abort.is_some() {
            NESTED.with(|n| n.set(prev));
            return first; // 既に打ち切り済み (この sim は捨てられる)
        }
        let mut ctl = SearchCtl::new(self.deadline);
        ctl.fv = self.fv.clone();
        ctl.run = self.run;
        let mut s = Searcher {
            me: self.me,
            max_plies: self.max_plies,
            cfg: &self.cfg,
            ctl: &ctl,
            belief: None,
            searching: true,
            nodes: 0,
        };
        // 同じ盤面で選んだ手は使い回す
        let key = s
            .ordered()
            .then(|| b.common_key() ^ ((self.max_plies as u128) << 32 | b.reseed_count as u128));
        if let Some(c) = key.and_then(|k| ordered::known_choice(self.run, k)) {
            NESTED.with(|n| n.set(prev));
            return c;
        }
        let r = b.with_observation(seat, |obs2| {
            obs2.policies[seat as usize] = SwitchPolicy::FallbackCopy;
            if self.cfg.common_rng {
                // このターンの後に読む次のターンと同じ乱数で交代先を選ばない (先の結果を知って選ぶことになる)
                obs2.seed = obs2.child_seed(0);
            }
            let r = s.best_command(obs2, self.max_plies);
            (r, s.nodes)
        });
        NESTED.with(|n| {
            let mut o = prev;
            o.nodes += r.1;
            o.unsupported |= ctl.unsupported.load(Ordering::Relaxed);
            if let Err(a) = r.0 {
                o.abort.get_or_insert(a);
            }
            n.set(o);
        });
        if let (Some(k), Ok((c, _))) = (key, &r.0) {
            ordered::record_choice(self.run, k, *c);
        }
        let c = r.0.map_or(first, |(c, _)| c);
        if let Some(s) = b.chance.as_mut() {
            s.record_choice(c);
        }
        c
    }
}

/// 1 回の探索の状態 (jpoke TreeSearchPlayer のインスタンス変数: `_max_plies`, `_nodes`, `_searching`)。
pub struct Searcher<'a> {
    pub me: u8,
    pub max_plies: u8,
    pub cfg: &'a SearchConfig,
    pub ctl: &'a SearchCtl,
    /// `toplevel_commands` で推定記入するか (BotPolicyPlayer: belief あり)。
    pub belief: Option<&'a Belief>,
    /// 入れ子探索中 (`_searching`)。
    pub searching: bool,
    /// `respect_node_limit` 用のローカルカウンタ (`_nodes`)。
    pub nodes: u64,
}

impl<'a> Searcher<'a> {
    #[inline]
    fn op(&self) -> u8 {
        1 - self.me
    }

    /// `toplevel_commands(b)` (`tree_search_player.py:363-396`)。
    pub fn toplevel_commands(&mut self, b: &mut Battle) -> (CmdList, CmdList) {
        let (me, op) = (self.me, self.op());
        let my = b.available_commands(me);
        let mut opp = b.available_commands(op);
        if let Some(by) = self.belief {
            crate::policy::fill_from_belief(b, op, by);
            for c in self.resolve_estimated(b, op) {
                if !opp.contains(&c) {
                    opp.push(c);
                }
            }
        }
        (my, opp)
    }

    /// `_resolve_estimated_commands(b, s)` (`tree_search_player.py:424-444`)。
    pub fn resolve_estimated(&mut self, b: &mut Battle, seat: u8) -> CmdList {
        let req = b.state(seat).required_command_type;
        if req == Some(CommandType::Switch) {
            return b.available_switch_commands(seat, false);
        }
        let mut cs = b.available_action_commands(seat);
        if !matches!(req, None | Some(CommandType::Any)) {
            cs.retain(|c| c.is_type(req));
        }
        cs
    }

    /// `_score_commands` (`tree_search_player.py:300-329`)。
    pub fn score_commands(
        &mut self,
        b: &mut Battle,
        my: &[Command],
        opp: &[Command],
        plies: u8,
        respect_node_limit: bool,
    ) -> Result<Scores, Abort> {
        let mut scores = Scores::default();
        for &m in my {
            if respect_node_limit && self.node_limit_reached()? {
                break;
            }
            let s = self.score_command(b, m, opp, plies)?;
            scores.0.push((m, s));
        }
        Ok(scores)
    }

    /// `_score_command` (`minimax_player.py:19-50` / blend `decision.py:150-165`)。
    pub fn score_command(
        &mut self,
        b: &mut Battle,
        m: Command,
        opp: &[Command],
        plies: u8,
    ) -> Result<f64, Abort> {
        self.score_command_into(b, m, opp, plies, None)
    }

    /// `score_command` の本体。`row` があれば応手ごとの評価値を opp 順に積む。
    fn score_command_into(
        &mut self,
        b: &mut Battle,
        m: Command,
        opp: &[Command],
        plies: u8,
        mut row: Option<&mut Vec<f64>>,
    ) -> Result<f64, Abort> {
        match self.cfg.aggregate {
            Aggregate::Minimax => {
                // 応手ごとの値が要らなければ、これまでの最小以上と分かった応手は途中で切ってよい (最小は変わらない)
                let cut = row.is_none() && plies > 1 && self.can_prune();
                if cut && self.ordered() {
                    return self.root_row(b, m, opp, plies);
                }
                let mut worst = f64::INFINITY;
                let mut rngs = child_rngs(b, opp.len(), self.cfg.common_rng).into_iter();
                for &o in opp {
                    if self.node_limit_reached()? {
                        break;
                    }
                    let mut sim = branch_with(b, rngs.next(), self.cfg.common_rng);
                    let hi = if cut { worst } else { f64::INFINITY };
                    let v = self.step_and_eval_in(&mut sim, m, o, plies, (FULL.0, hi))?;
                    if let Some(r) = row.as_deref_mut() {
                        r.push(v);
                    }
                    worst = py_min(worst, v);
                }
                Ok(worst)
            }
            Aggregate::Blend { w, win_value } => {
                let mut vals = ArrayVec::<f64, 24>::new();
                let mut rngs = child_rngs(b, opp.len(), self.cfg.common_rng).into_iter();
                for &o in opp {
                    if self.node_limit_reached()? {
                        break;
                    }
                    let mut sim = branch_with(b, rngs.next(), self.cfg.common_rng);
                    vals.push(self.step_and_eval(&mut sim, m, o, plies)?);
                }
                if let Some(r) = row {
                    r.extend(vals.iter());
                }
                Ok(blend(&vals, w, win_value))
            }
        }
    }

    /// 分岐 1 つ: `configure_sim` → `sim.step({me: m, op: o})` → `nodes += 1` → `_evaluate_node`。
    pub(crate) fn step_and_eval(
        &mut self,
        sim: &mut Battle,
        m: Command,
        o: Command,
        plies: u8,
    ) -> Result<f64, Abort> {
        self.step_and_eval_in(sim, m, o, plies, FULL)
    }

    /// `step_and_eval` の窓つき版。値が窓 `(lo, hi)` の外なら、外にあること (lo 以下の上界 / hi 以上の下界) だけが正しい。
    fn step_and_eval_in(
        &mut self,
        sim: &mut Battle,
        m: Command,
        o: Command,
        plies: u8,
        window: (f64, f64),
    ) -> Result<f64, Abort> {
        if let Some(c) = self.cfg.chance {
            return self.step_and_expect(sim, m, o, plies, window, c);
        }
        self.step(sim, m, o)?;
        self.evaluate_node(sim, plies, window)
    }

    /// 探索 sim を 1 ターン進める (`configure_sim` → step → `nodes += 1`)。
    pub(crate) fn step(&mut self, sim: &mut Battle, m: Command, o: Command) -> Result<(), Abort> {
        self.cfg.configure_sim(sim);
        let cmds = if self.me == 0 { [m, o] } else { [o, m] };
        let r = sim.try_step(cmds);
        let nested = NESTED.with(|n| n.replace(NestedOut::default()));
        self.nodes += nested.nodes;
        if nested.unsupported || sim.unsupported {
            self.ctl.unsupported.store(true, Ordering::Relaxed);
        }
        r.map_err(Abort::Invalid)?;
        if let Some(a) = nested.abort {
            self.ctl.record(a);
            return Err(a);
        }
        self.nodes += 1;
        Ok(())
    }

    /// `step_and_eval_in` の確率分岐版 (`cfg.chance`)。1 回進めて分かれ目が無ければそのまま評価し、あれば同じ盤面・同じ乱数から
    /// 結果を変えて進め直して、勝率の期待値を取る。確率の大きい道筋から読む。
    fn step_and_expect(
        &mut self,
        sim: &mut Battle,
        m: Command,
        o: Command,
        plies: u8,
        window: (f64, f64),
        cfg: ChanceExpect,
    ) -> Result<f64, Abort> {
        let base = sim.clone();
        // Φ の増分は、道筋ごとの平均を確率で重み付けして 1 つの葉として積む
        let outer = FV_ACC.with(|a| a.borrow_mut().as_mut().map(std::mem::take));
        let restore = |entries: Vec<f64>| {
            if let Some(mut o) = outer {
                o.extend(entries);
                FV_ACC.with(|a| *a.borrow_mut() = Some(o));
            }
        };
        let take = || {
            FV_ACC
                .with(|a| a.borrow_mut().as_mut().map(std::mem::take))
                .unwrap_or_default()
        };
        sim.chance = Some(Box::default());
        self.step(sim, m, o)?;
        let mut script = sim.chance.take().unwrap_or_default();
        if script.taken.is_empty() {
            let v = self.evaluate_node(sim, plies, window)?;
            restore(take());
            return Ok(v);
        }
        let mut e = Expect::new(cfg, window);
        let mut todo: Vec<(ChanceScript, f64)> = Vec::new();
        let mut phi = (0.0, 0.0);
        let mut next: Battle;
        let mut cur = sim;
        let v = loop {
            todo.extend(script.alternatives());
            let w = script.weight();
            let cw = if window == FULL {
                FULL
            } else {
                e.child_window(w)
            };
            let v = self.evaluate_node(cur, plies, cw)?;
            let acc = take();
            if !acc.is_empty() {
                phi.0 += w * (acc.iter().sum::<f64>() / acc.len() as f64);
                phi.1 += w;
            }
            if let Some(bound) = e.add(w, v, cw) {
                break bound;
            }
            // 残りのうち確率が最大の道筋 (同じなら先に見つけたもの)
            let Some(i) = (0..todo.len()).reduce(|a, b| if todo[b].1 > todo[a].1 { b } else { a })
            else {
                break e.value();
            };
            self.ctl.check_deadline()?;
            next = base.clone();
            next.chance = Some(Box::new(todo.swap_remove(i).0));
            self.step(&mut next, m, o)?;
            script = next.chance.take().unwrap_or_default();
            cur = &mut next;
        };
        restore(if phi.1 > 0.0 {
            vec![phi.0 / phi.1]
        } else {
            vec![]
        });
        Ok(v)
    }

    /// `_evaluate_node` (`tree_search_player.py:398-404`)。
    fn evaluate_node(
        &mut self,
        sim: &mut Battle,
        plies: u8,
        window: (f64, f64),
    ) -> Result<f64, Abort> {
        if sim.judge_winner().is_some() || plies <= 1 {
            return Ok(self.leaf_eval(sim));
        }
        if self.ordered() {
            return self.inner(sim, plies - 1, window);
        }
        Ok(self.best_command_in(sim, plies - 1, window)?.1)
    }

    /// bot `_ProbePlayer.evaluate` (`decision.py`): jpoke の評価 (+ EVAL_*) に、有限なら `FV_W * Φ` を足す。
    /// depth 1 の根の手の評価中 (`FV_ACC` が Some) は `Φ - Φ根` を積む (bot `_fv_acc`)。
    #[inline]
    pub(crate) fn leaf_eval(&self, b: &mut Battle) -> f64 {
        let mut v = evaluate(b, self.me, self.cfg.boost_w, self.cfg.status_w);
        if let Some(fv) = self.ctl.fv.as_deref() {
            if !v.is_infinite() {
                let (phi, terms) = future_value_terms(b, &fv.tables);
                v += fv.w * phi;
                if self.cfg.use_vf() {
                    // 学習した価値関数 (HP 割合差の単位)。決着 (±inf) は上のまま。
                    let net = self.cfg.vf.as_deref().unwrap();
                    let w = self.cfg.vf_w;
                    v = (1.0 - w) * v + w * net.value_at(b, &fv.tables, &terms);
                }
                if self.max_plies == 1 {
                    FV_ACC.with(|a| {
                        if let Some(acc) = a.borrow_mut().as_mut() {
                            acc.push(phi - fv.root);
                        }
                    });
                }
            }
        }
        v
    }

    /// `_best_command` (`tree_search_player.py:234-298`)。plies == max_plies なら toplevel 経路。
    pub fn best_command(&mut self, b: &mut Battle, plies: u8) -> Result<(Command, f64), Abort> {
        self.best_command_in(b, plies, FULL)
    }

    /// 枝刈りしてよいか (値と手が枝刈りなしと一致する条件)。depth 1 で Φ の増分を集める間は全部の葉が要る。
    pub(crate) fn can_prune(&self) -> bool {
        self.cfg.prune
            && self.cfg.max_nodes.is_none()
            && matches!(self.cfg.aggregate, Aggregate::Minimax)
            && matches!(self.cfg.inner, InnerValue::MaxMin)
            && !(self.max_plies == 1 && self.ctl.fv.is_some())
    }

    /// `score_commands` + 最大の手の αβ 版。子の乱数は (i, j) の番号で決まる (`branch_nth`) ので、順番を変えても
    /// 値は同じ。`window` の内側の値と、窓が `FULL` のときの手は枝刈りなしと一致する (同点は先の手)。
    fn best_pruned(
        &mut self,
        b: &mut Battle,
        my: &[Command],
        opp: &[Command],
        plies: u8,
        (alpha, beta): (f64, f64),
    ) -> Result<(Command, f64), Abort> {
        let n = opp.len();
        let mut order: ArrayVec<usize, 24> = (0..n).collect(); // 直前に手を潰した応手を先に試す
        let mut best = (my[0], f64::NEG_INFINITY);
        for (i, &m) in my.iter().enumerate() {
            let need = best.1.max(alpha); // これを超えない手は選ばれない
            let mut worst = f64::INFINITY;
            for t in 0..n {
                self.ctl.check_deadline()?;
                let j = order[t];
                let mut sim = crate::fork::child(b, crate::fork::branch_index(i, j, n), self.cfg);
                let v =
                    self.step_and_eval_in(&mut sim, m, opp[j], plies, (need, worst.min(beta)))?;
                worst = py_min(worst, v);
                if worst <= need {
                    order[..=t].rotate_right(1);
                    break;
                }
            }
            if worst > best.1 {
                best = (m, worst);
                if worst >= beta {
                    break;
                }
            }
        }
        b.advance_reseed((my.len() * n) as u32);
        Ok(best)
    }

    /// 根の枝刈り版 `score_commands` (`cfg.root_adj`)。`score + adj` が最大の手と、その同点の手の score は正確。
    /// `rows[i]` は `my[i]` の、根の全部の手 (`n_all` 個) の中での番号。
    #[allow(clippy::too_many_arguments)]
    fn root_pruned(
        &mut self,
        b: &mut Battle,
        my: &[Command],
        (rows, n_all): (&[usize], usize),
        opp: &[Command],
        plies: u8,
        adj: &[(Command, f64)],
        hint: Option<&RootMatrix>,
    ) -> Result<Scores, Abort> {
        let n = opp.len();
        let mut adj: Vec<f64> = my
            .iter()
            .map(|m| adj.iter().find(|(c, _)| c == m).map_or(0.0, |x| x.1))
            .collect();
        if adj.iter().all(|&a| a == f64::NEG_INFINITY) {
            adj.fill(0.0);
        }
        let hint = hint.filter(|h| h.my == my && h.opp == opp && h.vals.len() == my.len() * n);
        let row = |i: usize| hint.map(|h| &h.vals[i * n..(i + 1) * n]);
        let mut order: Vec<usize> = (0..my.len()).collect();
        if hint.is_some() {
            let key: Vec<f64> = (0..my.len())
                .map(|i| row(i).unwrap().iter().copied().fold(f64::INFINITY, py_min) + adj[i])
                .collect();
            order.sort_by(|&x, &y| key[y].total_cmp(&key[x]));
        }
        let mut out = vec![f64::NAN; my.len()];
        let mut top = f64::NEG_INFINITY;
        for &i in &order {
            let need = if top == f64::NEG_INFINITY {
                top
            } else if adj[i] == f64::NEG_INFINITY {
                f64::MAX
            } else {
                (top - adj[i] - 1e-9).min(f64::MAX)
            };
            let mut cols: ArrayVec<usize, 24> = (0..n).collect();
            if let Some(r) = row(i) {
                cols.sort_by(|&x, &y| r[x].total_cmp(&r[y]));
            }
            let mut worst = f64::INFINITY;
            for &j in &cols {
                self.ctl.check_deadline()?;
                let k = crate::fork::branch_index(rows[i], j, n);
                let mut sim = crate::fork::child(b, k, self.cfg);
                let v = self.step_and_eval_in(&mut sim, my[i], opp[j], plies, (need, worst))?;
                worst = py_min(worst, v);
                if worst <= need && need > f64::NEG_INFINITY {
                    break;
                }
            }
            out[i] = worst;
            if worst > need {
                top = top.max(worst + adj[i]);
            }
        }
        b.advance_reseed((n_all * n) as u32);
        Ok(Scores(my.iter().copied().zip(out).collect()))
    }

    fn best_command_in(
        &mut self,
        b: &mut Battle,
        plies: u8,
        window: (f64, f64),
    ) -> Result<(Command, f64), Abort> {
        let me = self.me;
        let (my, opp) = if plies == self.max_plies {
            let (my, opp) = self.toplevel_commands(b);
            if my.is_empty() || opp.is_empty() {
                return Ok((fallback(b, me), f64::NAN));
            }
            (my, opp)
        } else {
            let (my, opp) = self.inner_commands(b);
            if my.is_empty() || opp.is_empty() {
                let v = self.leaf_eval(b);
                return Ok((Command::Struggle, v));
            }
            (my, opp)
        };
        if let InnerValue::Nash {
            k,
            center,
            worst_w,
            iters,
        } = self.cfg.inner
        {
            let mut vals = Vec::with_capacity(my.len() * opp.len());
            for &m in my.iter() {
                self.score_command_into(b, m, &opp, plies, Some(&mut vals))?;
            }
            // max_nodes で欠けた行列は解けないので、その場合だけ下の従来経路
            if vals.len() == my.len() * opp.len() {
                let (i, v) = node_value(
                    &vals,
                    my.len(),
                    opp.len(),
                    (k, center),
                    worst_w,
                    iters as usize,
                );
                return Ok((my[i], v));
            }
        }
        if self.ordered() && window == FULL {
            return self.best_top(b, &my, &opp, plies);
        }
        if self.can_prune() {
            return self.best_pruned(b, &my, &opp, plies, window);
        }
        let scores = self.score_commands(b, &my, &opp, plies, true)?;
        let mut best = (my[0], f64::NEG_INFINITY);
        for &(c, s) in scores.0.iter() {
            if s > best.1 {
                best = (c, s);
            }
        }
        Ok(best)
    }

    /// `_node_limit_reached` (`tree_search_player.py:360` + `decision.py:130-135`)。締切超過は Err。
    pub fn node_limit_reached(&self) -> Result<bool, Abort> {
        self.ctl.check_deadline()?;
        Ok(self.cfg.max_nodes.is_some_and(|n| self.nodes >= n))
    }

    /// 探索開始時の方策配線 (§2.4): `obs.policies[1-me] = FirstLegal` (観測由来なら `obs_stub` 由来の
    /// 代役のまま)、`obs.policies[me] = FallbackCopy` (Fallback) / `External(nested)` (Nested)。
    pub fn wire_policies(&self, obs: &mut Battle) {
        let (me, op) = (self.me as usize, self.op() as usize);
        if !obs.from_observation {
            obs.policies[op] = SwitchPolicy::FirstLegal;
        }
        obs.policies[me] = match self.cfg.interrupt {
            InterruptMode::Fallback => SwitchPolicy::FallbackCopy,
            InterruptMode::Nested => {
                let ctx = Arc::new(NestedCtx {
                    me: self.me,
                    max_plies: self.max_plies,
                    cfg: self.cfg.clone(),
                    deadline: self.ctl.deadline,
                    fv: self.ctl.fv.clone(),
                    run: self.ctl.run,
                });
                SwitchPolicy::External(Arc::new(move |b: &mut Battle, seat: u8| {
                    ctx.choose(b, seat)
                }))
            }
        };
    }
}

/// `b` の次の `n` 個の子 (`branch` 順) の乱数を前もって初期化する (`Random::new_many` で 4 本ずつ)。
/// 子の MT 初期化 (seed ごとの逐次計算) が探索 1 分岐の過半を占めるため。`Random::new(seed)` は seed の
/// 純関数なので、遅延初期化 (`LazyRandom::Seeded`) と結果は同じ (子が乱数を使わなければ無駄になるだけ)。
/// `common` (`cfg.common_rng`) なら全部同じ乱数。
fn child_rngs(b: &Battle, n: usize, common: bool) -> ArrayVec<Box<Random>, 24> {
    let mut out = ArrayVec::new();
    if common {
        let r = Box::new(Random::new(b.common_child_seed() as u64));
        out.extend((0..n.min(24)).map(|_| r.clone()));
        return out;
    }
    let n = n.min(24) as u32;
    let mut k = 0u32;
    while k < n {
        let rest = n - k;
        let s = |i: u32| b.child_seed(k + i.min(rest - 1));
        let take = match rest {
            1 => {
                out.push(Box::new(Random::new(s(0) as u64)));
                1
            }
            2 => {
                out.extend(Random::new_many([s(0), s(1)]));
                2
            }
            // 3 本のときは 4 本目を同じ seed で埋めて捨てる (所要時間は本数にほぼ依らない)
            _ => {
                let t = rest.min(4);
                let rs = Random::new_many([s(0), s(1), s(2), s(3)]);
                out.extend(rs.into_iter().take(t as usize));
                t
            }
        };
        k += take;
    }
    out
}

/// `b.branch()` に事前初期化した乱数を付ける (`child_rngs` の対応する要素)。
#[inline]
fn branch_with(b: &mut Battle, rng: Option<Box<Random>>, common: bool) -> Battle {
    let mut sim = if common {
        b.advance_reseed(1);
        b.branch_common()
    } else {
        b.branch()
    };
    if let Some(r) = rng {
        sim.rng = LazyRandom::Live(r);
    }
    sim
}

/// `TreeSearchPlayer.fallback` (`tree_search_player.py:99-106`): `b.available_commands(me)` から
/// `b.decision_rng` で choice。候補が空なら STRUGGLE (jpoke は IndexError)。
fn fallback(b: &mut Battle, me: u8) -> Command {
    let cmds = b.available_commands(me);
    if cmds.is_empty() {
        return Command::Struggle;
    }
    let i = b.decision_rng().choice_index(cmds.len());
    cmds[i]
}

/// jpoke `evaluate_commands(obs)` (`tree_search_player.py:446-475`)。`obs` は観測済み盤面。
/// 呼び出しで `obs.reseed_count` と推定記入 (belief あり時) が進む = jpoke と同じ。
/// `cfg.threads` が Rayon ならトップのみ並列 (`fork::par_score_commands`)。
/// `max_nodes` は jpoke 同様この呼び出し中 (入れ子含む) 無効。`obs.policies` は呼び出し後に元へ戻す。
pub fn evaluate_commands(
    obs: &mut Battle,
    me: u8,
    max_plies: u8,
    cfg: &SearchConfig,
    belief: Option<&Belief>,
    ctl: &SearchCtl,
) -> Result<Scores, Abort> {
    let mut c = cfg.clone();
    c.max_nodes = None;
    let cfg = &c;
    let mut s = Searcher {
        me,
        max_plies,
        cfg,
        ctl,
        belief,
        searching: false,
        nodes: 0,
    };
    let (all, opp) = s.toplevel_commands(obs);
    if opp.is_empty() {
        return Ok(Scores::default());
    }
    // 根で読む手 (`cfg.root_commands`) と、その全部の手の中での番号
    let picked = |c: &Command| cfg.root_commands.as_ref().is_none_or(|r| r.contains(c));
    let rows: Vec<usize> = (0..all.len()).filter(|&i| picked(&all[i])).collect();
    let my: Vec<Command> = rows.iter().map(|&i| all[i]).collect();
    let saved = obs.policies.clone();
    s.wire_policies(obs);
    // Φ の増分 (bot `_fv_acc`) を集めるのは depth 1 の根だけ (bot: `max_plies == 1`)。
    let collect = ctl.fv.is_some() && max_plies == 1;
    let mut deltas: ArrayVec<(Command, Vec<f64>), 24> = ArrayVec::new();
    let mut mat: Option<Vec<f64>> = cfg
        .collect_matrix
        .then(|| Vec::with_capacity(my.len() * opp.len()));
    let root_prune = cfg.root_adj.is_some() && max_plies > 1 && s.can_prune();
    let r = match cfg.threads {
        Threads::Sequential if collect || mat.is_some() || my.len() < all.len() && !root_prune => {
            // score_commands (respect_node_limit=false) と同じ走査。手ごとに葉の増分を積む。
            let mut scores = Scores::default();
            let mut res = Ok(());
            for (i, &m) in all.iter().enumerate() {
                if !rows.contains(&i) {
                    obs.advance_reseed(opp.len() as u32); // 読まない手の分も乱数の番号を進める
                    continue;
                }
                FV_ACC.with(|a| *a.borrow_mut() = collect.then(Vec::new));
                let v = s.score_command_into(obs, m, &opp, max_plies, mat.as_mut());
                let acc = FV_ACC.with(|a| a.borrow_mut().take()).unwrap_or_default();
                match v {
                    Ok(v) => {
                        scores.0.push((m, v));
                        if collect {
                            deltas.push((m, acc));
                        }
                    }
                    Err(e) => {
                        res = Err(e);
                        break;
                    }
                }
            }
            res.map(|_| scores)
        }
        Threads::Sequential if root_prune => {
            let adj = cfg.root_adj.as_deref().unwrap();
            let rows = (&rows[..], all.len());
            s.root_pruned(obs, &my, rows, &opp, max_plies, adj, ctl.hint.as_ref())
        }
        Threads::Sequential => s.score_commands(obs, &my, &opp, max_plies, false),
        Threads::Rayon(_) => {
            let n_opp = opp.len();
            let accs: Mutex<Vec<Vec<f64>>> = Mutex::new(vec![Vec::new(); my.len() * n_opp]);
            let cells: Mutex<Vec<f64>> = Mutex::new(vec![f64::NAN; my.len() * n_opp]);
            let eval_child = |mut child: Battle, i: usize, j: usize| -> Result<f64, Abort> {
                let mut cs = Searcher {
                    me,
                    max_plies,
                    cfg,
                    ctl,
                    belief,
                    searching: false,
                    nodes: 0,
                };
                if collect {
                    FV_ACC.with(|a| *a.borrow_mut() = Some(Vec::new()));
                }
                let v = cs.step_and_eval(&mut child, my[i], opp[j], max_plies);
                if collect {
                    let acc = FV_ACC.with(|a| a.borrow_mut().take()).unwrap_or_default();
                    accs.lock().unwrap()[i * n_opp + j] = acc;
                }
                ctl.nodes.fetch_add(cs.nodes, Ordering::Relaxed);
                if let (true, Ok(x)) = (cfg.collect_matrix, &v) {
                    cells.lock().unwrap()[i * n_opp + j] = *x;
                }
                v
            };
            let rows = (&rows[..], all.len());
            let r = crate::fork::par_score_commands(obs, &my, rows, &opp, cfg, ctl, eval_child)
                .map(|v| Scores(v.into_iter().collect()));
            if let Some(m) = mat.as_mut() {
                *m = cells.into_inner().unwrap();
            }
            if collect && r.is_ok() {
                // 逐次と同じ順 (相手の応手 j 昇順、各分岐内は評価順) に連結
                let mut accs = accs.into_inner().unwrap();
                for (i, &m) in my.iter().enumerate() {
                    let mut v = Vec::new();
                    for a in accs[i * n_opp..(i + 1) * n_opp].iter_mut() {
                        v.append(a);
                    }
                    deltas.push((m, v));
                }
            }
            r
        }
    };
    obs.policies = saved;
    ctl.nodes.fetch_add(s.nodes, Ordering::Relaxed);
    if let (Some(vals), true) = (mat, r.is_ok()) {
        *ctl.matrix.lock().unwrap() = Some(RootMatrix {
            my: my.to_vec(),
            opp: opp.to_vec(),
            vals,
        });
    }
    if collect && r.is_ok() {
        let mut g = ctl.fv_delta.lock().unwrap();
        g.clear();
        for (m, v) in deltas {
            if !v.is_empty() {
                // Python `sum(v) / len(v)` (0 から逐次加算)
                let sum = v.iter().fold(0.0, |acc, &x| acc + x);
                g.push((m, sum / v.len() as f64));
            }
        }
    }
    r
}

/// `_ProbePlayer.choose_command` の反復深化 (`decision.py:171-195`)。`obs` は観測済み盤面。
/// depth 1 は締切なしで完走、depth>1 は `(now-t0) + last*growth > time_limit` で打ち切り。
pub fn iterative_deepening(
    obs: &mut Battle,
    me: u8,
    cfg: &SearchConfig,
) -> Result<ProbeResult, SearchError> {
    if matches!(cfg.threads, Threads::Rayon(_)) && cfg.max_nodes.is_some() {
        return Err(SearchError::Config(
            "threads (並列) と max_nodes は併用できない".into(),
        ));
    }
    let t0 = Instant::now();
    let mut res = ProbeResult::default();
    let mut last = 0.0f64;
    // Φ の表は根 (観測) で 1 回だけ作る (bot `_ProbePlayer._toplevel_commands`)。
    let fv =
        (cfg.fv_w != 0.0 || cfg.use_vf()).then(|| Arc::new(FvCtx::new(obs, me, cfg.fv_w, cfg.fv)));
    // 根の枝刈りの順番決めに、1 つ浅い深さの行列を使う
    let mut hint: Option<RootMatrix> = None;
    let shallow = (cfg.root_adj.is_some() && !cfg.collect_matrix).then(|| SearchConfig {
        collect_matrix: true,
        ..cfg.clone()
    });
    let run = RunId::default();
    ordered::reset();
    for depth in 1..=cfg.max_depth {
        if depth > 1 {
            if let Some(tl) = cfg.time_limit {
                if t0.elapsed().as_secs_f64() + last * cfg.growth > tl.as_secs_f64() {
                    break;
                }
            }
        }
        let t1 = Instant::now();
        let deadline = if depth == 1 {
            None
        } else {
            cfg.time_limit.map(|tl| t0 + tl)
        };
        let mut ctl = SearchCtl::new(deadline);
        ctl.fv = fv.clone();
        ctl.run = run;
        ctl.hint = hint.take();
        let c = shallow.as_ref().filter(|_| depth == 1 && cfg.max_depth > 1);
        let r = evaluate_commands(obs, me, depth, c.unwrap_or(cfg), None, &ctl);
        res.nodes += ctl.nodes.load(Ordering::Relaxed);
        match r {
            Ok(s) => {
                if depth == 1 && fv.is_some() {
                    res.fv_delta = ctl.fv_delta.lock().unwrap().clone();
                }
                res.scores = s;
                res.matrix = ctl.matrix.lock().unwrap().take();
                if shallow.is_some() {
                    hint = res.matrix.take();
                }
                res.depth_done = depth;
                last = t1.elapsed().as_secs_f64();
                let _ = res.depth_secs.try_push(last);
            }
            Err(Abort::Deadline) => {
                res.aborted_depth = Some(depth);
                break;
            }
            Err(Abort::Invalid(e)) => return Err(e.into()),
        }
    }
    Ok(res)
}

/// decision `_probe` の `battle.step()` 以降 (`decision.py:357-401`): `resolve_command_at("action")` の
/// 前準備 (両席 `last_available` / `required=Any`, phase=Action) → `build_observation(me)` → 反復深化。
/// `b` は同期済みの本物の盤面 (b 自体の状態は jpoke と同じだけ変わる)。エンジンの panic は `Engine`。
pub fn probe(b: &mut Battle, me: u8, cfg: &SearchConfig) -> Result<ProbeResult, SearchError> {
    catch_unwind(AssertUnwindSafe(|| {
        let old = b.phase;
        b.phase = Phase::Action;
        for i in 0..2u8 {
            let cmds = b.available_commands(i);
            let st = b.state_mut(i);
            st.last_available = cmds;
            st.required_command_type = Some(CommandType::Any);
        }
        let r = b.with_observation(me, |obs| iterative_deepening(obs, me, cfg));
        b.phase = old;
        r
    }))
    .unwrap_or_else(|e| match e.downcast_ref::<fj_core::MoveSlotOutOfRange>() {
        Some(m) => Err(SearchError::MoveSlot(*m)),
        None => Err(SearchError::Engine(fj_core::panic_message(&*e))),
    })
}

/// [`vf_samples`] の結果: 根と子の、陣営ごとの特徴量。
pub type VfSamples = ([Vec<f32>; 2], Option<[Vec<f32>; 2]>);

/// 学習データ用: 席 `me` の観測 (probe の根と同じ) の特徴量と、観測上で `cmds` (席順の手) を 1 手進めた子
/// (探索の葉と同じ sim 設定) の特徴量 (版 `version`)。子は決着・不正な手なら None。`b` は変えない。
pub fn vf_samples(
    b: &Battle,
    me: u8,
    cfg: &SearchConfig,
    cmds: Option<[Command; 2]>,
    version: Version,
) -> Result<VfSamples, SearchError> {
    catch_unwind(AssertUnwindSafe(|| {
        let mut b = b.clone();
        b.phase = Phase::Action;
        for i in 0..2u8 {
            let cs = b.available_commands(i);
            let st = b.state_mut(i);
            st.last_available = cs;
            st.required_command_type = Some(CommandType::Any);
        }
        let mut obs = b.build_observation(me);
        let t = crate::future_value::RootTables::build(&obs, me, cfg.fv);
        let feats =
            |b: &Battle| value_net::features_of(version, b, &t, &future_value_terms(b, &t).1);
        let root = feats(&obs);
        let Some(cmds) = cmds else {
            return (root, None);
        };
        obs.policies[me as usize] = SwitchPolicy::FallbackCopy;
        obs.phase = Phase::Action;
        if (0..2u8).any(|i| !obs.available_commands(i).contains(&cmds[i as usize])) {
            return (root, None);
        }
        let mut sim = obs.branch();
        cfg.configure_sim(&mut sim);
        if sim.try_step(cmds).is_err() || sim.judge_winner().is_some() {
            return (root, None);
        }
        let c = feats(&sim);
        (root, Some(c))
    }))
    .map_err(|e| SearchError::Engine(fj_core::panic_message(&*e)))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use fj_core::fj_data::{Move, Species};
    use fj_core::{BattleOption, Pokemon, PokemonBuild};

    use super::*;

    fn mon(species: &str, moves: &[&str]) -> Pokemon {
        let mut b = PokemonBuild::new(Species::from_name(species).unwrap());
        b.moves = moves.iter().map(|m| Move::from_name(m).unwrap()).collect();
        Pokemon::new(&b)
    }

    /// 3v3 (ハンドラなし攻撃技 + とんぼがえり)。start 済み、phase=Action・両席 last_available 設定済み。
    fn battle3(seed: u32) -> Battle {
        let t0 = [
            mon("ガブリアス", &["じしん", "ドラゴンクロー", "かげうち"]),
            mon("カイリュー", &["しんそく", "ドラゴンクロー"]),
            mon("メタグロス", &["ボディプレス", "サイコショック"]),
        ];
        let t1 = [
            mon(
                "ハッサム",
                &["とんぼがえり", "シザークロス", "アクセルロック"],
            ),
            mon("ドサイドン", &["イカサマ", "ドリルライナー"]),
            mon("ミミッキュ", &["かげうち", "つじぎり"]),
        ];
        let mut b = Battle::new(
            [t0.into_iter().collect(), t1.into_iter().collect()],
            seed,
            3,
            BattleOption {
                open_sheet: true,
                terastal: false,
                ..BattleOption::default()
            },
        );
        b.start([&[0, 1, 2], &[0, 1, 2]]);
        prep(&mut b);
        b
    }

    /// `resolve_command_at("action")` の前準備 (probe と同じ)。
    fn prep(b: &mut Battle) {
        b.phase = Phase::Action;
        for i in 0..2u8 {
            let c = b.available_commands(i);
            b.state_mut(i).last_available = c;
            b.state_mut(i).required_command_type = Some(CommandType::Any);
        }
    }

    fn cfg(threads: Threads, interrupt: InterruptMode, aggregate: Aggregate) -> SearchConfig {
        SearchConfig {
            threads,
            interrupt,
            aggregate,
            time_limit: None,
            ..SearchConfig::default()
        }
    }

    fn bits(s: &Scores) -> Vec<(Command, u64)> {
        s.0.iter().map(|(c, v)| (*c, v.to_bits())).collect()
    }

    /// 自分の先頭が瀕死寸前 (相手の攻撃で倒れ、ターン途中の交代 = Nested の入れ子探索が起こる)。
    fn low_hp(mut b: Battle) -> Battle {
        let a = b.active(0).unwrap();
        b.mon_mut(a).hp = 1;
        b
    }

    fn run(b: &Battle, depth: u8, c: &SearchConfig) -> (Scores, u32, u64) {
        let mut obs = b.clone();
        let ctl = SearchCtl::new(None);
        // 反復深化と同じく depth 1.. を同じ obs で順に
        let mut s = Scores::default();
        for d in 1..=depth {
            s = evaluate_commands(&mut obs, 0, d, c, None, &ctl).unwrap();
        }
        (s, obs.reseed_count, ctl.nodes.load(Ordering::Relaxed))
    }

    /// 並列 = 逐次 (scores ビット一致・reseed_count・nodes)。minimax / blend、Fallback / Nested、深さ 1/2。
    #[test]
    fn parallel_matches_sequential() {
        let aggs = [
            Aggregate::Minimax,
            Aggregate::Blend {
                w: 0.5,
                win_value: 2.0,
            },
        ];
        for (seed, b) in [(1, battle3(1)), (2, low_hp(battle3(2)))] {
            for agg in aggs {
                for im in [InterruptMode::Fallback, InterruptMode::Nested] {
                    for depth in 1..=2 {
                        let seq = run(&b, depth, &cfg(Threads::Sequential, im, agg));
                        let par = run(&b, depth, &cfg(Threads::Rayon(4), im, agg));
                        assert_eq!(
                            bits(&seq.0),
                            bits(&par.0),
                            "seed={seed} {agg:?} {im:?} d={depth}"
                        );
                        assert_eq!((seq.1, seq.2), (par.1, par.2));
                        assert!(!seq.0 .0.is_empty());
                    }
                }
            }
        }
    }

    /// 行列の収集は scores を変えず、行ごとの最小 = minimax の scores。逐次 = 並列。
    #[test]
    fn collected_matrix_matches_scores() {
        let b = low_hp(battle3(2));
        for (th, depth) in [(Threads::Sequential, 2), (Threads::Rayon(3), 1)] {
            let base = SearchConfig {
                max_depth: depth,
                ..cfg(th, InterruptMode::Nested, Aggregate::Minimax)
            };
            let on = SearchConfig {
                collect_matrix: true,
                ..base.clone()
            };
            let r0 = iterative_deepening(&mut b.clone(), 0, &base).unwrap();
            let r1 = iterative_deepening(&mut b.clone(), 0, &on).unwrap();
            assert!(r0.matrix.is_none());
            assert_eq!(bits(&r0.scores), bits(&r1.scores));
            assert_eq!(r0.nodes, r1.nodes);
            let m = r1.matrix.unwrap();
            assert_eq!(m.vals.len(), m.my.len() * m.opp.len());
            for (i, &(c, s)) in r1.scores.0.iter().enumerate() {
                let row = &m.vals[i * m.opp.len()..(i + 1) * m.opp.len()];
                assert_eq!(m.my[i], c);
                assert_eq!(row.iter().fold(f64::INFINITY, |a, &v| py_min(a, v)), s);
            }
        }
    }

    /// 枝刈りは根の scores・行列・reseed_count・Φ の増分を変えず、ノード数だけ減らす。
    #[test]
    fn prune_is_exact() {
        for seed in 1..=6 {
            let b = if seed % 2 == 0 {
                low_hp(battle3(seed))
            } else {
                battle3(seed)
            };
            for (depth, fv_w) in [(2, 0.0), (2, 0.5), (3, 0.0)] {
                let off = SearchConfig {
                    max_depth: depth,
                    collect_matrix: true,
                    fv_w,
                    ..cfg(
                        Threads::Sequential,
                        if depth == 3 {
                            InterruptMode::Fallback
                        } else {
                            InterruptMode::Nested
                        },
                        Aggregate::Minimax,
                    )
                };
                let on = SearchConfig {
                    prune: true,
                    ..off.clone()
                };
                let (mut x, mut y) = (b.clone(), b.clone());
                let r0 = iterative_deepening(&mut x, 0, &off).unwrap();
                let r1 = iterative_deepening(&mut y, 0, &on).unwrap();
                assert_eq!(bits(&r0.scores), bits(&r1.scores), "seed={seed} d={depth}");
                assert_eq!(r0.matrix, r1.matrix);
                assert_eq!(r0.fv_delta, r1.fv_delta);
                assert_eq!(x.reseed_count, y.reseed_count);
                assert!(r1.nodes < r0.nodes);
            }
        }
    }

    /// 根で読む手を絞っても、読んだ手の score・行列の行・Φ の増分と、進む乱数の数は、全部読んだときと一致する。
    #[test]
    fn root_commands_rows_match_full() {
        for seed in 1..=4 {
            let b = if seed % 2 == 0 {
                low_hp(battle3(seed))
            } else {
                battle_chance(seed)
            };
            for (depth, common_rng) in [(2, false), (2, true), (3, true)] {
                let full = SearchConfig {
                    max_depth: depth,
                    collect_matrix: true,
                    prune: true,
                    common_rng,
                    fv_w: 0.5,
                    ..cfg(
                        Threads::Sequential,
                        InterruptMode::Nested,
                        Aggregate::Minimax,
                    )
                };
                let run = |c: &SearchConfig| {
                    let mut o = b.clone();
                    let r = iterative_deepening(&mut o, 0, c).unwrap();
                    (r, o.reseed_count)
                };
                let (r0, n0) = run(&full);
                let m0 = r0.matrix.unwrap();
                let n = m0.opp.len();
                // 先頭でない手を、並びと違う順で指定する。選べない手 (Struggle) は無視
                let last = m0.my.len() - 1;
                let pick = vec![m0.my[last], Command::Struggle, m0.my[1]];
                for (threads, matrix, adj) in [
                    (Threads::Sequential, true, None),
                    (Threads::Rayon(2), true, None),
                    (Threads::Sequential, false, None),
                    (Threads::Sequential, false, Some(vec![])),
                ] {
                    let tag = format!("seed={seed} d={depth} {common_rng} {threads:?} {matrix}");
                    let pruned = adj.is_some();
                    let (r, k) = run(&SearchConfig {
                        root_commands: Some(pick.clone()),
                        collect_matrix: matrix,
                        root_adj: adj,
                        threads,
                        ..full.clone()
                    });
                    assert_eq!(k, n0, "{tag}");
                    assert!(r.nodes < r0.nodes);
                    let got: Vec<Command> = r.scores.0.iter().map(|x| x.0).collect();
                    assert_eq!(got, [m0.my[1], m0.my[last]], "{tag}");
                    let want: Vec<f64> = got.iter().map(|&c| r0.scores.get(c).unwrap()).collect();
                    let top = want.iter().fold(f64::NEG_INFINITY, |a, &x| a.max(x));
                    for (x, w) in r.scores.0.iter().zip(&want) {
                        if !pruned || *w == top {
                            assert_eq!(x.1.to_bits(), w.to_bits(), "{tag}");
                        }
                    }
                    for d in &r.fv_delta {
                        assert!(r0.fv_delta.contains(d), "{tag}");
                    }
                    if let Some(m) = r.matrix {
                        assert_eq!((&m.my, &m.opp), (&got, &m0.opp));
                        for (row, i) in m.vals.chunks(n).zip([1, last]) {
                            assert_eq!(row, &m0.vals[i * n..(i + 1) * n], "{tag}");
                        }
                    }
                }
            }
        }
    }

    /// 共通乱数: 相手 (こおり) の行動が結果を変えない盤面では、応手 (同じ技 2 つ) の値が揃う。既定は標本ごとにばらつく。
    /// 起こりやすい結果に固定すると、こおりは溶けないまま読む。枝刈り・並列・深さ 1 の回数によらず同じ。
    #[test]
    fn common_rng_shares_events_between_replies() {
        use fj_core::fj_data::Ailment;
        let row = |seed: u32, common_rng: bool, likely: bool| {
            let mut b = battle3(seed);
            let f = b.active(1).unwrap();
            for i in 0..3 {
                b.mon_mut(f).moves[i] =
                    fj_core::MoveSlot::new(Move::from_name("シザークロス").unwrap());
            }
            b.force_ailment(f, Ailment::Freeze, None, None);
            prep(&mut b);
            let mut c = SearchConfig {
                max_depth: 1,
                collect_matrix: true,
                common_rng,
                ..cfg(
                    Threads::Sequential,
                    InterruptMode::Nested,
                    Aggregate::Minimax,
                )
            };
            c.sim.likely_events = likely;
            c.sim.critical_mode = Some(fj_core::CriticalMode::GuaranteedOnly);
            let m = iterative_deepening(&mut b, 0, &c).unwrap().matrix.unwrap();
            m.vals[..3].to_vec()
        };
        let same = |r: &[f64]| r.iter().all(|v| *v == r[0]);
        let seeds = 1..=12;
        assert!(seeds.clone().any(|s| !same(&row(s, false, false))));
        assert!(seeds.clone().all(|s| same(&row(s, true, false))));
        let common: Vec<f64> = seeds.clone().map(|s| row(s, true, false)[0]).collect();
        assert!(!same(&common), "seed が違えば結果も違う");
        let frozen = common.iter().fold(f64::NEG_INFINITY, |a, &v| a.max(v));
        for (s, c) in seeds.flat_map(|s| [(s, false), (s, true)]) {
            assert_eq!(row(s, c, true), [frozen; 3]);
        }
    }

    /// 共通乱数・固定でも、枝刈り = なし、並列 = 逐次。
    #[test]
    fn common_rng_prune_and_threads_are_exact() {
        for seed in 1..=4 {
            let b = if seed % 2 == 0 {
                low_hp(battle3(seed))
            } else {
                battle_chance(seed)
            };
            for likely in [false, true] {
                let mut off = SearchConfig {
                    collect_matrix: true,
                    common_rng: true,
                    fv_w: 0.5,
                    ..cfg(
                        Threads::Sequential,
                        InterruptMode::Nested,
                        Aggregate::Minimax,
                    )
                };
                off.sim.likely_events = likely;
                let run = |c: &SearchConfig| {
                    let mut o = b.clone();
                    let r = iterative_deepening(&mut o, 0, c).unwrap();
                    (bits(&r.scores), r.matrix, r.fv_delta, o.reseed_count)
                };
                let base = run(&off);
                for (prune, threads) in [
                    (true, Threads::Sequential),
                    (false, Threads::Rayon(2)),
                    (true, Threads::Rayon(2)),
                ] {
                    let c = SearchConfig {
                        prune,
                        threads,
                        ..off.clone()
                    };
                    assert_eq!(base, run(&c), "seed={seed} {prune} {threads:?}");
                }
            }
        }
    }

    /// 共通乱数の並べ替え探索 (`ordered`): 自分にターン途中の交代がある局面で、根の手の値と入れ子探索の選ぶ手が、
    /// 枝刈りなしとビット一致。読む数は減る。
    #[test]
    fn ordered_search_is_exact() {
        for (seed, depth) in [(1, 2), (3, 3)] {
            let mut b = battle3(seed);
            if depth == 3 {
                // 手を減らし、すぐ倒れる HP にして小さくする
                for m in b.states.iter_mut().flat_map(|s| s.team.iter_mut()) {
                    m.moves.truncate(1);
                    m.hp = m.hp / 3 + 1;
                }
                prep(&mut b);
            }
            for me in 0..2 {
                let run = |prune| {
                    let c = SearchConfig {
                        max_depth: depth,
                        common_rng: true,
                        fv_w: 0.5,
                        prune,
                        ..SearchConfig::default()
                    };
                    let mut o = b.clone();
                    let r = iterative_deepening(&mut o, me, &c).unwrap();
                    (bits(&r.scores), r.fv_delta, o.reseed_count, r.nodes)
                };
                let (full, fast) = (run(false), run(true));
                assert_eq!(full.0, fast.0, "seed={seed} me={me}");
                assert_eq!((full.1, full.2), (fast.1, fast.2));
                assert!(fast.3 < full.3, "{} {}", fast.3, full.3);
            }
        }
    }

    /// 命中 100 未満の技と乱数で倒せるかが変わる技を持つ 3v3。
    fn battle_chance(seed: u32) -> Battle {
        let mut b = battle3(seed);
        for (seat, ms) in [
            (0, ["ストーンエッジ", "げきりん", "かげうち"]),
            (1, ["アイアンテール", "とんぼがえり", "でんじほう"]),
        ] {
            let a = b.active(seat).unwrap();
            for (i, m) in ms.iter().enumerate() {
                b.mon_mut(a).moves[i] = fj_core::MoveSlot::new(Move::from_name(m).unwrap());
            }
            let m = b.mon_mut(a);
            m.hp = (m.max_hp() as u32 * (25 + 9 * (seed % 7)) / 100) as u16;
        }
        prep(&mut b);
        b
    }

    /// 確率分岐: 枝刈りの有無で根の scores・行列・reseed_count・Φ の増分が一致し、逐次 = 並列。
    fn check_chance_prune(seed: u32, (depth, fv_w, k): (u8, f64, f64)) {
        let (mut full, mut cut) = (0, 0);
        let mut b = battle_chance(seed);
        // 速さのため控えを 1 匹にする
        for s in &mut b.states {
            s.team[2].hp = 0;
        }
        prep(&mut b);
        let off = SearchConfig {
            max_depth: depth,
            collect_matrix: true,
            fv_w,
            chance: Some(ChanceExpect { k, center: 0.3 }),
            ..cfg(
                Threads::Sequential,
                if depth == 3 {
                    InterruptMode::Fallback
                } else {
                    InterruptMode::Nested
                },
                Aggregate::Minimax,
            )
        };
        let on = SearchConfig {
            prune: true,
            ..off.clone()
        };
        let (mut x, mut y) = (b.clone(), b.clone());
        let r0 = iterative_deepening(&mut x, 0, &off).unwrap();
        let r1 = iterative_deepening(&mut y, 0, &on).unwrap();
        assert_eq!(bits(&r0.scores), bits(&r1.scores), "seed={seed} d={depth}");
        assert_eq!(r0.matrix, r1.matrix);
        assert_eq!(r0.fv_delta, r1.fv_delta);
        assert_eq!(x.reseed_count, y.reseed_count);
        full += r0.nodes;
        cut += r1.nodes;
        let par = SearchConfig {
            threads: Threads::Rayon(2),
            ..on.clone()
        };
        let r2 = iterative_deepening(&mut b.clone(), 0, &par).unwrap();
        assert_eq!(bits(&r0.scores), bits(&r2.scores));
        assert_eq!(r0.fv_delta, r2.fv_delta);
        let none = SearchConfig {
            chance: None,
            ..on.clone()
        };
        let r3 = iterative_deepening(&mut b.clone(), 0, &none).unwrap();
        assert_ne!(bits(&r0.scores), bits(&r3.scores));
        // 行列なし (応手ごとの打ち切りあり) と、根の枝刈り (最善の手は正確、他は上界)
        for root_adj in [None, Some(vec![])] {
            let exact = root_adj.is_none();
            let c = SearchConfig {
                collect_matrix: false,
                root_adj,
                ..on.clone()
            };
            let r = iterative_deepening(&mut b.clone(), 0, &c).unwrap();
            let top = r0
                .scores
                .0
                .iter()
                .fold(f64::NEG_INFINITY, |a, x| a.max(x.1));
            for (&(_, s), &(_, t)) in r0.scores.0.iter().zip(&r.scores.0) {
                if exact || s == top {
                    assert_eq!(s.to_bits(), t.to_bits());
                } else {
                    assert!(t >= s && t < top, "{s} {t} {top}");
                }
            }
        }
        assert!(cut < full, "{cut} {full}");
    }

    #[test]
    fn chance_prune_is_exact() {
        check_chance_prune(1, (2, 0.5, 1.5));
    }

    #[test]
    fn chance_prune_is_exact_steep() {
        check_chance_prune(2, (2, 0.0, 4.0));
    }

    #[test]
    fn chance_prune_is_exact_depth3() {
        check_chance_prune(1, (3, 0.0, 1.5));
    }

    /// 期待値の窓: 途中で打ち切った値は、全部読んだ値と窓の同じ側にある。
    #[test]
    fn expect_window_is_sound() {
        let c = ChanceExpect {
            k: 1.5,
            center: 0.5,
        };
        let vs = [f64::NEG_INFINITY, -2.0, 0.1, 0.5, 1.7, f64::INFINITY];
        let ws = [0.6, 0.3, 0.1];
        let eval = |v: [f64; 3], win: (f64, f64)| {
            let mut e = Expect::new(c, win);
            for (w, v) in ws.into_iter().zip(v) {
                let cw = if win == FULL { FULL } else { e.child_window(w) };
                // 子は窓の外なら窓の端の値だけを返す
                let v = if v <= cw.0 { cw.0 } else { v.min(cw.1) };
                if let Some(b) = e.add(w, v, cw) {
                    return b;
                }
            }
            e.value()
        };
        for a in vs {
            for b in vs {
                for d in vs {
                    let t = eval([a, b, d], FULL);
                    assert_eq!(
                        t == f64::INFINITY,
                        a + b + d == f64::INFINITY && a == b && b == d
                    );
                    for win in [
                        (-1.0, 0.4),
                        (0.4, 2.0),
                        (f64::NEG_INFINITY, 1.0),
                        (1.0, f64::INFINITY),
                    ] {
                        let r = eval([a, b, d], win);
                        if t <= win.0 {
                            assert!(t <= r && r <= win.0, "{t} {r} {win:?}");
                        } else if t >= win.1 {
                            assert!(win.1 <= r && r <= t, "{t} {r} {win:?}");
                        } else {
                            assert_eq!(t.to_bits(), r.to_bits());
                        }
                    }
                }
            }
        }
    }

    /// 根の枝刈り: `score + 加点` が最大の手 (同点を含む) の score は一致、他の手は上界で最大を超えない。
    #[test]
    fn root_prune_keeps_the_best() {
        for seed in 1..=8 {
            let b = if seed % 2 == 0 {
                low_hp(battle3(seed))
            } else {
                battle3(seed)
            };
            let adj = vec![
                (
                    Command::Move(0),
                    if seed % 3 == 0 {
                        f64::NEG_INFINITY
                    } else {
                        0.15
                    },
                ),
                (Command::Switch(1), -3.0),
            ];
            let base = SearchConfig {
                fv_w: 0.5,
                ..cfg(
                    Threads::Sequential,
                    InterruptMode::Nested,
                    Aggregate::Minimax,
                )
            };
            let run = |c: SearchConfig| iterative_deepening(&mut b.clone(), 0, &c).unwrap();
            let r0 = run(base.clone());
            let r1 = run(SearchConfig {
                prune: true,
                ..base.clone()
            });
            let r2 = run(SearchConfig {
                prune: true,
                root_adj: Some(adj.clone()),
                ..base
            });
            assert_eq!(bits(&r0.scores), bits(&r1.scores));
            assert_eq!(r0.fv_delta, r2.fv_delta);
            assert!(r2.nodes < r1.nodes && r1.nodes < r0.nodes);
            let a = |c: Command| adj.iter().find(|x| x.0 == c).map_or(0.0, |x| x.1);
            let top = r0
                .scores
                .0
                .iter()
                .map(|&(c, s)| s + a(c))
                .fold(f64::NEG_INFINITY, f64::max);
            for (&(c, s), &(_, t)) in r0.scores.0.iter().zip(&r2.scores.0) {
                if s + a(c) == top {
                    assert_eq!(s.to_bits(), t.to_bits());
                } else {
                    assert!(t >= s && t + a(c) < top, "{c:?} {s} {t} {top}");
                }
            }
        }
    }

    /// 学習した価値関数の葉でも枝刈りは根の scores・行列を変えない。`vf_w = 0` なら重みがあっても従来とビット一致。
    #[test]
    fn prune_is_exact_with_value_net() {
        let n = value_net::N_SIDE;
        let mut s = format!("fjvf 1 {n} 2.0 2 4 1");
        s += &" 1.0".repeat(n);
        for i in 0..(2 * n * 4 + 4 + 4 + 1) {
            s += &format!(" {}", ((i * 7919 % 1009) as f32 - 504.0) / 1000.0);
        }
        let net = Arc::new(value_net::ValueNet::parse(&s).unwrap());
        for seed in 1..=4 {
            let b = if seed % 2 == 0 {
                low_hp(battle3(seed))
            } else {
                battle3(seed)
            };
            let mk = |vf_w, prune| SearchConfig {
                max_depth: 2,
                collect_matrix: true,
                fv_w: 0.5,
                vf_w,
                vf: Some(net.clone()),
                prune,
                ..cfg(
                    Threads::Sequential,
                    InterruptMode::Nested,
                    Aggregate::Minimax,
                )
            };
            let run = |c: SearchConfig| iterative_deepening(&mut b.clone(), 0, &c).unwrap();
            let (r0, r1) = (run(mk(1.0, false)), run(mk(1.0, true)));
            assert_eq!(bits(&r0.scores), bits(&r1.scores), "seed={seed}");
            assert_eq!(r0.matrix, r1.matrix);
            assert!(r1.nodes < r0.nodes);
            let base = run(SearchConfig {
                vf: None,
                ..mk(0.0, true)
            });
            assert_eq!(bits(&base.scores), bits(&run(mk(0.0, true)).scores));
            assert_ne!(bits(&base.scores), bits(&r1.scores));
        }
    }

    /// 内部ノードの均衡値: worst_w=1 なら従来の minimax と一致、0 なら根の各値は従来以上 (均衡値 >= maxmin)。
    #[test]
    fn inner_nash_bounds() {
        let b = battle3(4);
        let mk = |inner| SearchConfig {
            inner,
            ..cfg(
                Threads::Sequential,
                InterruptMode::Fallback,
                Aggregate::Minimax,
            )
        };
        let nash = |worst_w| InnerValue::Nash {
            k: 1.0,
            center: 0.0,
            worst_w,
            iters: 200,
        };
        let r = |inner| iterative_deepening(&mut b.clone(), 0, &mk(inner)).unwrap();
        let base = r(InnerValue::MaxMin);
        assert_eq!(bits(&base.scores), bits(&r(nash(1.0)).scores));
        for ((_, x), (_, y)) in base.scores.0.iter().zip(&r(nash(0.0)).scores.0) {
            assert!(*y >= *x - 1e-2, "{x} {y}");
        }
    }

    /// 逐次の分岐順: depth 1 は |my|*|opp| 回 branch。depth 2 は obs の reseed_count が depth 1 の続き。
    #[test]
    fn reseed_sequence_and_node_count() {
        let b = battle3(3);
        let mut obs = b.clone();
        let (nm, no) = (
            obs.clone().available_commands(0).len(),
            obs.clone().available_commands(1).len(),
        );
        let c = cfg(
            Threads::Sequential,
            InterruptMode::Fallback,
            Aggregate::Minimax,
        );
        let ctl = SearchCtl::new(None);
        evaluate_commands(&mut obs, 0, 1, &c, None, &ctl).unwrap();
        assert_eq!(obs.reseed_count as usize, nm * no);
        assert_eq!(ctl.nodes.load(Ordering::Relaxed) as usize, nm * no);
        // 手動で branch して evaluate した値と一致 (py_min fold)
        let mut obs2 = b.clone();
        let my = obs2.available_commands(0);
        let opp = obs2.available_commands(1);
        let ctl2 = SearchCtl::new(None);
        let s = Searcher {
            me: 0,
            max_plies: 1,
            cfg: &c,
            ctl: &ctl2,
            belief: None,
            searching: false,
            nodes: 0,
        };
        s.wire_policies(&mut obs2);
        let mut obs3 = b.clone();
        let r = evaluate_commands(&mut obs3, 0, 1, &c, None, &SearchCtl::new(None)).unwrap();
        for (i, &m) in my.iter().enumerate() {
            let mut worst = f64::INFINITY;
            for &o in opp.iter() {
                let mut sim = obs2.branch();
                c.configure_sim(&mut sim);
                sim.step([m, o]);
                worst = py_min(worst, evaluate(&mut sim, 0, 0.0, 0.0));
            }
            assert_eq!(r.0[i], (m, worst));
        }
    }

    /// branch_nth(k) (親の reseed_count からの相対) の子 = 逐次 branch の k 番目の子 (探索 sim として同じ評価値)。
    #[test]
    fn branch_nth_children_match_branch() {
        let mut b = battle3(4);
        b.advance_reseed(7);
        let mut seq = b.clone();
        for k in 0..6u32 {
            let mut x = seq.branch();
            let mut y = b.branch_nth(k);
            for s in [&mut x, &mut y] {
                s.step([Command::Move(0), Command::Move(1)]);
            }
            assert_eq!(
                evaluate(&mut x, 0, 0.0, 0.0).to_bits(),
                evaluate(&mut y, 0, 0.0, 0.0).to_bits()
            );
            assert_eq!(x.rng.get().state(), y.rng.get().state());
        }
    }

    /// Nested: ターン途中の自分の交代で入れ子探索が走る (Fallback よりノードが多い)。
    #[test]
    fn nested_runs_inner_search() {
        let b = low_hp(battle3(5));
        let f = run(
            &b,
            1,
            &cfg(
                Threads::Sequential,
                InterruptMode::Fallback,
                Aggregate::Minimax,
            ),
        );
        let n = run(
            &b,
            1,
            &cfg(
                Threads::Sequential,
                InterruptMode::Nested,
                Aggregate::Minimax,
            ),
        );
        assert_eq!(f.1, n.1, "外側の reseed 系列は同じ");
        assert!(n.2 > f.2, "nested nodes {} > fallback {}", n.2, f.2);
        // 方策は呼び出し後に戻る
        let mut obs = b.clone();
        evaluate_commands(
            &mut obs,
            0,
            1,
            &cfg(
                Threads::Sequential,
                InterruptMode::Nested,
                Aggregate::Minimax,
            ),
            None,
            &SearchCtl::new(None),
        )
        .unwrap();
        assert!(matches!(obs.policies[0], SwitchPolicy::FirstLegal));
    }

    /// 探索 sim の不正コマンドは Abort::Invalid で伝播 (逐次・並列とも同じ)。
    #[test]
    fn invalid_command_propagates() {
        let mut b = battle3(6);
        b.states[1].required_command_type = Some(CommandType::Switch);
        for th in [Threads::Sequential, Threads::Rayon(3)] {
            let mut obs = b.clone();
            let c = cfg(th, InterruptMode::Fallback, Aggregate::Minimax);
            let ctl = SearchCtl::new(None);
            let e = evaluate_commands(&mut obs, 0, 1, &c, None, &ctl).unwrap_err();
            let Abort::Invalid(ic) = e else {
                panic!("{e:?}")
            };
            assert_eq!(ic.seat, 1);
            assert!(!ic.cmd.is_switch());
        }
    }

    /// 入れ子探索の再開 step (jpoke `_filter_resume_commands`, 2026-12-21)。局面と期待値は jpoke 参照
    /// `tests/search/test_nested_invalid_ref.py`。自分の とんぼがえり の交代フェーズ観測 (相手 required=Move) →
    /// 探索 sim で交代先 (HP 1) が倒れ → 入れ子 obs2 の相手候補 (from_observation 補完の SWITCH) は、以前は
    /// required=Move と不一致の InvalidCommand だったが、再開 step では保留中でない席の交代は捨てられる。
    #[test]
    fn nested_inner_invalid_command() {
        use fj_core::fj_data::Ability;
        use fj_core::MonRef;
        let m = |s: &str, mv: &str| {
            let mut b = PokemonBuild::new(Species::from_name(s).unwrap());
            b.moves = [Move::from_name(mv).unwrap()].into_iter().collect();
            b.ability = Ability::None;
            Pokemon::new(&b)
        };
        let t0 = [
            m("ガブリアス", "とんぼがえり"),
            m("ピカチュウ", "でんこうせっか"),
            m("カビゴン", "のしかかり"),
        ];
        let t1 = [
            m("カビゴン", "のしかかり"),
            m("ピカチュウ", "でんこうせっか"),
            m("ミミッキュ", "じゃれつく"),
        ];
        for (th, im) in [
            (Threads::Sequential, InterruptMode::Nested),
            (Threads::Rayon(2), InterruptMode::Nested),
            (Threads::Sequential, InterruptMode::Fallback),
        ] {
            let mut b = Battle::new(
                [
                    t0.clone().into_iter().collect(),
                    t1.clone().into_iter().collect(),
                ],
                11,
                3,
                BattleOption {
                    open_sheet: true,
                    terastal: false,
                    mega_evolution: true,
                    ..BattleOption::default()
                },
            );
            b.start([&[0, 1, 2], &[0, 1, 2]]);
            for i in 1..3 {
                b.mon_mut(MonRef::new(0, i)).hp = 1;
            }
            type Out = Arc<Mutex<Option<Result<Scores, Abort>>>>;
            let out: Out = Arc::default();
            let o2 = Arc::clone(&out);
            let c = cfg(th, im, Aggregate::Minimax);
            b.policies[0] = SwitchPolicy::External(Arc::new(move |b: &mut Battle, seat: u8| {
                if b.phase == Phase::Switch && o2.lock().unwrap().is_none() {
                    let r = b.with_observation(seat, |obs| {
                        evaluate_commands(obs, seat, 1, &c, None, &SearchCtl::new(None))
                    });
                    *o2.lock().unwrap() = Some(r);
                }
                b.state(seat).last_available[0]
            }));
            b.step_auto();
            let r = out.lock().unwrap().take().expect("交代要求が来ない");
            match im {
                // jpoke と同じ値 (bit 一致)
                InterruptMode::Nested => assert_eq!(
                    bits(&r.unwrap()),
                    vec![
                        (Command::Switch(1), (-1.7617021276595743f64).to_bits()),
                        (Command::Switch(2), (-1.7568665377176014f64).to_bits()),
                    ],
                    "{th:?}"
                ),
                // Fallback では入れ子探索をしない
                InterruptMode::Fallback => assert!(r.is_ok(), "{r:?}"),
            }
        }
    }

    /// 締切超過はその深さを破棄 (Err(Deadline))。iterative_deepening の depth 1 は締切なしで完走。
    #[test]
    fn deadline_discards_depth() {
        let b = battle3(7);
        for th in [Threads::Sequential, Threads::Rayon(2)] {
            let mut obs = b.clone();
            let c = cfg(th, InterruptMode::Nested, Aggregate::Minimax);
            let ctl = SearchCtl::new(Some(Instant::now() - Duration::from_millis(1)));
            assert_eq!(
                evaluate_commands(&mut obs, 0, 2, &c, None, &ctl),
                Err(Abort::Deadline)
            );
            assert_eq!(ctl.aborted(), Some(Abort::Deadline));
        }
        let mut obs = b.clone();
        let c = SearchConfig {
            max_depth: 3,
            time_limit: Some(Duration::from_nanos(1)),
            growth: 0.0,
            ..cfg(
                Threads::Sequential,
                InterruptMode::Nested,
                Aggregate::Minimax,
            )
        };
        let r = iterative_deepening(&mut obs, 0, &c).unwrap();
        assert_eq!(r.depth_done, 1);
        assert_eq!(r.depth_secs.len(), 1);
        let d1 = run(&b, 1, &c).0;
        assert_eq!(bits(&r.scores), bits(&d1));
    }

    /// 反復深化 (締切なし) = depth 1, 2 を同じ obs で順に evaluate_commands。
    #[test]
    fn iterative_deepening_reuses_obs() {
        let b = battle3(8);
        let c = SearchConfig {
            max_depth: 2,
            ..cfg(
                Threads::Sequential,
                InterruptMode::Nested,
                Aggregate::Minimax,
            )
        };
        let mut obs = b.clone();
        let r = iterative_deepening(&mut obs, 0, &c).unwrap();
        let mut obs2 = b.clone();
        let ctl = SearchCtl::new(None);
        evaluate_commands(&mut obs2, 0, 1, &c, None, &ctl).unwrap();
        let d2 = evaluate_commands(&mut obs2, 0, 2, &c, None, &ctl).unwrap();
        assert_eq!(r.depth_done, 2);
        assert_eq!(r.aborted_depth, None);
        assert_eq!(bits(&r.scores), bits(&d2));
        assert_eq!(obs.reseed_count, obs2.reseed_count);
        assert_eq!(r.nodes, ctl.nodes.load(Ordering::Relaxed));
        // 並列 + max_nodes は設定エラー
        let bad = SearchConfig {
            threads: Threads::Rayon(2),
            max_nodes: Some(10),
            ..c.clone()
        };
        assert!(matches!(
            iterative_deepening(&mut b.clone(), 0, &bad),
            Err(SearchError::Config(_))
        ));
    }

    /// best_command (内側): 同点は先勝ち、max_nodes で打ち切り。
    #[test]
    fn best_command_node_limit() {
        let mut b = battle3(9);
        let c = SearchConfig {
            max_nodes: Some(1),
            ..cfg(
                Threads::Sequential,
                InterruptMode::Fallback,
                Aggregate::Minimax,
            )
        };
        let ctl = SearchCtl::new(None);
        let mut s = Searcher {
            me: 0,
            max_plies: 2,
            cfg: &c,
            ctl: &ctl,
            belief: None,
            searching: true,
            nodes: 0,
        };
        // plies < max_plies の内側経路: 1 ノードで打ち切り → 先頭の手のみ評価 (相手 1 手)
        let (cmd, _) = s.best_command(&mut b, 1).unwrap();
        assert_eq!(s.nodes, 1);
        assert_eq!(cmd, Command::Move(0));
    }

    /// probe: 本物の盤面の phase を戻し、depth 1 の結果を返す。
    #[test]
    fn probe_restores_phase() {
        let mut b = battle3(10);
        b.phase = Phase::None;
        let c = SearchConfig {
            max_depth: 1,
            ..SearchConfig::default()
        };
        let r = probe(&mut b, 0, &c).unwrap();
        assert_eq!(b.phase, Phase::None);
        assert_eq!(r.depth_done, 1);
        assert!(!r.scores.0.is_empty());
        assert_eq!(b.reseed_count, 0, "観測側で分岐するので本物は進まない");
    }
}
