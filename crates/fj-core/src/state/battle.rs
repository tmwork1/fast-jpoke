//! `core/battle.py` Battle の状態 (DESIGN §1.3)。所有: P2-A (型は契約。フィールド追加は指揮者へ相談)。
//!
//! マネージャー (TurnController/MoveExecutor/...) が持っていた可変状態は全て Battle に平坦化する。
//! 振る舞いは `impl Battle` を engine/* と event/* に分散して実装する (各ファイルの所有者が実装)。

use std::cell::RefCell;
use std::sync::Arc;

use arrayvec::ArrayVec;
use fj_data::{Ability, Item, Move, MoveCategory, Nature, Terrain, Type, Weather};

use super::chance::ChanceScript;
use super::effects::ActiveMove;
use super::enums::{Command, Phase};
use super::field::{GlobalFields, SideFields, TerrainField, WeatherField};
use super::option::{BattleOption, TestOption};
use super::player::PlayerState;
use super::pokemon::Pokemon;
use super::refs::MonRef;
use crate::event::registry::Registry;
use crate::log::LogSink;
use crate::pyhash::{decision_seed, reseed};
use crate::rng::Random;

/// jpoke `ObservationEstimate` の努力値 (`list[int]` = 全置換 / `dict[Stat, int]` = 0 に戻してから指定分だけ上書き)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EstimateEvs {
    Full([u8; 6]),
    /// 添字 (H,A,B,C,D,S) ごとの値。`None` は未指定 (0)。全て `None` なら 0 のまま (jpoke の空 dict)。
    Partial([Option<u8>; 6]),
}

/// jpoke `ObservationEstimate` (`core/observation_builder.py`): 観測で隠す相手 1 体の推定値 (推定型)。
/// `Battle::set_observation_estimates` で観測者ごとに登録すると、`build_observation` が相手の未公開情報を
/// 既定値 (まじめ・努力値 0・特性/持ち物なし・未公開の技なし) ではなくこの値で埋める (公開済みは上書きしない)。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObservationEstimate {
    /// None なら まじめ。
    pub nature: Option<Nature>,
    /// None なら全て 0。
    pub evs: Option<EstimateEvs>,
    /// 未公開の持ち物の推定 (None = 持ち物なし扱い)。
    pub item: Option<Item>,
    /// 未公開の特性の推定 (None = 特性なし扱い)。
    pub ability: Option<Ability>,
    /// 公開済みの技の後ろに補う技 (計 4 つまで。重複は無視)。補った技は相手の候補手 (`Move(k)` のみ) に加わる。
    pub moves: Vec<Move>,
    /// true なら未登場の個体でも観測の相手の選出に残す (選出数まで)。控えへの交代も相手の候補手に加わる。
    pub selected: bool,
}

/// 観測者 1 席分の推定値 (相手 team の添字 → 推定値)。
pub type ObservationEstimates = [Option<ObservationEstimate>; 6];

/// 初回使用まで MT 初期化を遅延する Random (DESIGN §9.4)。
#[derive(Clone, Debug)]
pub enum LazyRandom {
    Seeded(u32),
    Live(Box<Random>),
}

/// 初期化した直後の MT を seed ごとに残す数。共通乱数の探索 (`branch_common`) では、同じ親の子が全部同じ seed になる。
const SEEDED_N: usize = 16;
type SeededSlot = Option<(u32, Box<Random>)>;

thread_local! {
    static SEEDED: RefCell<[SeededSlot; SEEDED_N]> = const { RefCell::new([const { None }; SEEDED_N]) };
}

impl LazyRandom {
    /// 必要なら展開して返す。
    #[inline]
    pub fn get(&mut self) -> &mut Random {
        if let LazyRandom::Seeded(s) = *self {
            self.materialize(s);
        }
        match self {
            LazyRandom::Live(r) => r,
            LazyRandom::Seeded(_) => unreachable!(),
        }
    }
}

