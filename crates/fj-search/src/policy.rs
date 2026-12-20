//! bot 方策のネイティブ再実装 (PHASE4_5 §1.3, §1.4, §2.6)。所有: S4-POL。
//!
//! bot = `poke-champ-bot/src/poke_champ_bot/` @ `d5589d2`。乖離は `tests/search/test_bot_parity.py` で検知する。
#![allow(unused_variables, dead_code)] // 実装時に外す

use std::sync::Arc;

use arrayvec::ArrayVec;
use fj_core::fj_data::{Ability, Item, Move, Nature, Species, Type};
use fj_core::{Battle, Command, PokemonBuild, Stat, SwitchPolicy};

use crate::config::SearchConfig;
use crate::search::{Scores, SearchError};

/// bot の Command 種別 (`_best` の kinds, `decision.py:427-456`)。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CmdKind {
    Move = 0,
    Megaevol = 1,
    Terastal = 2,
    Switch = 3,
    Struggle = 4,
    Forced = 5,
}

impl CmdKind {
    pub fn of(c: Command) -> CmdKind {
        match c {
            Command::Move(_) | Command::Gigamax(_) | Command::Zmove(_) => CmdKind::Move,
            Command::Megaevol(_) => CmdKind::Megaevol,
            Command::Terastal(_) => CmdKind::Terastal,
            Command::Switch(_) => CmdKind::Switch,
            Command::Struggle => CmdKind::Struggle,
            Command::Forced => CmdKind::Forced,
        }
    }
}

/// CmdKind の集合 (bit = `CmdKind as u8`)。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct CmdKindMask(pub u8);

impl CmdKindMask {
    /// sim_eval BotPolicyPlayer の kinds `(MOVE, MEGAEVOL, SWITCH, STRUGGLE, FORCED)` (`sim_eval.py:482-503`)。
    pub const BOT: CmdKindMask = CmdKindMask(0b11_1011);
    pub fn contains(self, k: CmdKind) -> bool {
        self.0 & (1 << k as u8) != 0
    }
}

/// bot の TUNABLE のうち後処理で使う定数 (PHASE4_5 §2.2)。席ごとに別値可。
#[derive(Clone, Debug, PartialEq)]
pub struct BotParams {
    /// `SWITCH_OHKO_PENALTY`。
    pub switch_ohko_penalty: f64,
    /// `MEGA_BONUS`。
    pub mega_bonus: f64,
    /// `_ABILITY_IMMUNE` (特性 → 無効タイプ。Python 定数を引数で渡す)。
    pub ability_immune: ArrayVec<(Ability, Type), 16>,
    pub kinds: CmdKindMask,
}

/// 信念の 1 型 (bot `PokemonBuild` の推定型。`nature` は Python 側で "" → まじめ に正規化済み)。
#[derive(Clone, Debug, PartialEq)]
pub struct BeliefBuild {
    pub moves: ArrayVec<Move, 4>,
    /// `Item::None` = 空。
    pub item: Item,
    /// `Ability::None` = 空。
    pub ability: Ability,
    pub nature: Nature,
    /// 部分上書き (dict(b.evs) の挿入順)。空 = 上書きなし。
    pub evs: ArrayVec<(Stat, u8), 6>,
}

/// bot `fill_from_belief` の索引 `by` (`sim_eval.py:389-393`) をそのまま。先頭一致で引く。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Belief {
    pub by_name: Vec<(Species, BeliefBuild)>,
}

impl Belief {
    pub fn get(&self, s: Species) -> Option<&BeliefBuild> {
        self.by_name.iter().find(|(k, _)| *k == s).map(|(_, b)| b)
    }
}

/// 方策の種類 (PHASE4_5 §1.7)。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PolicyKind {
    /// BotPolicyPlayer (`sim_eval.py:482-503`)。
    #[default]
    Bot,
    /// `minimax` 方策 (BotPolicyPlayer bot_policy=False = toplevel `best_command` そのまま)。
    PlainMinimax,
}

/// 診断カウンタ (`top_calls` / `blind_calls`)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PolicyStats {
    pub top_calls: u32,
    pub blind_calls: u32,
}

