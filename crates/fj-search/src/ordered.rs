//! 共通乱数の αβ 探索を速くする部分。値も選ぶ手も、枝刈りなし・並べ替えなしの探索と同じになる。
//!
//! 共通乱数 (`cfg.common_rng`) では、子の盤面は親の盤面と手だけで決まる (`Battle::common_key`)。これを使って
//! - 同じ盤面・同じ残り手数の値 (または上界・下界) を使い回す。
//! - 前の深さや、同じ対面で効いた手から先に読む。
//! - 2 番目以降の手は、今の最善を超えるかだけを幅の無い窓で確かめ、超えたときだけ読み直す。
//! - ターン途中の自分の交代 (入れ子探索で選ぶ) は、どの交代先でも値が窓の同じ側に出るなら、入れ子探索をしない。

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

use arrayvec::ArrayVec;
use fj_core::{Battle, CmdList, Command, CommandType, Phase};

use crate::eval::py_min;
use crate::search::{Abort, RunId, Searcher};

/// 鍵 (`common_key`) は既に混ざっているので、下位の語をそのまま使う。
#[derive(Default)]
struct KeyHash(u64);
impl Hasher for KeyHash {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &x in bytes {
            self.0 = self.0.rotate_left(8) ^ x as u64;
        }
    }
    fn write_u128(&mut self, x: u128) {
        self.0 = x as u64;
    }
}
type KeyMap<T> = HashMap<u128, T, BuildHasherDefault<KeyHash>>;

/// 覚えておく手の数の上限 (これより多い手は並べ替えの手がかりが無いだけ)。
const MAX_ROWS: usize = 12;
/// 覚えておく局面の数の上限 (超えたら全部捨てる)。
const MAX_NODES: usize = 1 << 17;

/// 1 つの (残り手数, 根の深さ) での値の範囲 `[lo, hi]` (正確な値なら同じ)。
#[derive(Clone, Copy)]
struct Bound {
    tag: (u8, u8),
    lo: f64,
    hi: f64,
}

/// 覚えた局面。
#[derive(Clone, Copy)]
struct Node {
    bounds: [Bound; 3],
    /// 自分の手ごとの、最後に読んだときの値 (枝刈りした手は上界) と、最小だった応手。並べ替えにだけ使う。
    rows: [f32; MAX_ROWS],
    reply: [u8; MAX_ROWS],
    n_rows: u8,
}

const NO_BOUND: Bound = Bound {
    tag: (0, 0),
    lo: f64::NEG_INFINITY,
    hi: f64::INFINITY,
};
const EMPTY: Node = Node {
    bounds: [NO_BOUND; 3],
    rows: [f32::NEG_INFINITY; MAX_ROWS],
    reply: [u8::MAX; MAX_ROWS],
    n_rows: 0,
};

/// 対面 (場の個体の添字の組) ごとの、最近効いた手 (新しい順)。
type Recent = [u8; N_RECENT];
const N_RECENT: usize = 4;
const N_FACE: usize = 36;
const N_CMD: usize = 24;

/// 1 回の探索 (`SearchCtl::run`) の間、スレッドごとに覚えておくもの。
struct Memo {
    run: RunId,
    nodes: KeyMap<Node>,
    /// ターン途中の交代で選んだ手。
    choice: KeyMap<Command>,
    /// 根の手ごとの、応手の値 (opp 順)。
    root: Vec<(Command, ArrayVec<f64, 24>)>,
    best: [Recent; N_FACE],
    reply: Box<[[Recent; N_CMD]; N_FACE]>,
}

thread_local! {
    static MEMO: RefCell<Option<Memo>> = const { RefCell::new(None) };
    /// Some なら、ターン途中の自分の交代を入れ子探索せずに決める。
    static FORCE: Cell<Option<Force>> = const { Cell::new(None) };
}

/// 探索の前に呼ぶ (前の探索が panic で抜けたときの残りを消す)。
pub(crate) fn reset() {
    FORCE.set(None);
}