impl LazyRandom {
    /// MT の初期化 (分岐ごとに 1 回。ホットパスから外す)。
    #[cold]
    #[inline(never)]
    fn materialize(&mut self, s: u32) {
        *self = LazyRandom::Live(Box::new(SEEDED.with_borrow_mut(|c| {
            let slot = &mut c[s as usize % SEEDED_N];
            match slot {
                Some((k, r)) if *k == s => (**r).clone(),
                _ => {
                    let r = Random::new(s as u64);
                    *slot = Some((s, Box::new(r.clone())));
                    r
                }
            }
        })));
    }
}

/// TurnController の状態 (`core/turn_controller.py:27-43`)。
#[derive(Clone, Debug, Default, Hash)]
pub struct TurnCtl {
    pub action_order: ArrayVec<u8, 4>,
    /// (勝者席, 敗者席)。
    pub pending_winner_log: Option<(u8, u8)>,
    pub deferred_flush_depth: u8,
}

/// MoveExecutor の監視フラグ (`core/move_executor.py:49-80`)。ハンドラが参照する。
#[derive(Clone, Debug, Default, Hash)]
pub struct MoveExecMon {
    pub accuracy: Option<i32>,
    pub action_success: Option<bool>,
    pub move_success: Option<bool>,
    pub move_applied: Option<bool>,
    pub move_missed: bool,
    pub move_type: Option<Type>,
    pub move_category: Option<MoveCategory>,
    pub move_power: Option<i32>,
    pub critical_rank: Option<i32>,
    pub critical: Option<bool>,
    /// `_run_move_depth` (reset では戻さない)。
    pub run_move_depth: u8,
    /// `_running_moves`: 実行中の run_move。ネストの外側から順 (reset では戻さない)。
    pub running: Vec<RunningMove>,
}

/// 実行中の技。盤面の複製先で後始末するのに要る分だけ (`Battle::finish_suspended_moves`)。
#[derive(Clone, Debug, Hash)]
pub struct RunningMove {
    /// 技のハンドラを登録した主体 (反射で ctx の攻守が入れ替わっても変わらない)。
    pub user: MonRef,
    pub attacker: MonRef,
    pub defender: Option<MonRef>,
    pub mv: ActiveMove,
}

/// DamageCalculator の監視値 (`core/damage.py:24-52`)。
#[derive(Clone, Debug, Default, Hash)]
pub struct DamageMon {
    pub final_power: Option<i32>,
    pub final_attack: Option<i32>,
    pub final_defense: Option<i32>,
    pub power_modifier: Option<i32>,
    pub atk_modifier: Option<i32>,
    pub def_modifier: Option<i32>,
    pub atk_type_modifier: Option<i32>,
    pub def_type_modifier: Option<i32>,
    pub damage_modifier: Option<i32>,
    pub burn_modifier: Option<i32>,
    pub protect_modifier: Option<i32>,
}

/// 外部方策 (Python コールバック・fj-search の BotPolicy 等)。引数は観測前の本物の盤面と席。
///
/// `&mut` なのは (a) `build_observation` / `with_observation` で観測を作る (b) 観測と共有される
/// `decision_rng` を進める (jpoke `fallback` は観測の decision_random = 本体と同一オブジェクトを消費,
/// PHASE4_5 §1.3/§1.5) ため。呼び出し中、`state(seat).last_available` は方策が見る合法手
/// (`policy_commands`) に差し替えられている。盤面の対戦状態は変更しないこと (decision_rng と
/// `reseed_count` 以外。jpoke でも方策は観測しか触れない)。
pub type ExternalPolicy = Arc<dyn Fn(&mut Battle, u8) -> Command + Send + Sync>;