/// 1 判断のトレース (A/B 比較用, PHASE4_5 §4.4)。
#[derive(Clone, Debug, PartialEq)]
pub struct DecisionTrace {
    pub turn: i32,
    pub seat: u8,
    pub scores: Scores,
    pub cmd: Command,
}

/// PHASE4_5 §2.6。
#[derive(Clone, Debug)]
pub struct BotPolicy {
    /// 自チームの構築 (team 添字順。tiebreak の move_value 用)。
    pub own_builds: Arc<[PokemonBuild]>,
    pub belief: Option<Arc<Belief>>,
    pub params: BotParams,
    /// 既定 `SearchConfig::bot_policy()` (max_depth=1, Fallback, 締切なし)。
    pub search: SearchConfig,
    pub kind: PolicyKind,
}

impl BotPolicy {
    /// トップの判断 (`BotPolicyPlayer.choose_command` `sim_eval.py:482-503`)。`b` は本物の盤面。
    /// 観測は `b.with_observation(seat, ..)` で作る (fallback は観測と共有の decision_rng = 本物を進める)。
    pub fn choose(
        &self,
        b: &mut Battle,
        seat: u8,
        stats: &mut PolicyStats,
        trace: Option<&mut Vec<DecisionTrace>>,
    ) -> Result<Command, SearchError> {
        todo!("S4-POL")
    }

    /// `b.policies[seat]` に置く External 方策 (choose を包む closure)。統計・トレース・エラーは
    /// `sink` に集める (closure は Command しか返せないため。エラー時は合法手の先頭を返し sink に記録)。
    pub fn into_switch_policy(self: Arc<Self>, sink: Arc<PolicySink>) -> SwitchPolicy {
        todo!("S4-POL")
    }
}

/// External closure からの持ち出し (1 戦 1 席ぶん)。
#[derive(Debug, Default)]
pub struct PolicySink {
    pub stats: std::sync::Mutex<PolicyStats>,
    pub trace: Option<std::sync::Mutex<Vec<DecisionTrace>>>,
    pub error: std::sync::Mutex<Option<SearchError>>,
}

/// `TreeSearchPlayer.fallback` のトップ版: `cmds` から `b.decision_rng()` で choice (`tree_search_player.py:99-106`)。
pub fn fallback_shared(b: &mut Battle, cmds: &[Command]) -> Command {
    todo!("S4-POL")
}

/// bot `fill_from_belief` (`party/sim_eval.py:379-430`)。`b` はマスク済み観測。2 回呼んでも同じ。
/// 道具・特性の差し替えは `Battle::replace_item_raw` / `replace_ability_raw`。
pub fn fill_from_belief(b: &mut Battle, op: u8, by: &Belief) {
    todo!("S4-POL")
}

/// bot `_switch_risks` (`decision.py:331-354`)。`sel` 順、(team 添字, 被ダメ率)。
pub fn switch_risks(b: &mut Battle, me: u8, sel: &[u8]) -> ArrayVec<(u8, f64), 6> {
    todo!("S4-POL")
}

/// bot `penalize_risky_switches` (`decision.py:416-424`)。順序保持。
pub fn penalize(scores: &mut Scores, risks: &[(u8, f64)], penalty: f64) {
    todo!("S4-POL")
}

/// bot `_best` (`decision.py:427-456`)。tiebreak は (技スロット, 値)。候補なしは None。
pub fn best(
    scores: &Scores,
    kinds: CmdKindMask,
    tiebreak: &[(u8, f64)],
    mega_bonus: f64,
) -> Option<Command> {
    todo!("S4-POL")
}

/// bot `_tiebreak` (`party/sim_eval.py:471-480`)。active 欠如は空。
pub fn tiebreak(
    b: &Battle,
    me: u8,
    own_builds: &[PokemonBuild],
    params: &BotParams,
) -> ArrayVec<(u8, f64), 4> {
    todo!("S4-POL")
}

/// bot `_move_value` (`decision.py:546-561`)。`tt` = 相手の種族タイプ、`ab` = 公開済み相手特性。
pub fn move_value(
    build: &PokemonBuild,
    slot: u8,
    tt: &[Type],
    pp: u8,
    ab: Option<Ability>,
    ability_immune: &[(Ability, Type)],
) -> f64 {
    todo!("S4-POL")
}
