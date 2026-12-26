//! 探索設定 (PHASE4_5 §2.2)。所有: S4-SRCH (型は契約。フィールド変更は報告)。

use std::sync::Arc;
use std::time::Duration;

use fj_core::{Command, CriticalMode, DamageRoll};

use crate::future_value::FvParams;
use crate::value_net::ValueNet;

/// 相手の手に対する集約 (bot `OPP_WORST_WEIGHT`, `decision.py:150-165, 218-229`)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aggregate {
    /// `OPP_WORST_WEIGHT >= 1` (jpoke `minimax_player.py:19-50`)。
    Minimax,
    /// `blend(vals, w, win_value)` (PHASE4_5 §1.4.4)。
    Blend { w: f64, win_value: f64 },
}

impl Aggregate {
    /// bot の (OPP_WORST_WEIGHT, WIN_VALUE) から (`w >= 1.0` → Minimax)。
    pub fn from_weight(w: f64, win_value: f64) -> Aggregate {
        if w >= 1.0 {
            Aggregate::Minimax
        } else {
            Aggregate::Blend { w, win_value }
        }
    }
}

/// 内部ノード (根以外) の値の決め方。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum InnerValue {
    /// 手ごとの集約 (`Aggregate`) の最大 (jpoke と同じ)。
    #[default]
    MaxMin,
    /// 利得行列の混合均衡の値 (`matrix_game::node_value`)。`k` は評価値→勝率の傾き、
    /// `center` は互角の評価値、`worst_w` は maxmin との混合。
    Nash {
        k: f64,
        center: f64,
        worst_w: f64,
        iters: u32,
    },
}

/// 探索 sim 内で自分の割り込み交代が要求されたときの解決法 (PHASE4_5 §1.2.3, §2.4)。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum InterruptMode {
    /// `TreeSearchPlayer.fallback` (= `SwitchPolicy::FallbackCopy`)。BotPolicyPlayer / offline_eval。
    #[default]
    Fallback,
    /// decision `_ProbePlayer`: 入れ子の完全探索 (`decision.py:171-195` → `tree_search_player.py:234-298`)。
    Nested,
}

/// 探索 sim の BattleOption 上書き (bot `configure_sim`, PHASE4_5 §1.1)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimOverrides {
    pub damage_roll: Option<DamageRoll>,
    /// `Some(x)` なら `opt.accuracy_fix_threshold = x`。
    pub accuracy_fix_threshold: Option<Option<i32>>,
    /// 急所の扱い (None = 盤面の設定のまま)。
    pub critical_mode: Option<CriticalMode>,
    /// `Some(x)` なら `opt.effect_chance_threshold = x`: 確率が x 未満の追加効果は起きない (1.0 = 確実なものだけ残す)。
    pub effect_chance_threshold: Option<Option<f64>>,
    /// 行動判定 (こおり・まひ・こんらん・メロメロ)・確率で発動する特性や持ち物・持続ターン・連続技の回数を、抽選せず
    /// 最も起こりやすい結果にする (`BattleOption::likely_events`)。
    pub likely_events: bool,
}

impl Default for SimOverrides {
    /// bot の configure_sim: `damage_roll=Average`, `accuracy_fix_threshold=1`。
    fn default() -> Self {
        SimOverrides {
            damage_roll: Some(DamageRoll::Average),
            accuracy_fix_threshold: Some(Some(1)),
            critical_mode: None,
            effect_chance_threshold: None,
            likely_events: false,
        }
    }
}

/// 命中と撃破乱数 (倒せる目 / 倒せない目) を木の中で分け、勝率 `1/(1+exp(-k(v-center)))` の尺度で期待値を取る設定。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChanceExpect {
    pub k: f64,
    /// 互角の評価値。
    pub center: f64,
}

/// 並列度 (PHASE4_5 §2.5)。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Threads {
    /// 逐次 (jpoke とビット一致・同一 reseed 系列・同一 nodes)。
    #[default]
    Sequential,
    /// トップの evaluate_commands のみ rayon で並列 (結果は逐次と一致)。n = スレッド数。
    Rayon(usize),
}