/// 割り込み交代・瀕死交代の交代先を決める方策 (DESIGN §3.0)。
///
/// jpoke はターン途中で `player.choose_command(build_observation(...))` を同期的に呼ぶ
/// (`core/command_manager.py:187-228`)。ハンドラ (ほえる/レッドカード → だっしゅつパック等) 経由でも
/// 到達するため、引数ではなく Battle に持たせる。`Battle::resolve_switch_command` (engine/command.rs) が使う。
#[derive(Clone, Default)]
pub enum SwitchPolicy {
    /// jpoke 既定 `Player()` = 合法手の先頭 (観測の相手 stub と同じ)。
    #[default]
    FirstLegal,
    /// `TreeSearchPlayer.fallback`: `decision_rng` の**複製**から choice (本体は進めない, DESIGN §9.2)。
    FallbackCopy,
    /// `RandomPlayer`: 共有 `decision_rng` から choice (進める)。
    SharedRandom,
    /// 差分テスト用 ScriptedPlayer: 先頭から消費。尽きたら panic。
    Scripted(ArrayVec<Command, 16>),
    /// 外部コールバック。
    External(ExternalPolicy),
}

impl std::fmt::Debug for SwitchPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SwitchPolicy::FirstLegal => write!(f, "FirstLegal"),
            SwitchPolicy::FallbackCopy => write!(f, "FallbackCopy"),
            SwitchPolicy::SharedRandom => write!(f, "SharedRandom"),
            SwitchPolicy::Scripted(c) => write!(f, "Scripted({c:?})"),
            SwitchPolicy::External(_) => write!(f, "External"),
        }
    }
}

/// `core/battle.py:114-296`。
#[derive(Clone, Debug)]
pub struct Battle {
    // --- 乱数 (core/battle.py:190-207, 503-545)
    pub seed: u32,
    pub reseed_count: u32,
    /// `self.random`。
    pub rng: LazyRandom,
    /// `self.decision_random = Random((seed+0x9E3779B9)&0xFFFFFFFF)`。
    pub decision_rng: LazyRandom,
    // --- 進行
    /// -1 = 開始前。
    pub turn: i32,
    pub phase: Phase,
    /// `winner_index`。
    pub winner: Option<u8>,
    pub n_selected: u8,
    pub states: [PlayerState; 2],
    pub weather: WeatherField,
    pub terrain: TerrainField,
    pub global: GlobalFields,
    pub sides: [SideFields; 2],
    /// EventManager.handlers (DESIGN §2.3)。
    pub reg: Registry,
    pub opt: BattleOption,
    pub test: TestOption,
    pub policies: [SwitchPolicy; 2],
    /// `obs_stub[seat]` = 席 seat の観測で相手席に置く代役方策 (jpoke `Player.make_opponent_stub()`,
    /// `core/observation_builder.py:47-55`)。既定 `FirstLegal` (= 素の `Player()`)。
    pub obs_stub: [SwitchPolicy; 2],
    /// `_observation_estimates[seat]` = 席 seat の観測で相手の未公開情報に入れる推定値
    /// (`set_observation_estimates`)。複製では共有 (不変)。観測由来の盤面には引き継がない (再マスクしないので不要)。
    pub obs_estimates: [Option<Arc<ObservationEstimates>>; 2],
    // --- Battle 直下の対戦状態 (core/battle.py:232-245)
    pub late_field_activation: bool,
    /// `last_used_move_name` (`""` = None)。
    pub last_used_move: Option<Move>,
    pub round_used_turn: Option<i32>,
    /// 既定 40。
    pub echoed_voice_power: u8,
    pub echoed_voice_last_turn: Option<i32>,
    pub fusion_bolt_used_turn: Option<i32>,
    pub fusion_flare_used_turn: Option<i32>,
    // --- マネージャーの可変状態
    pub tc: TurnCtl,
    pub mx: MoveExecMon,
    pub dmg: DamageMon,
    /// `SwitchManager.switching_out_mon` (`core/switch_manager.py:34,387-389`)。
    pub switching_out: Option<MonRef>,
    /// `SpeedCalculator._computing_speed` (再入ガード, bit = `MonRef::bit`)。
    pub computing_speed: u16,
    /// `ItemManager.suppress_berry_consumed_event` (`core/item_manager.py:24`, はんすう用。既定 false)。
    pub suppress_berry_consumed: bool,
    // --- 観測
    pub observer: Option<u8>,
    pub from_observation: bool,
    pub use_command_snapshot: bool,
    // --- ログ (§5)
    pub log: LogSink,
    /// 未移植ハンドラに到達した (§8.3)。
    pub unsupported: bool,
    /// 探索専用: この step で命中・撃破乱数を分ける台本。分岐・観測には引き継がない。
    pub chance: Option<Box<ChanceScript>>,
    /// 探索専用: Some なら出来事の抽選を鍵で決める (`branch_common`)。
    pub event_key: Option<super::EventKey>,
}