fn memo<R>(run: RunId, f: impl FnOnce(&mut Memo) -> R) -> R {
    MEMO.with_borrow_mut(|m| {
        let m = m.get_or_insert_with(|| Memo {
            run,
            nodes: KeyMap::default(),
            choice: KeyMap::default(),
            root: Vec::new(),
            best: [[u8::MAX; N_RECENT]; N_FACE],
            reply: Box::new([[[u8::MAX; N_RECENT]; N_CMD]; N_FACE]),
        });
        if m.run != run {
            m.run = run;
            m.nodes.clear();
            m.choice.clear();
            m.root.clear();
            m.best = [[u8::MAX; N_RECENT]; N_FACE];
            *m.reply = [[[u8::MAX; N_RECENT]; N_CMD]; N_FACE];
        }
        f(m)
    })
}

/// 手の番号 (`N_CMD` 未満)。
fn code(c: Command) -> u8 {
    let n = match c {
        Command::Struggle => 0,
        Command::Forced => 1,
        Command::Move(i) => 2 + i,
        Command::Megaevol(i) => 6 + i,
        Command::Terastal(i) => 10 + i,
        Command::Switch(i) => 14 + i,
        _ => 20,
    };
    n.min(N_CMD as u8 - 1)
}

fn push(r: &mut Recent, c: u8) {
    let at = r.iter().position(|&x| x == c).unwrap_or(N_RECENT - 1);
    r[..=at].rotate_right(1);
    r[0] = c;
}

/// 交代先を外から決めるための記録。
#[derive(Clone, Copy, Default)]
struct Force {
    /// 選ぶ番号 (選べる手の中)。
    pick: u8,
    /// 選べる手が 2 つ以上あった最初の問い合わせの、手の数 (0 = 無かった)。
    n: u8,
    /// 2 つ以上あった問い合わせが 2 回以上あった (この方法では扱わない)。
    again: bool,
}

/// `NestedCtx::choose` の入口: 外から決めているならその手を返す。
pub(crate) fn forced_choice(options: &[Command]) -> Option<Command> {
    let mut f = FORCE.get()?;
    if options.len() < 2 {
        return options.first().copied();
    }
    if f.n > 0 {
        f.again = true;
        FORCE.set(Some(f));
        return Some(options[0]);
    }
    f.n = options.len() as u8;
    FORCE.set(Some(f));
    Some(options[(f.pick as usize).min(options.len() - 1)])
}

/// 入れ子探索の結果を使い回す。`key` は問い合わせた盤面。
pub(crate) fn known_choice(run: RunId, key: u128) -> Option<Command> {
    memo(run, |m| m.choice.get(&key).copied())
}

pub(crate) fn record_choice(run: RunId, key: u128, c: Command) {
    memo(run, |m| m.choice.insert(key, c));
}

/// 応手まで読んだ値。
enum Val {
    /// 窓の規約どおりの値。
    Known(f64),
    /// 交代先の選び方で変わる値の下界。
    AtLeast(f64),
}

/// 読む前の内部ノード。
struct Opened {
    key: u128,
    lists: Option<(CmdList, CmdList)>,
}

