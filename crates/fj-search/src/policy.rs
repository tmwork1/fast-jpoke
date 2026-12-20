//! bot 方策のネイティブ再実装 (PHASE4_5 §1.3, §1.4, §2.6)。所有: S4-POL。
//!
//! bot = `poke-champ-bot/src/poke_champ_bot/` @ `d5589d2` (`8caf032` でも該当部分は同一)。
//! 乖離は `tests/search/test_bot_parity.py` (参照実装 `tests/search/ref_bot.py`) で検知する。
//! bot の現挙動 (F1-F3, PHASE4_5 §1.6) はそのまま再現する。

use std::sync::{Arc, Mutex};

use arrayvec::ArrayVec;
use fj_core::fj_data::{self, Ability, Item, Move, MoveCategory, Nature, Species, Type};
use fj_core::{
    AbilityState, Battle, Command, HpPolicy, ItemState, MonRef, MoveSlot, Phase, PokemonBuild,
    Stat, SwitchPolicy,
};

use crate::config::{InterruptMode, SearchConfig};
use crate::search::{evaluate_commands, Abort, Scores, SearchCtl, SearchError, Searcher};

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
    /// 粗い分類 (GIGAMAX/ZMOVE は Move 扱い)。bot の `cmd.name.partition("_")[0]` と厳密に
    /// 合わせる必要がある `best` では `bot_kind` (GIGAMAX/ZMOVE はどの種別にも入らない) を使う。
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