impl Battle {
    /// `Battle.__init__` (`core/battle.py:150-296`)。teams は構築済み (jpoke は Player.team を deepcopy)。
    pub fn new(
        teams: [ArrayVec<Pokemon, 6>; 2],
        seed: u32,
        n_selected: u8,
        opt: BattleOption,
    ) -> Battle {
        let [t0, t1] = teams;
        let mut states = [PlayerState::new(t0), PlayerState::new(t1)];
        if opt.open_sheet {
            for s in states.iter_mut() {
                s.reveal_sheet();
            }
        }
        Battle {
            seed,
            reseed_count: 0,
            suppress_berry_consumed: false,
            rng: LazyRandom::Seeded(seed),
            decision_rng: LazyRandom::Seeded(decision_seed(seed)),
            turn: -1,
            phase: Phase::None,
            winner: None,
            n_selected,
            states,
            weather: WeatherField::new(Weather::None),
            terrain: TerrainField::new(Terrain::None),
            global: GlobalFields::default(),
            sides: [SideFields::default(), SideFields::default()],
            reg: Registry::default(),
            opt,
            test: TestOption::default(),
            policies: [SwitchPolicy::default(), SwitchPolicy::default()],
            obs_stub: [SwitchPolicy::default(), SwitchPolicy::default()],
            obs_estimates: [None, None],
            late_field_activation: false,
            last_used_move: None,
            round_used_turn: None,
            echoed_voice_power: 40,
            echoed_voice_last_turn: None,
            fusion_bolt_used_turn: None,
            fusion_flare_used_turn: None,
            tc: TurnCtl::default(),
            mx: MoveExecMon::default(),
            dmg: DamageMon::default(),
            switching_out: None,
            computing_speed: 0,
            observer: None,
            from_observation: false,
            use_command_snapshot: false,
            log: LogSink::default(),
            unsupported: false,
            chance: None,
            event_key: None,
        }
    }

    /// `copy(reseed)` (`core/battle.py:597-630`)。reseed=false は RNG 状態ごと複製。
    pub fn copy(&mut self, reseed: bool) -> Battle {
        let mut new = self.clone();
        if reseed {
            self.reseed_into(&mut new);
        }
        // 処理区間中の一時フラグは複製先に引き継がない (`core/battle.py:483-493`)。
        new.late_field_activation = false;
        new.chance = None;
        new.event_key = None;
        new.close_suspended_sections();
        new
    }

    /// 探索用分岐 (`_init_clone_runtime` `core/battle.py:503-545`, DESIGN §9.2)。
    /// `parent.reseed_count += 1` してから `child.seed = reseed(parent.seed, parent.reseed_count)`。ログ空。
    pub fn branch(&mut self) -> Battle {
        // = `copy(reseed=True, copy_logs=False)` (`players/tree_search_player.py:319-342`)。
        // ログ (全文ログを除く盤面) を複製し、空ログ (有効/無効は維持) にする。branch_nth(0) と同一。
        let new = self.branch_nth(0);
        self.reseed_count += 1;
        new
    }