/// PHASE4_5 §2.2。
#[derive(Clone, Debug, PartialEq)]
pub struct SearchConfig {
    /// 反復深化の上限 (1..)。bot `ACTION_MAX_DEPTH` (2)。
    pub max_depth: u8,
    /// None = 締切なし (決定的)。depth 1 は常に完走 (`decision.py:171-195`)。
    pub time_limit: Option<Duration>,
    /// 次深さの見積倍率 (bot `DEFAULT_GROWTH` = 100)。
    pub growth: f64,
    /// jpoke `max_nodes` (evaluate_commands のトップでは無効 = jpoke 同様)。並列時は None 必須。
    pub max_nodes: Option<u64>,
    pub sim: SimOverrides,
    /// 共通乱数: 同じ局面の子 (自分の手 × 相手の手の全部) で同じ乱数を使う (`Battle::branch_common`)。相手の応手の選択が
    /// 「たまたま悪い標本」を拾わない。1 回の探索は 1 標本のままなので、確率は seed の違う盤面を複数読んで平均して表す。
    pub common_rng: bool,
    pub aggregate: Aggregate,
    /// bot `EVAL_BOOST_W`。
    pub boost_w: f64,
    /// bot `EVAL_STATUS_W`。
    pub status_w: f64,
    pub interrupt: InterruptMode,
    pub threads: Threads,
    /// bot `FV_W` (状態ベースの将来価値 Φ の重み。0 = 無効 = 従来と同じ結果)。
    pub fv_w: f64,
    /// bot `FV_*` (FV_W 以外の 12 個)。`fv_w == 0` なら使わない。
    pub fv: FvParams,
    /// 内部ノードの値。`MaxMin` 以外では `aggregate` は根の `scores` にだけ効く。
    pub inner: InnerValue,
    /// 根の利得行列を `ProbeResult::matrix` に残す (scores は変わらない)。
    pub collect_matrix: bool,
    /// 内部ノードと入れ子探索の αβ 枝刈り。根の scores・行列は枝刈りなしとビット一致 (nodes だけ減る)。
    /// `InnerValue::MaxMin` + `Aggregate::Minimax` + `max_nodes` なしのときだけ効く。
    pub prune: bool,
    /// Some なら根でも枝刈りする (深さ 2 以上・逐次・行列なしのとき)。手ごとの `scores` への加点 (無い手は 0、`-inf` = 選ばれない手)。
    /// `score + 加点` が最大の手 (同点を含む) の score は枝刈りなしとビット一致。それ以外の手の score は上界。
    pub root_adj: Option<Vec<(Command, f64)>>,
    /// 根で読む自分の手 (None = 全部)。選べない手は無視する。読んだ手の score・行列の行は、全部読んだときとビット一致
    /// (子の乱数は全部の手の中での番号で決める)。深さ 1 から効く。
    pub root_commands: Option<Vec<Command>>,
    /// Some なら確率の分かれ目を期待値で読む (`search::Expect`)。分かれ目の無い step は None のときとビット一致。
    pub chance: Option<ChanceExpect>,
    /// bot `VF_W`: 学習した価値関数の混合比 (葉 = (1-w)*従来 + w*学習。0 = 無効 = 従来とビット一致)。
    pub vf_w: f64,
    /// 学習した価値関数 (`vf_w != 0` のとき必須。無ければ従来の評価)。
    pub vf: Option<Arc<ValueNet>>,
}

impl Default for SearchConfig {
    /// decision `_probe` の既定 (max_depth=2, time_limit なし, growth=100, minimax, Nested, 逐次)。
    fn default() -> Self {
        SearchConfig {
            max_depth: 2,
            time_limit: None,
            growth: 100.0,
            max_nodes: None,
            sim: SimOverrides::default(),
            common_rng: false,
            aggregate: Aggregate::Minimax,
            boost_w: 0.0,
            status_w: 0.0,
            interrupt: InterruptMode::Nested,
            threads: Threads::Sequential,
            fv_w: 0.0,
            fv: FvParams::default(),
            inner: InnerValue::MaxMin,
            collect_matrix: false,
            prune: false,
            root_adj: None,
            root_commands: None,
            chance: None,
            vf_w: 0.0,
            vf: None,
        }
    }
}

impl SearchConfig {
    /// sim_eval の BotPolicyPlayer 用 (max_depth=1, 締切なし, Fallback, 逐次)。
    pub fn bot_policy() -> SearchConfig {
        SearchConfig {
            max_depth: 1,
            interrupt: InterruptMode::Fallback,
            ..SearchConfig::default()
        }
    }

    /// 学習した価値関数を葉で使うか。
    #[inline]
    pub fn use_vf(&self) -> bool {
        self.vf_w != 0.0 && self.vf.is_some()
    }

    /// 探索 sim に上書きを適用する (bot `configure_sim`)。
    pub fn configure_sim(&self, sim: &mut fj_core::Battle) {
        if let Some(r) = self.sim.damage_roll {
            sim.opt.damage_roll = r;
        }
        if let Some(t) = self.sim.accuracy_fix_threshold {
            sim.opt.accuracy_fix_threshold = t;
        }
        if let Some(m) = self.sim.critical_mode {
            sim.opt.critical_mode = m;
        }
        if let Some(t) = self.sim.effect_chance_threshold {
            sim.opt.effect_chance_threshold = t;
        }
        if self.sim.likely_events {
            sim.opt.likely_events = true;
        }
    }
}