/// `cmd.name.partition("_")[0]` を CmdKind で (GIGAMAX/ZMOVE は bot の kinds に現れない名前 → None)。
fn bot_kind(c: Command) -> Option<CmdKind> {
    match c {
        Command::Gigamax(_) | Command::Zmove(_) => None,
        c => Some(CmdKind::of(c)),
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

impl Default for BotParams {
    /// bot `d5589d2` の既定値 (`decision.py:51-52`, `_ABILITY_IMMUNE` `decision.py:541-543`)。
    fn default() -> Self {
        use Ability as A;
        use Type as T;
        BotParams {
            switch_ohko_penalty: 3.0,
            mega_bonus: 0.15,
            ability_immune: [
                (A::Levitate, T::Ground),
                (A::FlashFire, T::Fire),
                (A::WaterAbsorb, T::Water),
                (A::DrySkin, T::Water),
                (A::LightningRod, T::Electric),
                (A::VoltAbsorb, T::Electric),
                (A::MotorDrive, T::Electric),
                (A::SapSipper, T::Grass),
                (A::StormDrain, T::Water),
            ]
            .into_iter()
            .collect(),
            kinds: CmdKindMask::BOT,
        }
    }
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
///
/// `scores` は `_best` に渡した値 (Bot: 行動フェーズなら penalize 後。PlainMinimax: score_commands の値)。
/// fallback (相手候補なし・候補なし) の判断は空。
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
    /// `max_depth` を `max_plies` として 1 回の `evaluate_commands` に使う (BotPolicyPlayer は max_plies=1)。
    pub search: SearchConfig,
    pub kind: PolicyKind,
}

fn abort_err(a: Abort) -> SearchError {
    match a {
        Abort::Invalid(e) => e.into(),
        Abort::Deadline => SearchError::Engine("deadline exceeded in BotPolicy".into()),
    }
}

impl BotPolicy {
    /// トップの判断 (`BotPolicyPlayer.choose_command` `sim_eval.py:482-503`)。`b` は本物の盤面。
    /// 観測は `b.with_observation(seat, ..)` で作る (fallback は観測と共有の decision_rng = 本物を進める)。
    ///
    /// 探索 sim・観測で未移植ハンドラに到達したら `b.unsupported` を立てる (sim_eval の集約, §2.6)。
    pub fn choose(
        &self,
        b: &mut Battle,
        seat: u8,
        stats: &mut PolicyStats,
        trace: Option<&mut Vec<DecisionTrace>>,
    ) -> Result<Command, SearchError> {
        stats.top_calls += 1;
        let (r, unsupported) = b.with_observation(seat, |obs| {
            let ctl = SearchCtl::new(None);
            let r = match self.kind {
                PolicyKind::Bot => self.choose_bot(obs, seat, stats, &ctl),
                PolicyKind::PlainMinimax => self.choose_minimax(obs, seat, &ctl),
            };
            let unsupported =
                obs.unsupported || ctl.unsupported.load(std::sync::atomic::Ordering::Relaxed);
            (r.map(|(c, s)| (obs.turn, c, s)), unsupported)
        });
        if unsupported {
            b.unsupported = true;
        }
        let (turn, cmd, scores) = r?;
        if let Some(t) = trace {
            t.push(DecisionTrace {
                turn,
                seat,
                scores,
                cmd,
            });
        }
        Ok(cmd)
    }

    /// 探索 sim の自席の割り込み交代: BotPolicyPlayer は `_searching` 中 → `fallback` (= FallbackCopy)。
    /// 相手席は観測の代役 (obs_stub)。Nested 指定時の配線は `evaluate_commands` に任せる。
    fn wire_fallback(&self, obs: &mut Battle, seat: u8) {
        if self.search.interrupt == InterruptMode::Fallback {
            obs.policies[seat as usize] = SwitchPolicy::FallbackCopy;
        }
    }

    /// `sim_eval.py:491-503` (bot_policy=True)。
    fn choose_bot(
        &self,
        obs: &mut Battle,
        seat: u8,
        stats: &mut PolicyStats,
        ctl: &SearchCtl,
    ) -> Result<(Command, Scores), SearchError> {
        self.wire_fallback(obs, seat);
        let belief = self.belief.as_deref();
        let mut scores =
            evaluate_commands(obs, seat, self.search.max_depth, &self.search, belief, ctl)
                .map_err(abort_err)?;
        if scores.0.is_empty() {
            stats.blind_calls += 1;
            let cmds = obs.available_commands(seat);
            return Ok((fallback_shared(obs, &cmds), scores));
        }
        if obs.phase == Phase::Action {
            let sel = obs.state(seat).selected.clone();
            let risks = switch_risks(obs, seat, &sel);
            penalize(&mut scores, &risks, self.params.switch_ohko_penalty);
        }
        let tb = tiebreak(obs, seat, &self.own_builds, &self.params);
        let cmd = match best(&scores, self.params.kinds, &tb, self.params.mega_bonus) {
            Some(c) => c,
            None => {
                let cmds = obs.available_commands(seat);
                fallback_shared(obs, &cmds)
            }
        };
        Ok((cmd, scores))
    }

    /// `sim_eval.py:488-489` (bot_policy=False) → `TreeSearchPlayer.choose_command` →
    /// `_best_command(obs, max_plies)` のトップ経路 (`tree_search_player.py:234-298`)。
    fn choose_minimax(
        &self,
        obs: &mut Battle,
        seat: u8,
        ctl: &SearchCtl,
    ) -> Result<(Command, Scores), SearchError> {
        self.wire_fallback(obs, seat);
        let plies = self.search.max_depth;
        let mut s = Searcher {
            me: seat,
            max_plies: plies,
            cfg: &self.search,
            ctl,
            belief: self.belief.as_deref(),
            searching: false,
            nodes: 0,
        };
        if self.search.interrupt != InterruptMode::Fallback {
            s.wire_policies(obs);
        }
        let (my, opp) = s.toplevel_commands(obs);
        if my.is_empty() || opp.is_empty() {
            let cmds = obs.available_commands(seat);
            return Ok((fallback_shared(obs, &cmds), Scores::default()));
        }
        let scores = s
            .score_commands(obs, &my, &opp, plies, true)
            .map_err(abort_err)?;
        let mut best = (my[0], f64::NEG_INFINITY);
        for &(c, v) in scores.0.iter() {
            if v > best.1 {
                best = (c, v);
            }
        }
        Ok((best.0, scores))
    }

    /// `b.policies[seat]` に置く External 方策 (choose を包む closure)。統計・トレース・エラーは
    /// `sink` に集める (closure は Command しか返せないため。エラー時は合法手の先頭を返し sink に記録。
    /// 以降の判断は探索せず合法手の先頭)。
    pub fn into_switch_policy(self: Arc<Self>, sink: Arc<PolicySink>) -> SwitchPolicy {
        SwitchPolicy::External(Arc::new(move |b: &mut Battle, seat: u8| {
            let first = *b.state(seat).last_available.first().expect("合法手が無い");
            if sink.error.lock().unwrap().is_some() {
                return first;
            }
            let mut st = PolicyStats::default();
            let mut local = Vec::new();
            let tr = sink.trace.as_ref().map(|_| &mut local);
            let r = self.choose(b, seat, &mut st, tr);
            {
                let mut s = sink.stats.lock().unwrap();
                s.top_calls += st.top_calls;
                s.blind_calls += st.blind_calls;
            }
            if let Some(t) = &sink.trace {
                t.lock().unwrap().extend(local);
            }
            match r {
                Ok(c) => c,
                Err(e) => {
                    *sink.error.lock().unwrap() = Some(e);
                    first
                }
            }
        }))
    }
}

/// External closure からの持ち出し (1 戦 1 席ぶん)。`trace` は両席で共有して判断順に並べられる。
#[derive(Debug, Default)]
pub struct PolicySink {
    pub stats: Mutex<PolicyStats>,
    pub trace: Option<Arc<Mutex<Vec<DecisionTrace>>>>,
    pub error: Mutex<Option<SearchError>>,
}

/// `TreeSearchPlayer.fallback` のトップ版: `cmds` から `b.decision_rng()` で choice (`tree_search_player.py:99-106`)。
/// 空なら panic (jpoke は IndexError)。
pub fn fallback_shared(b: &mut Battle, cmds: &[Command]) -> Command {
    let i = b.decision_rng().choice_index(cmds.len());
    cmds[i]
}

/// bot `fill_from_belief` (`party/sim_eval.py:379-430`)。`b` はマスク済み観測。2 回呼んでも同じ。
/// 道具・特性の差し替えは `Battle::replace_item_raw` / `replace_ability_raw`。
pub fn fill_from_belief(b: &mut Battle, op: u8, by: &Belief) {
    let active = b.active(op);
    let n = b.state(op).team.len() as u8;
    for i in 0..n {
        let mon = MonRef::new(op, i);
        let Some(bl) = by.get(b.mon(mon).name()) else {
            continue;
        };
        let is_active = active == Some(mon);
        // 技: 公開済みを残して 4 つまで足す (`:405-412`)
        {
            let m = b.mon_mut(mon);
            for &mv in bl.moves.iter() {
                if m.moves.len() >= 4 {
                    break;
                }
                if !m.moves.iter().any(|s| s.id == mv) {
                    let mut s = MoveSlot::new(mv);
                    s.revealed = false;
                    m.moves.push(s);
                }
            }
        }
        // 持ち物 (`:413-419`)
        let m = b.mon(mon);
        if bl.item != Item::None && !m.item.revealed && m.item.id != bl.item {
            let mut it = ItemState::new(bl.item);
            it.revealed = false;
            b.replace_item_raw(mon, it, is_active);
        }
        // 特性 (`:420-427`)
        let m = b.mon(mon);
        if bl.ability != Ability::None && !m.ability.revealed && m.ability.id != bl.ability {
            let mut a = AbilityState::new(bl.ability);
            a.revealed = false;
            b.replace_ability_raw(mon, a, is_active);
            let m = b.mon_mut(mon);
            if m.base_ability == Ability::None {
                m.base_ability = bl.ability;
            }
        }
        // 性格・能力ポイント (`:428-430`)
        let m = b.mon_mut(mon);
        m.set_nature(bl.nature, HpPolicy::KeepRatio);
        if !bl.evs.is_empty() {
            let mut evs = m.evs;
            for &(s, v) in bl.evs.iter() {
                evs[s.idx()] = v;
            }
            m.set_evs(evs, HpPolicy::KeepRatio);
        }
    }
}

/// bot `_switch_risks` (`decision.py:331-354`)。`sel` 順、(team 添字, 被ダメ率)。
///
/// 相手の場が空なら jpoke は各個体の計算が例外 → 載せない (= 空)。
pub fn switch_risks(b: &mut Battle, me: u8, sel: &[u8]) -> ArrayVec<(u8, f64), 6> {
    let mut out = ArrayVec::new();
    let my_active = b.active(me);
    let att = b.active(1 - me);
    for &i in sel {
        let mon = MonRef::new(me, i);
        if Some(mon) == my_active || b.mon(mon).hp == 0 {
            continue;
        }
        let Some(att) = att else {
            continue;
        };
        let moves: ArrayVec<Move, 4> = b.mon(att).moves.iter().map(|s| s.id).collect();
        let mut dmg: i64 = 0;
        for mv in moves {
            let d = mv.data();
            if d.category == MoveCategory::Status || !matches!(d.power, Some(p) if p != 0) {
                continue;
            }
            let rolls = b.query_calc_damages(att, mon, mv, false);
            if let Some(&mx) = rolls.iter().max() {
                dmg = dmg.max(mx);
            }
        }
        let m = b.mon(mon);
        let mut r = dmg as f64 / m.hp as f64;
        if r >= 1.0
            && m.hp >= m.max_hp()
            && (m.item.id == Item::FocusSash || m.ability.id == Ability::Sturdy)
        {
            r = 0.99;
        }
        out.push((i, r));
    }
    out
}

/// bot `penalize_risky_switches` (`decision.py:416-424`)。順序保持。
pub fn penalize(scores: &mut Scores, risks: &[(u8, f64)], penalty: f64) {
    for (c, sc) in scores.0.iter_mut() {
        if let Command::Switch(i) = *c {
            let r = risks.iter().find(|(k, _)| *k == i).map_or(0.0, |(_, r)| *r);
            if r >= 1.0 && sc.is_finite_or_nan() {
                *sc -= penalty;
            }
        }
    }
}

/// `sc not in (inf, -inf)` (NaN は真)。
trait NotInf {
    fn is_finite_or_nan(&self) -> bool;
}
impl NotInf for f64 {
    #[inline]
    fn is_finite_or_nan(&self) -> bool {
        !self.is_infinite()
    }
}

/// Python のタプル比較 `a > b` (最初に `!=` の要素で `>`)。
fn key_gt(a: (f64, f64, bool), b: (f64, f64, bool)) -> bool {
    if a.0 != b.0 {
        return a.0 > b.0;
    }
    if a.1 != b.1 {
        return a.1 > b.1;
    }
    a.2 && !b.2
}

/// bot `_best` (`decision.py:427-456`)。tiebreak は (技スロット, 値)。候補なしは None。
pub fn best(
    scores: &Scores,
    kinds: CmdKindMask,
    tiebreak: &[(u8, f64)],
    mega_bonus: f64,
) -> Option<Command> {
    let tb_get = |idx: u8| tiebreak.iter().find(|(k, _)| *k == idx).map(|(_, v)| *v);
    let is_movey = |k: CmdKind| matches!(k, CmdKind::Move | CmdKind::Megaevol);
    // heur_of(kind, idx): MOVE/MEGAEVOL は tiebreak.get(idx, 0.0)、他は -1.0。
    // STRUGGLE/FORCED の idx は "" (tiebreak のキーに無い)。
    let heur = |c: Command| -> f64 {
        match bot_kind(c) {
            Some(k) if is_movey(k) => tb_get(c.index()).unwrap_or(0.0),
            _ => -1.0,
        }
    };
    let invalid = |c: Command| -> bool {
        matches!(bot_kind(c), Some(k) if is_movey(k))
            && !tiebreak.is_empty()
            && tb_get(c.index()) == Some(0.0)
    };
    let cands: ArrayVec<(Command, f64), 24> = scores
        .0
        .iter()
        .copied()
        .filter(|&(c, _)| bot_kind(c).is_some_and(|k| kinds.contains(k)))
        .collect();
    let ok: ArrayVec<(Command, f64), 24> = cands
        .iter()
        .copied()
        .filter(|&(c, _)| !invalid(c))
        .collect();
    let mut pool = if ok.is_empty() { cands } else { ok };
    if !pool.is_empty() && pool.iter().all(|&(_, s)| s == f64::NEG_INFINITY) {
        // heur_of("MOVE", idx) > 0.05 (kind を MOVE 固定で引く)
        let atk: ArrayVec<(Command, f64), 24> = pool
            .iter()
            .copied()
            .filter(|&(c, _)| {
                matches!(bot_kind(c), Some(k) if is_movey(k))
                    && tb_get(c.index()).unwrap_or(0.0) > 0.05
            })
            .collect();
        if !atk.is_empty() {
            pool = atk;
        }
    }
    let mut best: Option<(Command, (f64, f64, bool))> = None;
    for &(c, sc) in pool.iter() {
        let mega = matches!(c, Command::Megaevol(_));
        let key = (sc + if mega { mega_bonus } else { 0.0 }, heur(c), mega);
        match best {
            Some((_, bk)) if !key_gt(key, bk) => {}
            _ => best = Some((c, key)),
        }
    }
    best.map(|(c, _)| c)
}

/// bot `_tiebreak` (`party/sim_eval.py:471-480`)。active 欠如は空。
pub fn tiebreak(
    b: &Battle,
    me: u8,
    own_builds: &[PokemonBuild],
    params: &BotParams,
) -> ArrayVec<(u8, f64), 4> {
    let mut out = ArrayVec::new();
    let (Some(me_mon), Some(target)) = (b.active(me), b.active(1 - me)) else {
        return out;
    };
    let Some(build) = own_builds.get(me_mon.idx() as usize) else {
        return out;
    };
    let t = b.mon(target);
    let ab = (t.ability.revealed && t.ability.id != Ability::None).then_some(t.ability.id);
    let types = t.name().data().types;
    for (k, slot) in b.mon(me_mon).moves.iter().enumerate() {
        out.push((
            k as u8,
            move_value(build, k as u8, types, slot.pp, ab, &params.ability_immune),
        ));
    }
    out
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
    let Some(&mv) = build.moves.get(slot as usize) else {
        return -1.0;
    };
    if pp == 0 {
        return -1.0;
    }
    let d = mv.data();
    let power = match d.power {
        Some(p) if p != 0 && d.category != MoveCategory::Status => p,
        _ => return 0.01,
    };
    let eff = if tt.is_empty() {
        1.0
    } else {
        fj_data::type_effectiveness(d.type_, tt)
    };
    if let Some(a) = ab {
        if ability_immune
            .iter()
            .find(|(k, _)| *k == a)
            .is_some_and(|(_, t)| *t == d.type_)
        {
            return 0.0;
        }
    }
    let stab = if build.species.data().types.contains(&d.type_) {
        1.5
    } else {
        1.0
    };
    // `(mv.accuracy or 100) / 100` (None → 1.0)
    let acc = match d.accuracy {
        Some(a) if a != 0 => a as f64 / 100.0,
        _ => 1.0,
    };
    power as f64 * stab * eff * acc / 90.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use fj_core::fj_data::{Item, Move as M, Species as S};
    use fj_core::{BattleOption, Pokemon};

    fn mon(sp: S, mv: M) -> PokemonBuild {
        build(sp, &[mv])
    }

    /// 先頭を繰り出し、残りは控え (seed=1)。
    pub(crate) fn battle_teams(t0: &[PokemonBuild], t1: &[PokemonBuild]) -> Battle {
        let team =
            |t: &[PokemonBuild]| t.iter().map(Pokemon::new).collect::<ArrayVec<Pokemon, 6>>();
        let mut b = Battle::new([team(t0), team(t1)], 1, 3, BattleOption::default());
        let s0: Vec<u8> = (0..t0.len() as u8).collect();
        let s1: Vec<u8> = (0..t1.len() as u8).collect();
        b.start([&s0, &s1]);
        b
    }

    fn build(sp: S, moves: &[M]) -> PokemonBuild {
        let mut b = PokemonBuild::new(sp);
        b.moves = moves.iter().copied().collect();
        b
    }

    fn sc(v: &[(Command, f64)]) -> Scores {
        Scores(v.iter().copied().collect())
    }

    const IMM: &[(Ability, Type)] = &[(Ability::VoltAbsorb, Type::Electric)];

    #[test]
    fn move_value_cases() {
        let p = build(
            S::Pikachu,
            &[M::Thunderbolt, M::Thunder, M::ThunderWave, M::Tackle],
        );
        let water = [Type::Water];
        assert_eq!(
            move_value(&p, 0, &water, 10, None, IMM),
            90.0 * 1.5 * 2.0 * 1.0 / 90.0
        );
        assert_eq!(
            move_value(&p, 1, &water, 10, None, IMM),
            110.0 * 1.5 * 2.0 * 0.7 / 90.0
        );
        assert_eq!(move_value(&p, 2, &water, 10, None, IMM), 0.01);
        assert_eq!(move_value(&p, 3, &[], 10, None, IMM), 40.0 / 90.0);
        assert_eq!(move_value(&p, 0, &[Type::Ground], 10, None, IMM), 0.0);
        assert_eq!(
            move_value(&p, 0, &water, 10, Some(Ability::VoltAbsorb), IMM),
            0.0
        );
        assert_eq!(move_value(&p, 0, &water, 0, None, IMM), -1.0);
        assert_eq!(move_value(&p, 4, &water, 10, None, IMM), -1.0);
        // 変化技は PP 切れなら -1 (PP 判定が先)
        assert_eq!(move_value(&p, 2, &water, 0, None, IMM), -1.0);
    }

    #[test]
    fn penalize_keeps_order_and_infinities() {
        let mut s = sc(&[
            (Command::Move(0), 0.5),
            (Command::Switch(1), 0.5),
            (Command::Switch(2), f64::NEG_INFINITY),
            (Command::Switch(3), 0.25),
        ]);
        penalize(&mut s, &[(1, 1.0), (2, 2.0), (3, 0.99)], 3.0);
        assert_eq!(
            s,
            sc(&[
                (Command::Move(0), 0.5),
                (Command::Switch(1), -2.5),
                (Command::Switch(2), f64::NEG_INFINITY),
                (Command::Switch(3), 0.25),
            ])
        );
    }

    #[test]
    fn best_basic_and_ties() {
        let k = CmdKindMask::BOT;
        // 最大値、同点は先勝ち
        let s = sc(&[
            (Command::Move(0), 1.0),
            (Command::Move(1), 1.0),
            (Command::Switch(1), 0.5),
        ]);
        assert_eq!(best(&s, k, &[], 0.15), Some(Command::Move(0)));
        // 同点は tiebreak (heur) が大きい方
        assert_eq!(
            best(&s, k, &[(0, 0.5), (1, 0.7)], 0.15),
            Some(Command::Move(1))
        );
        // メガは +bonus
        let s = sc(&[(Command::Move(0), 1.0), (Command::Megaevol(0), 0.9)]);
        assert_eq!(best(&s, k, &[], 0.15), Some(Command::Megaevol(0)));
        assert_eq!(best(&s, k, &[], 0.05), Some(Command::Move(0)));
        // 同値ならメガ (3 番目のキー)
        assert_eq!(best(&s, k, &[], 0.1), Some(Command::Megaevol(0)));
        // TERASTAL は kinds 外
        let s = sc(&[(Command::Terastal(0), 9.0), (Command::Move(0), 0.0)]);
        assert_eq!(best(&s, k, &[], 0.15), Some(Command::Move(0)));
        assert_eq!(
            best(&sc(&[(Command::Terastal(0), 1.0)]), k, &[], 0.15),
            None
        );
        assert_eq!(best(&Scores::default(), k, &[], 0.15), None);
    }

    #[test]
    fn best_skips_invalid_moves() {
        let k = CmdKindMask::BOT;
        let s = sc(&[(Command::Move(0), 2.0), (Command::Move(1), 1.0)]);
        // 無効技 (0.0) は評価値が高くても選ばない
        assert_eq!(
            best(&s, k, &[(0, 0.0), (1, 1.0)], 0.15),
            Some(Command::Move(1))
        );
        // 全部無効なら cands のまま
        assert_eq!(
            best(&s, k, &[(0, 0.0), (1, 0.0)], 0.15),
            Some(Command::Move(0))
        );
        // tiebreak に無い技は対象外
        assert_eq!(best(&s, k, &[(1, 0.0)], 0.15), Some(Command::Move(0)));
    }

    #[test]
    fn best_all_lost_prefers_effective_attack() {
        let k = CmdKindMask::BOT;
        let ni = f64::NEG_INFINITY;
        let s = sc(&[
            (Command::Switch(1), ni),
            (Command::Move(0), ni),
            (Command::Move(1), ni),
            (Command::Move(2), ni),
        ]);
        // 変化技 (0.01) は攻撃技扱いしない。heur 最大の攻撃技
        assert_eq!(
            best(&s, k, &[(0, 0.01), (1, 0.3), (2, 1.2)], 0.15),
            Some(Command::Move(2))
        );
        // 攻撃技が無ければ従来どおり (heur: SWITCH=-1, MOVE=0.01 → MOVE_0)
        assert_eq!(
            best(&s, k, &[(0, 0.01), (1, 0.01), (2, 0.01)], 0.15),
            Some(Command::Move(0))
        );
        // NaN: Python のタプル比較 (NaN は != なので > で比較され偽)
        let s = sc(&[(Command::Move(0), f64::NAN), (Command::Move(1), 5.0)]);
        assert_eq!(best(&s, k, &[], 0.15), Some(Command::Move(0)));
    }

    #[test]
    fn tiebreak_uses_build_and_revealed_ability() {
        let mut b = battle_teams(
            &[build(S::Pikachu, &[M::Thunderbolt, M::ThunderWave])],
            &[{
                let mut g = mon(S::Gyarados, M::Tackle);
                g.ability = Ability::Intimidate;
                g
            }],
        );
        let builds = [build(S::Pikachu, &[M::Thunderbolt, M::ThunderWave])];
        let p = BotParams::default();
        let tb = tiebreak(&b, 0, &builds, &p);
        assert_eq!(tb.as_slice(), &[(0, 90.0 * 1.5 * 4.0 / 90.0), (1, 0.01)]);
        // 公開済みの特性が無効化特性なら 0
        let o = b.active(1).unwrap();
        b.mon_mut(o).ability = AbilityState::new(Ability::VoltAbsorb);
        b.mon_mut(o).ability.revealed = true;
        assert_eq!(tiebreak(&b, 0, &builds, &p)[0], (0, 0.0));
        b.mon_mut(o).ability.revealed = false;
        assert_eq!(tiebreak(&b, 0, &builds, &p)[0].1, 6.0);
        // build が足りなければ空
        assert!(tiebreak(&b, 0, &[], &p).is_empty());
    }

    #[test]
    fn switch_risks_ohko_and_sash() {
        let atk = build(S::Dragonite, &[M::DoubleEdge, M::ThunderWave]);
        let mut b = battle_teams(
            &[
                mon(S::Chansey, M::Tackle),
                mon(S::Magikarp, M::Tackle),
                mon(S::Blissey, M::Tackle),
            ],
            &[atk],
        );
        let r = switch_risks(&mut b, 0, &[0, 1, 2]);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].0, 1);
        assert!(r[0].1 >= 1.0, "{r:?}");
        assert_eq!(r[1].0, 2);
        assert!(r[1].1 < 1.0, "{r:?}");
        let k = fj_core::MonRef::new(0, 1);
        b.mon_mut(k).item = ItemState::new(Item::FocusSash);
        assert_eq!(switch_risks(&mut b, 0, &[1])[0], (1, 0.99));
        // 満タンでなければタスキは効かない
        b.mon_mut(k).hp -= 1;
        assert!(switch_risks(&mut b, 0, &[1])[0].1 >= 1.0);
        // 倒れた個体は載せない
        b.mon_mut(k).hp = 0;
        assert!(switch_risks(&mut b, 0, &[1]).is_empty());
    }

    #[test]
    fn fill_from_belief_fills_unrevealed_and_is_idempotent() {
        let mut opp = build(S::Gyarados, &[M::Tackle, M::Earthquake]);
        opp.ability = Ability::Intimidate;
        opp.item = Item::Leftovers;
        let mut b = battle_teams(&[mon(S::Pikachu, M::Thunderbolt)], &[opp]);
        let mut obs = b.build_observation(0);
        let o = obs.active(1).unwrap();
        // 観測では未公開の技・持ち物は隠れる (いかくは登場時に公開済み)
        assert!(obs.mon(o).moves.is_empty());
        assert_eq!(obs.mon(o).item.id, Item::None);
        let bl = BeliefBuild {
            moves: [M::Earthquake, M::Surf, M::Tackle, M::DoubleEdge, M::Thunder]
                .into_iter()
                .take(4)
                .collect(),
            item: Item::FocusSash,
            ability: Ability::Moxie,
            nature: Nature::Adamant,
            evs: [(Stat::Atk, 32), (Stat::Hp, 2)].into_iter().collect(),
        };
        let by = Belief {
            by_name: vec![(S::Gyarados, bl)],
        };
        fill_from_belief(&mut obs, 1, &by);
        let snap = |b: &Battle| {
            let m = b.mon(o);
            format!(
                "{:?} {:?} {:?} {:?} {:?} {:?} {} {:?}",
                m.moves
                    .iter()
                    .map(|s| (s.id, s.revealed))
                    .collect::<Vec<_>>(),
                m.item,
                m.ability,
                m.base_ability,
                m.nature,
                m.evs,
                m.hp,
                m.stats
            )
        };
        let m = obs.mon(o);
        assert_eq!(
            m.moves
                .iter()
                .map(|s| (s.id, s.revealed))
                .collect::<Vec<_>>(),
            vec![
                (M::Earthquake, false),
                (M::Surf, false),
                (M::Tackle, false),
                (M::DoubleEdge, false)
            ]
        );
        assert_eq!((m.item.id, m.item.revealed), (Item::FocusSash, false));
        // 公開済みの特性は上書きしない
        assert_eq!(m.ability.id, Ability::Intimidate);
        assert_eq!(m.nature, Nature::Adamant);
        assert_eq!((m.evs[0], m.evs[1]), (2, 32));
        let s1 = snap(&obs);
        fill_from_belief(&mut obs, 1, &by);
        assert_eq!(s1, snap(&obs));
        // 本体は不変
        assert_eq!(b.mon(b.active(1).unwrap()).item.id, Item::Leftovers);
        let _ = &mut b;
    }

    #[test]
    fn fallback_shared_advances_decision_rng() {
        let mut b = battle_teams(
            &[mon(S::Pikachu, M::Tackle)],
            &[mon(S::Magikarp, M::Tackle)],
        );
        let cmds = [Command::Move(0), Command::Move(1), Command::Move(2)];
        let mut r = b.decision_rng().clone();
        let want = cmds[r.choice_index(3)];
        assert_eq!(fallback_shared(&mut b, &cmds), want);
        let want2 = cmds[r.choice_index(3)];
        assert_eq!(fallback_shared(&mut b, &cmds), want2);
    }
}