    /// 並列探索用: 親の `reseed_count` を `k` 回進めた時点で `branch()` した結果 (親は変えない)。
    ///
    /// `b.branch_nth(k)` == (`b.advance_reseed(k)` 後の) `b.branch()` (PHASE4_5 §2.4-3, §2.5)。
    /// 走査順 (i,j) → `k = i*|opp| + j` に写せば並列でも逐次と同じ子 seed になる。
    pub fn branch_nth(&self, k: u32) -> Battle {
        let mut new = self.clone_without_log(); // rng / decision_rng は下で reseed
        new.log.entries = self.log.entries.as_ref().map(|_| Vec::new());
        let c = self.reseed_count + k;
        new.reseed_count = c;
        new.seed = reseed(self.seed, c + 1);
        new.rng = LazyRandom::Seeded(new.seed);
        new.decision_rng = LazyRandom::Seeded(decision_seed(new.seed));
        new.late_field_activation = false;
        new.close_suspended_sections();
        new
    }

    /// 複製元の処理の途中で開いていた区間を、複製先で閉じる (続きは複製先では実行されない)。
    fn close_suspended_sections(&mut self) {
        self.tc.deferred_flush_depth = 0;
        if !self.mx.running.is_empty() {
            self.finish_suspended_moves();
        }
    }

    /// `branch_nth(k)` の子の seed (子の rng を事前に初期化する用: `Random::new_many`)。
    #[inline]
    pub fn child_seed(&self, k: u32) -> u32 {
        reseed(self.seed, self.reseed_count + k + 1)
    }

    /// `reseed_count += n` (並列分岐の後始末: `branch_nth(0..n)` を使ったら `advance_reseed(n)`)。
    #[inline]
    pub fn advance_reseed(&mut self, n: u32) {
        self.reseed_count += n;
    }

    /// ログと乱数以外を複製 (ログは空、rng / decision_rng は `Seeded(0)` の仮置き)。
    /// branch 専用: 全文ログの Vec と、子で reseed される MT 状態 (Box + 2.5 KB ×2) の複製を避ける。
    fn clone_without_log(&self) -> Battle {
        // LogSink 以外の全フィールドを clone する。entries の複製を避けるため一時的に分解する。
        let Battle {
            seed,
            reseed_count,
            rng: _,
            decision_rng: _,
            turn,
            phase,
            winner,
            n_selected,
            states,
            weather,
            terrain,
            global,
            sides,
            reg,
            opt,
            test,
            policies,
            obs_stub,
            obs_estimates,
            late_field_activation,
            last_used_move,
            round_used_turn,
            echoed_voice_power,
            echoed_voice_last_turn,
            fusion_bolt_used_turn,
            fusion_flare_used_turn,
            tc,
            mx,
            dmg,
            switching_out,
            computing_speed,
            suppress_berry_consumed,
            observer,
            from_observation,
            use_command_snapshot,
            log: _,
            unsupported,
            chance: _,
            event_key: _,
        } = self;
        Battle {
            seed: *seed,
            reseed_count: *reseed_count,
            rng: LazyRandom::Seeded(0),
            decision_rng: LazyRandom::Seeded(0),
            turn: *turn,
            phase: *phase,
            winner: *winner,
            n_selected: *n_selected,
            states: states.clone(),
            weather: weather.clone(),
            terrain: terrain.clone(),
            global: global.clone(),
            sides: sides.clone(),
            reg: reg.clone(),
            opt: opt.clone(),
            test: test.clone(),
            policies: policies.clone(),
            obs_stub: obs_stub.clone(),
            obs_estimates: obs_estimates.clone(),
            late_field_activation: *late_field_activation,
            last_used_move: *last_used_move,
            round_used_turn: *round_used_turn,
            echoed_voice_power: *echoed_voice_power,
            echoed_voice_last_turn: *echoed_voice_last_turn,
            fusion_bolt_used_turn: *fusion_bolt_used_turn,
            fusion_flare_used_turn: *fusion_flare_used_turn,
            tc: tc.clone(),
            mx: mx.clone(),
            dmg: dmg.clone(),
            switching_out: *switching_out,
            computing_speed: *computing_speed,
            suppress_berry_consumed: *suppress_berry_consumed,
            observer: *observer,
            from_observation: *from_observation,
            use_command_snapshot: *use_command_snapshot,
            log: LogSink::default(),
            unsupported: *unsupported,
            chance: None,
            event_key: None,
        }
    }