impl Searcher<'_> {
    /// この探索が使えるか。
    pub(crate) fn ordered(&self) -> bool {
        self.cfg.common_rng && self.cfg.chance.is_none() && self.can_prune()
    }

    /// 根の手 1 つの値 (応手の最小。正確)。
    pub(crate) fn root_row(
        &mut self,
        b: &mut Battle,
        m: Command,
        opp: &[Command],
        plies: u8,
    ) -> Result<f64, Abort> {
        let hint = memo(self.ctl.run, |x| {
            let i = x.root.iter().position(|r| r.0 == m)?;
            Some(x.root.swap_remove(i).1)
        });
        let mut order: ArrayVec<u8, 24> = (0..opp.len() as u8).collect();
        if let Some(h) = hint.filter(|h| h.len() == opp.len()) {
            order.sort_by(|&x, &y| h[x as usize].total_cmp(&h[y as usize]));
        }
        let mut vals: ArrayVec<f64, 24> = opp.iter().map(|_| f64::INFINITY).collect();
        let full = (f64::NEG_INFINITY, f64::INFINITY);
        let (v, _) = self.row(b, m, opp, &order, plies, full, Some(&mut vals))?;
        self.record_root(m, vals);
        b.advance_reseed(opp.len() as u32);
        Ok(v)
    }

    /// 根の手 1 つの、応手ごとの値を次の深さの並べ替え用に残す。
    pub(crate) fn record_root(&self, m: Command, vals: ArrayVec<f64, 24>) {
        memo(self.ctl.run, |x| {
            x.root.retain(|r| r.0 != m);
            x.root.push((m, vals));
        });
    }

    /// 内部ノードの値 (`best_command_in` の plies < max_plies の場合)。
    pub(crate) fn inner(
        &mut self,
        b: &mut Battle,
        plies: u8,
        window: (f64, f64),
    ) -> Result<f64, Abort> {
        let mut n = Opened {
            key: b.common_key(),
            lists: None,
        };
        self.inner_opened(b, &mut n, plies, window)
    }

    fn inner_opened(
        &mut self,
        b: &mut Battle,
        n: &mut Opened,
        plies: u8,
        (alpha, beta): (f64, f64),
    ) -> Result<f64, Abort> {
        let tag = (plies, self.max_plies);
        let run = self.ctl.run;
        let node = memo(run, |m| m.nodes.get(&n.key).copied());
        if let Some(x) = node.and_then(|x| x.bounds.into_iter().find(|x| x.tag == tag)) {
            if x.lo == x.hi || x.lo >= beta {
                return Ok(x.lo);
            }
            if x.hi <= alpha {
                return Ok(x.hi);
            }
        }
        let (my, opp) = match &n.lists {
            Some(l) => l.clone(),
            None => {
                let l = self.inner_commands(b);
                n.lists = Some(l.clone());
                l
            }
        };
        if my.is_empty() || opp.is_empty() {
            return Ok(self.leaf_eval(b));
        }
        let mut node = node.unwrap_or(EMPTY);
        let v = self
            .best_ordered(b, &my, &opp, plies, (alpha, beta), &mut node, false)?
            .1;
        let slot = node
            .bounds
            .iter()
            .position(|x| x.tag == tag)
            .unwrap_or_else(|| {
                // 一番浅いものを捨てる
                let i = (0..3).min_by_key(|&i| node.bounds[i].tag).unwrap();
                node.bounds[i] = Bound { tag, ..NO_BOUND };
                i
            });
        let x = &mut node.bounds[slot];
        if v < beta {
            x.hi = x.hi.min(v);
        }
        if v > alpha {
            x.lo = x.lo.max(v);
        }
        self.store(n.key, node);
        Ok(v)
    }

    fn store(&self, key: u128, node: Node) {
        memo(self.ctl.run, |m| {
            if m.nodes.len() >= MAX_NODES {
                m.nodes.clear();
            }
            m.nodes.insert(key, node);
        });
    }

    /// 内部ノードの両者の手 (`best_command_in` と同じ副作用)。
    pub(crate) fn inner_commands(&mut self, b: &mut Battle) -> (CmdList, CmdList) {
        let (me, op) = (self.me, 1 - self.me);
        let old = b.phase;
        b.phase = Phase::Action;
        let my = b.available_commands(me);
        let opp = b.available_commands(op);
        b.state_mut(me).required_command_type = Some(CommandType::Any);
        b.state_mut(op).required_command_type = Some(CommandType::Any);
        b.phase = old;
        (my, opp)
    }

    /// 入れ子探索の根: 最大の手 (同点は先の手) とその値。
    pub(crate) fn best_top(
        &mut self,
        b: &mut Battle,
        my: &[Command],
        opp: &[Command],
        plies: u8,
    ) -> Result<(Command, f64), Abort> {
        let key = b.common_key();
        let full = (f64::NEG_INFINITY, f64::INFINITY);
        let mut node = memo(self.ctl.run, |m| m.nodes.get(&key).copied()).unwrap_or(EMPTY);
        let (i, v) = self.best_ordered(b, my, opp, plies, full, &mut node, true)?;
        self.store(key, node);
        b.advance_reseed((my.len() * opp.len()) as u32);
        Ok((my[i], v))
    }

    /// 手の最大 (`Searcher::best_pruned` と同じ約束)。`exact_cmd` なら手も並べ替えなしと同じ (同点は先の手)。
    #[allow(clippy::too_many_arguments)]
    fn best_ordered(
        &mut self,
        b: &Battle,
        my: &[Command],
        opp: &[Command],
        plies: u8,
        (alpha, beta): (f64, f64),
        node: &mut Node,
        exact_cmd: bool,
    ) -> Result<(usize, f64), Abort> {
        let idx = |s: u8| b.state(s).active.unwrap_or(0) as usize;
        let face = (idx(self.me) * 6 + idx(1 - self.me)).min(N_FACE - 1);
        let run = self.ctl.run;
        let hinted = node.n_rows as usize == my.len().min(MAX_ROWS);
        let mut order: ArrayVec<u8, 24> = (0..my.len() as u8).collect();
        if hinted {
            let key = |i: u8| node.rows.get(i as usize).map_or(f32::NEG_INFINITY, |&x| x);
            order.sort_by(|&x, &y| key(y).total_cmp(&key(x)));
        } else {
            let r = memo(run, |m| m.best[face]);
            order.sort_by_key(|&i| {
                r.iter()
                    .position(|&c| c == code(my[i as usize]))
                    .unwrap_or(N_RECENT)
            });
        }
        let mut rows = node.rows;
        if !hinted {
            rows = EMPTY.rows;
            node.reply = EMPTY.reply;
        }
        let mut best = (0usize, f64::NEG_INFINITY);
        for (t, &i) in order.iter().enumerate() {
            let i = i as usize;
            // これを超えない手は選ばれない (先の手なら同点でも選ばれる)
            let floor = if exact_cmd && i < best.0 {
                best.1.next_down()
            } else {
                best.1
            };
            let need = floor.max(alpha);
            let hint = node.reply.get(i).copied().unwrap_or(u8::MAX);
            let recent = memo(run, |m| m.reply[face][code(my[i]) as usize]);
            let mut replies: ArrayVec<u8, 24> = (0..opp.len() as u8).collect();
            replies.sort_by_key(|&j| {
                if j == hint {
                    return 0;
                }
                let c = code(opp[j as usize]);
                recent
                    .iter()
                    .position(|&x| x == c)
                    .map_or(N_RECENT + 1, |p| p + 1)
            });
            let mut r = None;
            if t > 0 && plies > 1 && need.next_up() < beta {
                let null = (need, need.next_up());
                let x = self.row(b, my[i], opp, &replies, plies, null, None)?;
                if x.0 <= need {
                    r = Some(x);
                }
            }
            let (v, j) = match r {
                Some(x) => x,
                None => self.row(b, my[i], opp, &replies, plies, (need, beta), None)?,
            };
            if i < MAX_ROWS {
                rows[i] = v as f32;
                node.reply[i] = j;
            }
            if v <= need {
                let c = code(opp[j as usize]);
                memo(run, |m| push(&mut m.reply[face][code(my[i]) as usize], c));
            }
            if v > best.1 || exact_cmd && v == best.1 && i < best.0 {
                best = (i, v);
                if v >= beta {
                    break;
                }
            }
        }
        if best.1 > alpha {
            let c = code(my[best.0]);
            memo(run, |m| push(&mut m.best[face], c));
        }
        node.rows = rows;
        node.n_rows = my.len().min(MAX_ROWS) as u8;
        Ok(best)
    }

    /// 手 `m` の値 (応手の最小) と、最小の応手。値の約束は窓 `(need, beta)` について `step_and_eval_in` と同じ。
    #[allow(clippy::too_many_arguments)]
    fn row(
        &mut self,
        b: &Battle,
        m: Command,
        opp: &[Command],
        order: &[u8],
        plies: u8,
        (need, beta): (f64, f64),
        mut vals: Option<&mut ArrayVec<f64, 24>>,
    ) -> Result<(f64, u8), Abort> {
        let mut worst = (f64::INFINITY, order[0]);
        // 交代先しだいの応手は、ほかの応手で決まらなかったときだけ詰める
        let mut later: ArrayVec<(u8, f64), 24> = ArrayVec::new();
        for (t, &j) in order.iter().enumerate() {
            self.ctl.check_deadline()?;
            let hi = worst.0.min(beta);
            let v = match self.reply(b, m, opp[j as usize], plies, (need, hi), t > 0, true)? {
                Val::Known(v) => v,
                Val::AtLeast(lo) => {
                    later.push((j, lo));
                    continue;
                }
            };
            if let Some(x) = vals.as_deref_mut() {
                x[j as usize] = v;
            }
            if v < worst.0 {
                worst = (py_min(worst.0, v), j);
            }
            if worst.0 <= need {
                return Ok(worst);
            }
        }
        for (j, lo) in later {
            let hi = worst.0.min(beta);
            let v = if lo >= hi {
                lo
            } else {
                match self.reply(b, m, opp[j as usize], plies, (need, hi), true, false)? {
                    Val::Known(v) => v,
                    Val::AtLeast(_) => unreachable!(),
                }
            };
            if let Some(x) = vals.as_deref_mut() {
                x[j as usize] = v;
            }
            if v < worst.0 {
                worst = (v, j);
            }
            if worst.0 <= need {
                break;
            }
        }
        Ok(worst)
    }

    /// 応手 1 つ: 1 ターン進めて読む。`scout` なら先に「`hi` 以上か」だけを確かめる。`defer` なら、葉の 1 手前で
    /// 交代先しだいになる値は `Val::AtLeast` で返す。
    #[allow(clippy::too_many_arguments)]
    fn reply(
        &mut self,
        b: &Battle,
        m: Command,
        o: Command,
        plies: u8,
        window: (f64, f64),
        scout: bool,
        defer: bool,
    ) -> Result<Val, Abort> {
        let (lo, hi) = window;
        let mut sim = b.branch_common();
        let Some(n) = self.step_forced(&mut sim, m, o, 0) else {
            let mut sim = b.branch_common();
            self.step(&mut sim, m, o)?;
            return Ok(Val::Known(self.after(&mut sim, plies, window, scout)?));
        };
        let first = self.after(&mut sim, plies, window, scout)?;
        if n == 0 {
            return Ok(Val::Known(first));
        }
        let mut known: ArrayVec<f64, 6> = ArrayVec::new();
        known.push(first);
        let leaf = defer && plies <= 1;
        let mut decided = leaf || first <= lo || first >= hi;
        for k in 1..n {
            if !decided {
                break;
            }
            let mut sim = b.branch_common();
            if self.step_forced(&mut sim, m, o, k) != Some(n) || known.is_full() {
                decided = false;
                break;
            }
            let v = self.after(&mut sim, plies, window, scout)?;
            known.push(v);
            decided = leaf || (first <= lo && v <= lo) || (first >= hi && v >= hi);
        }
        if decided {
            let min = known.iter().copied().fold(f64::INFINITY, f64::min);
            let max = known.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            if max <= lo || min == max {
                return Ok(Val::Known(max));
            }
            if min >= hi {
                return Ok(Val::Known(min));
            }
            return Ok(Val::AtLeast(min));
        }
        // 交代先で値が変わるので、入れ子探索で選ぶ
        let mut sim = b.branch_common();
        self.step(&mut sim, m, o)?;
        Ok(Val::Known(self.after(&mut sim, plies, window, scout)?))
    }

    /// 自分のターン途中の交代先を `pick` 番目に決めて 1 ターン進める。戻り値は選べた数 (0 = 選ぶところが無かった)。
    /// この方法で扱えなければ None。
    fn step_forced(&mut self, sim: &mut Battle, m: Command, o: Command, pick: u8) -> Option<u8> {
        FORCE.set(Some(Force {
            pick,
            ..Force::default()
        }));
        let r = self.step(sim, m, o);
        let f = FORCE.take().unwrap_or_default();
        (r.is_ok() && !f.again).then_some(f.n)
    }

    /// 進めた後の盤面の値 (`evaluate_node`)。
    fn after(
        &mut self,
        sim: &mut Battle,
        plies: u8,
        (lo, hi): (f64, f64),
        scout: bool,
    ) -> Result<f64, Abort> {
        if sim.judge_winner().is_some() || plies <= 1 {
            return Ok(self.leaf_eval(sim));
        }
        let mut n = Opened {
            key: sim.common_key(),
            lists: None,
        };
        if scout && hi.next_down() > lo {
            let v = self.inner_opened(sim, &mut n, plies - 1, (hi.next_down(), hi))?;
            if v >= hi {
                return Ok(v);
            }
        }
        self.inner_opened(sim, &mut n, plies - 1, (lo, hi))
    }
}