    /// `_init_clone_runtime` の reseed=True 部 (`core/battle.py:529-535`)。
    fn reseed_into(&mut self, new: &mut Battle) {
        new.reseed_count = self.reseed_count;
        self.reseed_count += 1;
        new.seed = reseed(self.seed, self.reseed_count);
        new.rng = LazyRandom::Seeded(new.seed);
        new.decision_rng = LazyRandom::Seeded(decision_seed(new.seed));
    }

    // ---- 参照 (core/battle.py:753-960) ----------------------------------
    #[inline]
    pub fn mon(&self, r: MonRef) -> &Pokemon {
        &self.states[r.seat() as usize].team[r.idx() as usize]
    }
    #[inline]
    pub fn mon_mut(&mut self, r: MonRef) -> &mut Pokemon {
        &mut self.states[r.seat() as usize].team[r.idx() as usize]
    }
    /// `state(index)` (`:912`)。
    #[inline]
    pub fn state(&self, seat: u8) -> &PlayerState {
        &self.states[seat as usize]
    }
    #[inline]
    pub fn state_mut(&mut self, seat: u8) -> &mut PlayerState {
        &mut self.states[seat as usize]
    }
    /// `get_active` (`:766`)。
    #[inline]
    pub fn active(&self, seat: u8) -> Option<MonRef> {
        self.states[seat as usize]
            .active
            .map(|i| MonRef::new(seat, i))
    }
    /// `actives` (`:758`): 席順、active の無い席は飛ばす。
    pub fn actives(&self) -> ArrayVec<MonRef, 2> {
        (0..2).filter_map(|s| self.active(s)).collect()
    }
    /// `is_active` (`:792`)。
    #[inline]
    pub fn is_active(&self, r: MonRef) -> bool {
        self.active(r.seat()) == Some(r)
    }
    /// `foe(active)` (`:958`): 場に居なければ panic (jpoke ValueError)。
    pub fn foe(&self, r: MonRef) -> MonRef {
        assert!(self.is_active(r), "foe(): {r:?} は場に居ない");
        self.active(1 - r.seat())
            .expect("foe(): 相手の active が無い")
    }
    /// `foe` の ValueError を握りつぶしている箇所用。
    pub fn try_foe(&self, r: MonRef) -> Option<MonRef> {
        if self.is_active(r) {
            self.active(1 - r.seat())
        } else {
            None
        }
    }
    /// `index_of_mon` (`:895`)。
    #[inline]
    pub fn seat_of(&self, r: MonRef) -> u8 {
        r.seat()
    }
    /// `self.random`。**呼ぶ位置・回数を jpoke と一致させること**。
    #[inline]
    pub fn rng(&mut self) -> &mut Random {
        self.rng.get()
    }
    /// `self.decision_random`。
    #[inline]
    pub fn decision_rng(&mut self) -> &mut Random {
        self.decision_rng.get()
    }
    /// 便宜: 現在の天候 id (場の有効性は考慮しない = `raw_weather`)。有効性込みは `weather()` (engine/field.rs)。
    #[inline]
    pub fn raw_weather_id(&self) -> Weather {
        self.weather.current
    }
    #[inline]
    pub fn raw_terrain_id(&self) -> Terrain {
        self.terrain.current
    }
}
