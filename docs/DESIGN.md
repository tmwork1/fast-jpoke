# fast-jpoke 設計書 (実装者向け契約)

対象: jpoke `src/jpoke` (commit 3c784ae27 時点) の Rust 移植。計画は [PLAN.md](PLAN.md)。
本書の参照 `path:line` は特記なき限り `jpoke/src/jpoke/` 起点。

**原則**
1. **挙動の正は jpoke**。本書と jpoke が食い違えば jpoke に合わせ、本書を直す。
2. **同 seed 同一ログ**: RNG 呼び出しの種類・回数・順序・引数を jpoke と完全一致させる。RNG を消費する位置を変える「最適化」は禁止 (例: 急所判定は確率 0/1 でも `random()` を 1 回消費する)。
3. **浮動小数は Python と同じ f64 演算を同じ順序で書く** (`int(x)` = `as i64` の 0 方向切り捨て、`//` は `py::floordiv`、`1/3` は `1.0/3.0`)。式の簡約・結合順変更は禁止。
4. 状態は `Clone` な値型。ヒープ確保なし (固定長配列・`ArrayVec`/`SmallVec` インライン)。`Rc`/参照/文字列なし。
5. 行動に影響しない jpoke 属性 (表示・デバッグ専用) は落としてよいが §1.10 に列挙する。

---

## 0. クレート / モジュール構成

```
crates/fj-data/src/             # Phase 1 で確定 (実装に合わせて修正, §12)
  lib.rs model.rs stats.rs mega.rs tests.rs
  generated/      # tools/codegen/gen.py の出力のみ。手編集禁止
    ids.rs events.rs handler_fns.rs species.rs moves.rs abilities.rs items.rs
    effects.rs tables.rs learnsets.rs mod.rs
crates/fj-core/src/
  rng.rs pyhash.rs              # Phase 0 (MT19937 / CPython tuple hash)
  py.rs                         # Python 数値互換ヘルパ (§4.1)
  state/   battle.rs player.rs pokemon.rs effects.rs field.rs memory.rs option.rs refs.rs enums.rs
  event/   mod.rs registry.rs emit.rs ctx.rs value.rs
           gen_events.rs gen_handlers.rs gen_dispatch.rs   # tools/codegen/gen_core.py 出力
  engine/  mod.rs turn.rs move_exec.rs switch.rs command.rs speed.rs damage.rs
           status.rs ailment.rs volatile.rs item.rs ability.rs field.rs query.rs observe.rs
  log/     mod.rs payload.rs
  handlers/ mod.rs (unported, prelude) common.rs (= jpoke handlers/move.py + 共通)
           {ability,item,move_attack,move_status}/{mod,a,ka,sa,ta,na,ha,ma,ya,ra,wa,common}.rs
           ability_paradox.rs volatile.rs field.rs ailment.rs
  lethal/  (Phase 6)
crates/fj-search/src/  search.rs eval.rs policy.rs sim_eval.rs config.rs
crates/fj-py/src/      lib.rs battle.rs data.rs search.rs
tools/codegen/         gen.py (+ probe_value_types.py, check_shared_handlers.py)
tests/diff/            jpoke_hooks.py (dump/trace), run_diff.py, fuzz.py
```

---

## 1. データモデル

### 1.1 ID (codegen 生成)

**[§12 で訂正]** 実装 (Phase 1) は fj-data の `#[repr(u16)] enum` (`Type` `Ability` `Item` `Move` `Species` `Volatile` `Ailment` `Field` `Weather` …、variant は英名、`name()` が jpoke キー)。`""` を持つ表 (Type/Ability/Item/Volatile/Ailment/Field/Weather/Terrain) は `None = 0`、**`Move` と `Species` には None が無い**ので「無し」は `Option<Move>`。以下本書の `XxxId` / `XxxId::日本語` 表記は読み替えること。
(旧記述) 全 ID は `#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)] #[repr(transparent)] pub struct XxxId(pub u16);` + 関連定数 (日本語名を識別子化、§7.3)。`0 = NONE`(jpoke の `""`)。
**番号は jpoke の dict 挿入順** (`for name in MOVES` 等の反復順・`random.choice(候補リスト)` の添字が一致するため。例: ゆびをふる `handlers/move_status.py:3273` は `MOVES.items()` 順の候補から choice)。dict に `""` キーがあればそれを 0、無ければ 0 は欠番で 1 から。

| ID | 元 | 備考 |
|---|---|---|
| `SpeciesId` | `data/pokedex.py` POKEDEX | フォルム・メガ形態を含む (1294) |
| `MoveId` | `data/move.py` MOVES (擬似技 `_こんらん` 等を含む) | 717 |
| `AbilityId` | ABILITIES | 314 |
| `ItemId` | ITEMS | 277 |
| `AilmentId` / `VolatileId` | AILMENTS / VOLATILES | 8 / 76 |
| `WeatherId` `TerrainId` `GlobalFieldId` `SideFieldId` | `types` の Literal の `get_args` 順 (= 各 FieldManager の dict 順, `core/field_manager.py:166,282`) | `FieldKey{kind,id}` で FIELDS データへ |
| `TypeId` | `Type` Literal 順 (`""`=0 … `ステラ`) | |
| `NatureId` | `Nature` Literal 順 | |
| `Stat` (enum u8) | `hp atk def spa spd spe accuracy evasion` | boosts 配列添字 |
| `EventId` | `DomainEvent` 4 + `Event` 96 (定義順) | `LethalEvent` は Phase 6 |
| `HandlerKey(u16)` | (event, Handler 等価類) ごと | §2.2 |
| `LogCode` `Interrupt` `Command` | `enums/*.py` 定義順 | Command は 72 値 (`enums/command.py`) |
| 理由系 enum | `HPChangeReason` `StatChangeReason` `AbilityDisabledReason`(bitset u8) `ItemDisabledReason`(bitset u8) `AbilityState` `BoostSource` `Gender` `MoveCategory` `MoveTarget` | `types/literals.py` |

### 1.2 参照型

```rust
pub struct MonRef(u8);   // bit7..4 = player(0/1), bit3..0 = team index(0..5)。Pokemon の同一性 = (席, team 添字)
pub enum Subject { Mon(MonRef), Seat(u8) }   // 1 byte に詰める。Seat は「その席の現在の active」(core/handler.py:114-126)
```
jpoke はポケモンの同一性 (`is`/既定 `__eq__`) で比較する箇所が多い (`subject != ctx.resolve_role(...)` `core/event_manager.py:230`, `mon in battle.actives`)。Rust では `MonRef` の等値で置換する。チーム内の位置は対戦中不変 (`PlayerState.team` は並び替えない)。

### 1.3 Battle

```rust
#[derive(Clone)]
pub struct Battle {
    // --- 乱数 (core/battle.py:190-207, 503-545)
    pub seed: u32, pub reseed_count: u32,
    pub rng: LazyRandom,            // self.random。Seeded(u32) | Live(Random)。初回使用時に展開 (§9.4)
    pub decision_rng: LazyRandom,   // self.decision_random = Random((seed+0x9E3779B9)&0xFFFFFFFF)
    // --- 進行
    pub turn: i32,                  // -1 開始前
    pub phase: Phase,               // "" selection action switch
    pub winner: Option<u8>,
    pub n_selected: u8,
    pub states: [PlayerState; 2],
    pub weather: ExclusiveField<WeatherId>, pub terrain: ExclusiveField<TerrainId>,
    pub global: StackField<GlobalFieldId, N_GLOBAL>,
    pub sides: [StackField<SideFieldId, N_SIDE>; 2],
    pub reg: Registry,              // EventManager.handlers (§2.3)
    pub opt: BattleOption, pub test: TestOption,
    // --- Battle 直下の対戦状態 (core/battle.py:232-245)
    pub late_field_activation: bool,
    pub last_used_move: MoveId,
    pub round_used_turn: Option<i32>, pub echoed_voice_power: u8, pub echoed_voice_last_turn: Option<i32>,
    pub fusion_bolt_used_turn: Option<i32>, pub fusion_flare_used_turn: Option<i32>,
    // --- マネージャーが保持していた可変状態 (ハンドラが読むので全て状態に含める)
    pub tc: TurnCtl,     // action_order: ArrayVec<u8,4>, pending_winner_log: Option<(u8,u8)>, deferred_flush_depth: u8 (core/turn_controller.py:27-43)
    pub mx: MoveExecMon, // MoveExecutor の監視フラグ (core/move_executor.py:49-67): accuracy, action_success, move_success,
                         // move_applied, move_missed, move_type, move_category, move_power, critical_rank, critical, run_move_depth
                         // ハンドラが参照: いかりのつぼ→critical, move_applied, action_success, is_nested_move_execution
    pub dmg: DamageMon,  // DamageCalculator の監視値 (core/damage.py:27-38)。def_type_modifier をハンドラが参照
    pub switching_out: Option<MonRef>,        // SwitchManager.switching_out_mon (core/switch_manager.py:34,387-389)
    pub computing_speed: u16,                 // SpeedCalculator._computing_speed (再入ガード, bit=MonRef)
    // --- 観測
    pub observer: Option<u8>, pub from_observation: bool, pub use_command_snapshot: bool,
    // --- ログ (§5)
    pub log: LogSink,
    pub unsupported: bool,   // 未移植ハンドラに到達した (§8.3)
}
```
`players`(Player オブジェクト) は Battle に持たない。方策は呼び出し側が `Policy` として渡す (§3.0, §9)。

**BattleOption** (`core/battle.py:81-112`): `mega_evolution, terastal, critical_mode{Normal,Always}, damage_roll{Normal,Average,Max,Min}, accuracy_fix_threshold: Option<i32>, effect_chance_threshold: Option<f64>, double_battle, open_sheet`。
**TestOption** (`core/battle.py:55-78`): `accuracy: Option<i32>, trigger_ailment: Option<bool>, trigger_volatile: Option<bool>, secondary_chance: Option<f64>`(jpoke テスト移植用。全て対応する)。

### 1.4 PlayerState (`core/player_state.py:17-31`)

```rust
pub struct PlayerState {
    pub team: ArrayVec<Pokemon, 6>,
    pub selected: ArrayVec<u8, 6>,          // selected_indexes (selection = team[selected])
    pub active: Option<u8>,
    pub reserved: ArrayVec<Command, 4>,     // reserved_commands (FIFO: pop_command は先頭)
    pub last_available: CmdList,            // last_available_commands (観測スナップショット)
    pub required_command_type: Option<CommandType>,
    pub interrupt: Interrupt,
    pub has_switched: bool, pub switched_in_by_faint: bool,
    pub baton_pass: Option<BatonData>,      // {boosts:[i8;8], volatiles: ArrayVec<(VolatileId, VolatileInit),8>} 挿入順保持
    pub last_move_succeeded: Option<bool>,
    pub ally_fainted_turn: Option<i32>, pub total_fainted_count: u8,
}
type CmdList = ArrayVec<Command, 24>;       // 技4×(通常/メガ/テラ)+交代5+わるあがき
```
`tod_score` (`core/player_state.py:119-135`) は f64 で同式。

### 1.5 Pokemon (`model/pokemon.py:59-138`)

```rust
#[derive(Clone)]
pub struct Pokemon {
    pub species: SpeciesId,        // self.data (フォルム変更・メガで変わる)
    pub base: [u16; 6],            // _base (個体ごと, set_base 可)
    pub gender: Gender, pub nature: NatureId, pub level: u8,
    pub ivs: [u8; 6], pub evs: [u8; 6],   // evs は Champions 形式 0..32
    pub stats: [u16; 6],           // _stats (へんしん/パワートリックで set_raw_stat される)
    pub tera_type: TypeId, pub is_terastallized: bool,
    pub ability: AbilityState, pub base_ability: AbilityId,
    pub item: ItemState,
    pub moves: ArrayVec<MoveSlot, 4>,
    pub revealed: bool,
    pub hp: u16,
    pub ailment: AilmentState,
    pub volatiles: ArrayVec<Volatile, 12>,  // dict 挿入順を保持 (remove_all の順・ハンドラ登録順に影響)
    pub boosts: [i8; 8],           // Stat 順。hp 含む 8 要素 (utils/constants.py:6)
    pub last_move: Option<LastMove>,
    pub selected_move: MoveId,     // selected_move_name
    pub pp_consumed_move: MoveId,  // pp_consumed_move_name
    pub mem_turn: TurnMem, pub mem_switch: SwitchMem, pub mem_battle: BattleMem,
}
```
`memory` 辞書 (`model/pokemon.py:130-138`) はキーが有限なので構造体化する (全キー: 下表)。スコープ単位のクリア = `Default` 代入。

| スコープ | フィールド (jpoke キー) | リセット |
|---|---|---|
| `TurnMem` | `stat_lowered, stat_raised, sleep_talk_active, metronome_active, copycat_active: bool`, `hits_taken: u8`, `last_damage_taken: (u16, Option<Category>)` | `reset_turn_state` (`model/pokemon.py:217`) |
| `SwitchMem` | `failed_or_immobile, acted: bool`, `pp_consumed_moves: ArrayVec<MoveId,8>`(集合), `ability_override_type, volatile_override_type: Option<TypeId>`, `move_override_types: Option<ArrayVec<TypeId,2>>`, `added_types, removed_types: ArrayVec<TypeId,3>`, `transform_types: Option<ArrayVec<TypeId,2>>`, `transform_weight: Option<f64>`, `pre_transform_moves: Option<ArrayVec<MoveSlot,4>>`, `pre_transform_gender: Option<Gender>`, `paradox_boost_stat: Option<Stat>`, `paradox_boost_source: BoostSource` | 登場時・退場時 (`:175-215`) |
| `BattleMem` | `last_lost_item: ItemId`, `last_lost_item_turn: i32(-1)`, `ate_berry: bool`, `stellar_boosted_types: u32`(TypeId bitset), `swarm_change_origin_form: Option<SpeciesId>` (`スワームチェンジ_origin_form`) | なし |

導出プロパティは同名メソッドで移植: `types()` / `types_before_tera()` (`:571-623` 上書き優先順 move_override > ability_override > volatile_override > base、added 追記、removed 除去、テラ時は removed 無視)、`weight()` (f64、`int(w*0.5*10)/10` を f64 で再現 `:544-564`)、`rank_modifier(stat) -> f64` (`(2+v)/2` or `2/(2-v)` `:1044-1054`)、`critical_rank()` (volatile きゅうしょアップ.count)、`fainted()= hp==0`、`alive()`、`active_tera_type()`、`can_megaevolve()`、`megaevolved()`、`has_item(name, consider_enabled)` (`:1194-1208`)。
ステータス計算 `model/stats.py`: `calc_stat` は `int((... + 5) * nc)` を **f64** で (性格補正 1.1/0.9 の f64 積)。ヌケニン HP=1。`chmp_to_legacy_effort`。HP 追従 `_apply_hp_policy` の keep_ratio は Python `round()` (偶数丸め) → `py::round_half_even`。

### 1.6 効果オブジェクト (`model/*.py`, GameEffect `model/effect.py`)

共通: `revealed: bool`, `disabled: u8`(理由 bitset, `_disabled_reasons`)。`enabled() = disabled==0`、`enabled_ignoring(mask) = disabled & !mask == 0`、`name()` は無効時 NONE、`id` が `base_name`。

```rust
pub struct AbilityState { pub id: AbilityId, pub revealed: bool, pub disabled: u8,
    pub count: i16, pub state: AbilityStateKind, pub is_hangry: bool, pub activated_since_switch_in: bool,
    pub mold_breaker_active: bool, pub cud_chew_item: ItemId, pub cud_chew_turns: u8,
    pub saved_weather: WeatherId, pub saved_weather_count: i8, pub weather_override_depth: u8,
    pub saved_weather_version: u32 }                       // model/ability.py:20-48
pub struct ItemState { pub id: ItemId, pub revealed: bool, pub disabled: u8, pub count: i16, pub move_name: MoveId } // model/item.py
pub struct AilmentState { pub id: AilmentId, pub disabled: u8, pub count: Option<i8>, pub elapsed_turns: u8 }        // model/ailment.py
pub struct Volatile { pub id: VolatileId, pub revealed: bool, pub disabled: u8, pub count: Option<i16>,
    pub move_name: MoveId, pub hp: u16, pub bind_damage_ratio: f64 }                    // model/volatile.py (既定 1/8)
pub struct MoveSlot { pub id: MoveId, pub pp: u8, pub revealed: bool, pub disabled: u8,
    pub ty: TypeId, pub category: Category, pub base_power: Option<u16> }               // model/move.py:23-31
```
`reset_on_switch_out` 系 (`model/ability.py:50-75`, `model/item.py:21-34`, `model/ailment.py:28-33`) は同順で移植 (`per_battle_once` + consumed の維持に注意)。
`Volatile.tick()` は `count = max(0,count-1)`、`Ailment.tick()` は elapsed+1 と count 減算。

**技の実行中表現**: jpoke は `resolve_move_at` がスロットの Move オブジェクトそのものを返し (`core/command_manager.py:171`)、実行中に `type/category/base_power` を書き換え finally で `reset()` する (`core/move_executor.py:336-372`)。Rust は:
```rust
pub struct ActiveMove { pub id: MoveId, pub ty: TypeId, pub category: Category, pub base_power: Option<i32>,
    pub is_forced_continuation: bool, pub slot: Option<(MonRef, u8)>, pub temp_pp: u8 }
```
`slot=Some` のとき pp はスロットを読み書きし、`ty/category/base_power` の書き換えはスロットにもミラーする (実行中にスロットを読むハンドラと一致させるため)。終了時 `reset` でスロット側もデータ値へ戻す。`わるあがき`・FORCED・ON_MODIFY_MOVE の差し替え・ゆびをふる等の一時技は `slot=None`。
`LastMove { id, slot: Option<(MonRef,u8)> }`: `last_move_type()` は「実行中の当該技なら ActiveMove.ty、そうでなければデータ値」(jpoke は reset 済みオブジェクトを参照するため `model/pokemon.py:471-473`)。

### 1.7 場 (`model/field.py`, `core/field_manager.py`)

```rust
pub struct FieldSlot { pub count: i8, pub heal: u16, pub damage: u16, pub revealed: bool, pub disabled: u8 }
pub struct ExclusiveField<Id> { pub current: Id, pub slots: [FieldSlot; N], pub change_version: u32 }  // owners=(0,1)
pub struct StackField<Id, const N: usize> { pub slots: [FieldSlot; N] }   // global: owners=(0,1), side: owners=(seat,)
```
`is_active = count>0`、`name()` は count==0 で NONE。強天候の上書き規則 `WEATHER_PRIORITY` (`data/field/weather.py`)。活性化/失効/延長/補填 tick の順序は §3.6。

### 1.8 コンテキスト (`core/context.py`)

```rust
pub struct EventCtx { pub source: Option<MonRef>, pub target: Option<MonRef>,
    pub hp_reason: HpReason, pub stat_reason: StatReason,
    pub dry_run: bool, pub ignore_sticky_hold: bool, pub is_exchange: bool,
    pub item_name: ItemId, pub is_self_fling: bool }
pub struct AttackCtx { pub attacker: MonRef, pub defender: Option<MonRef>, pub mv: ActiveMove,
    pub hit_index: u8, pub hit_count: u8, pub critical: bool, pub fainted: bool,
    pub substitute_damage: i32, pub defender_hp_before_move: i32,
    pub secondary_effect_target: AtkRole,   // Attacker | Defender(既定)
    pub blocked_by_protect: bool, pub missed_hidden_target: bool,
    pub hp_reason: HpReason, pub stat_reason: StatReason,
    // ハンドラが ctx に動的に生やす属性 (handlers/ability.py:620 等)。全数: 3
    pub angershell_hp_before: Option<i32>, pub berserk_hp_before: Option<i32>, pub shell_bell_total_damage: Option<i32> }
```
- `derive(**kw)` (`core/context.py:29-39`) は dataclass フィールドのみコピー = Rust の `Clone` 後に上書き。**動的属性 3 つは derive で失われる**ので derive 時は `None` に戻す。
- 1 イベント = 1 ctx 型 (`core/context.py:60-68`)。codegen が各 HandlerKey の role が ctx 型に存在することを検査し、実行時 ValueError を不要にする。
- **ダメージ計算は新しい AttackCtx を作る** (`core/damage.py:97-102` `AttackContext(attacker,defender,move,critical)`): 補正ハンドラの `ctx.hit_index/hit_count` は常に 1、`fainted=False` 等の既定値。Rust も `calc_damages` 内で新規生成 (move の ActiveMove はコピー)。
- `resolve_secondary_chance` は `ctx.derive(secondary_effect_target=target)` した**別 ctx** で ON_MODIFY_SECONDARY_CHANCE を発火 (`core/battle.py:2033-2035`)。
- ON_MODIFY_MOVE_TYPE/CATEGORY (`core/move_executor.py:769,788`) と ON_MODIFY_MOVE_PRIORITY (`core/speed_calculator.py:137`) は `AttackContext(attacker, defender=foe(attacker), move)` を新規生成。ON_CALC_BACK_TIER は `defender=None` (`core/speed_calculator.py:193`)。

### 1.9 ハンドラ値 (`HandlerReturn`, `core/handler.py:19-26`)

```rust
pub struct HR<V> { pub value: V, pub stop: bool }   // HR::cont(v) / HR::stop(v)
```
イベントごとの値型は §2.1 表。Python で型が混在するイベント (同じ emit チェーン内で bool/int/dict が流れる) は動的値 `PyVal` を使う:
```rust
pub enum PyVal { None, Bool(bool), Int(i64), Float(f64), Stats(StatDelta) }  // truthy(), is_bool() (Python の isinstance(v,bool)), as_int()
pub type StatDelta = ArrayVec<(Stat, i8), 8>;   // dict の挿入順を保持 (ログ payload・適用順に影響)
```
例: `modify_attacker_stats` は `isinstance(value,bool)` で返り値を変える (`handlers/move.py:64-67`)、`apply_ailment_to_defender` は ON_HIT でも bool を返す。値型の確定は `tools/codegen/probe_value_types.py` (§7.4) の実測で行う。

### 1.10 jpoke 属性の対応と意図的に落とすもの

対応済み (上記) 以外の主な対応:
| jpoke | Rust |
|---|---|
| `Battle.players`, `_player_states_map`, `_opponent_stubs` | なし (Policy 引数)。席 index で扱う |
| `EventManager.handlers` | `Battle.reg` |
| `PlayerState.last_available_commands / required_command_type` | 同名 (観測・コマンド検証に必要) |
| `Field.owners` | 種別から決まる定数 |
| `Move.data` 等 static | fj-data テーブル参照 |

**落とす (挙動に無関係)**: `Battle.copy_depth`、`_team_snapshot`、`command_log`(リプレイ用。Phase 5 の互換層で必要なら Python 側で記録)、`event_logger` 本体 (§5 で feature/実行時フラグ化。ただし「最後のログコード」は挙動に影響するので常時保持)、`DamageCalculator` の監視値のうち未参照のもの (保持しても安価なので保持推奨)、`Player` の戦績、`GameEffect` の deepcopy 機構、`BranchCopier`/`BattleSnapshot` (clone で代替)、`observation_builder.OBSERVED_MOVE_INDEXES` グローバル (関数内ローカルへ)。
**制限**: 技スロット 4 超・チーム 6 超は構築時エラー (jpoke は無制限)。`Command` の GIGAMAX/ZMOVE は わるあがき解決のみ (`core/command_manager.py:165-169`)。

---

## 2. イベントシステム

### 2.1 イベント一覧と署名

`Ctx` 列: `E`=EventCtx, `A`=AttackCtx, `-`=ctx なしで発火 (ハンドラごとに主体から EventCtx を生成, §2.4)。値は emit 初期値の型。`()` は値未使用。件数 = 登録ハンドラ数 (introspect, 合計 1873)。

| Event | Ctx | 値 (Rust) | 件数 | 主な emit 箇所 |
|---|---|---|---|---|
| D:ON_CALC_SPEED | E | i32 | 14 | speed_calculator.py:86 |
| D:ON_CHECK_SPEED_REVERSE | E | i32 | 1 | :115 |
| D:ON_MODIFY_MOVE_PRIORITY | A | i32 | 4 | :135 |
| D:ON_CALC_BACK_TIER | A(def=None) | i32 | 6 | :194 |
| ON_SETUP_MOVE / ON_TEARDOWN_MOVE | A | () | 8/8 | move_executor.py:333,397; battle.py:1816,1829 |
| ON_BEGIN_MOVE / ON_END_MOVE | A | () | 2/4 | move_executor.py:363,394 |
| ON_TRY_BLOW | A | bool | 3 | handlers |
| ON_ABILITY_ENABLED / DISABLED | E or - | () | 48/5 | ability_manager.py:91-128, turn_controller.py:351 |
| ON_ITEM_ENABLED/DISABLED/GAINED/LOST | E | () | 13/0/7/1 | item_manager.py:63-170 |
| ON_SWITCH_IN | E or - | () | 78 | switch_manager.py:150,229(-),284 |
| ON_FIELD_CHANGE | - | () | 9 | field_manager.py:215,235,262 |
| ON_FIELD_ACTIVATE / DEACTIVATE | - | FieldRef | 5/4 | field_manager.py:110,120 |
| ON_SWITCH_OUT | E | () | 15 | switch_manager.py:381 |
| ON_MODIFY_COMMAND_OPTIONS | E | CmdList | 26 | command_manager.py:125 |
| ON_TERASTALLIZE / ON_BEFORE_MOVE | E | () | 2/1 | turn_controller.py:328,393 |
| ON_MODIFY_MOVE | A | Option<ActiveMove> | 1 | move_executor.py:314 |
| ON_MODIFY_HIT_COUNT | A | i32 | 4 | :143 |
| ON_MODIFY_HIT_CHECK_EACH_TIME | A | bool | 2 | :589 |
| ON_TRY_ACTION | A | bool | 32 | :347 |
| ON_MOVE_CHARGE | A | bool | 24 | :476 |
| ON_TRY_MOVE_1 / ON_TRY_MOVE_2 | A | bool | 62/16 | :480,554 |
| ON_BEFORE_APPLY_MOVE | A | bool | 68 | :619 |
| ON_CHECK_PROTECT | A | bool | 2 | handlers/volatile.py:1307 |
| ON_CHECK_REFLECT | A | bool | 2 | :573 |
| ON_STATUS_HIT | A | PyVal(初期 Bool(true)) | 208 | :737 |
| ON_HIT | A | PyVal(初期 Int(dmg)) | 103 | :696 |
| ON_PAY_HP / ON_MISS / ON_MOVE_END | A | () | 4/6/22 | :499,538 / :511,615 / 多数 |
| ON_MODIFY_MOVE_DAMAGE | A | i32 | 27 | :680 |
| ON_MODIFY_NON_MOVE_DAMAGE / POISON_DAMAGE / HEAL | E | i32 | 10/1/2 | status_manager.py:86-90 |
| ON_MODIFY_SECONDARY_CHANCE | A(derive) | f64 | 4 | battle.py:2035 |
| ON_DAMAGE_HIT | A | PyVal(Int) | 243 | :716 |
| ON_HP_CHANGED | E | i32 (= -v, 被ダメ正) | 20 | status_manager.py:130, item_manager.py:360 |
| ON_FORCE_BERRY_TRIGGER / ON_BERRY_CONSUMED | E | () | 8/2 | item_manager.py:364,330 |
| ON_MOVE_KO | A | PyVal(Int) | 13 | :703,719 |
| ON_AFTER_ACTION_RESOLVED | E | () | 1 | turn_controller.py:472 |
| ON_TURN_END | - | () | 92 | turn_controller.py:530 (stop_if_winner) |
| ON_BEFORE_APPLY_AILMENT / ON_APPLY_AILMENT | E | AilmentId (NONE=偽) | 21/8 | ailment_manager.py:118,143 |
| ON_BEFORE_APPLY_VOLATILE / VOLATILE_START / VOLATILE_END | E | VolatileId | 13/12/8 | volatile_manager.py:87,114,147 |
| ON_BEFORE_MODIFY_STAT / ON_MODIFY_STAT | E | StatDelta | 22/6 | status_manager.py:156,185 |
| ON_PP_CONSUMED / ON_MODIFY_PP_CONSUMED | A | i32 | 5/18 | :841 / :827 |
| ON_MODIFY_DURATION | E | (FieldKey, i32) | 6 | field_manager.py:203,417 |
| ON_MODIFY_BIND_DURATION | A | (VolatileId, i32) | 1 | query.py:278 |
| ON_CHECK_WEATHER_ENABLED | - | bool | 3 | field_manager.py:349 |
| ON_CHECK_WEATHER_IMMUNE/FLOATING/HAZARD_IMMUNE/TRAPPED/NERVOUS/ABILITY_DISABLE/ITEM_CHANGE | E | bool | 1/8/1/13/2/1/105 | battle.py:818, query.py, ability_manager.py, item_manager.py:115 |
| ON_MODIFY_MOVE_TYPE / CATEGORY | A | TypeId / Category | 16/4 | move_executor.py:769,788 |
| ON_MODIFY_BASE_POWER | A | Option<i32> | 36 | :803 |
| ON_CHECK_HIT_SUBSTITUTE / CONTACT / CONTACT_REACTION | A | bool | 2/3/1 | :279,296; query.py:129,150 |
| ON_MODIFY_ACCURACY | A | Option<i32> (None=必中) | 26 | :198 |
| ON_GET_STAT_RANK | A | (i8 acc, i8 eva) | 6 | :210 |
| ON_MODIFY_BIND_DAMAGE | A | f64 | 1 | handlers/move_attack.py:2716 |
| ON_CALC_CRITICAL_RANK | A | i32 | 6 | :243 |
| ON_MODIFY_CRITICAL_RATE | A | f64 | 2 | :251 |
| ON_CALC_POWER/ATK/DEF/ATK_TYPE/DEF_TYPE/BURN/DAMAGE/PROTECT_MODIFIER | A | i32 (4096 基準) | 106/37/13/1/8/3/96/2 | damage.py |
| ON_CALC_ATK_RANK_MODIFIER / DEF_RANK | A | f64 (ランク倍率) | 1/3 | damage.py:406,452 |
| ON_CHECK_BYPASS_SCREEN | A | bool | 1 | context.py:171 |
| ON_CHECK_BYPASS_STATUS_GUARD / ON_CALC_DRAIN | E | bool / i32 | 1/1 | context.py:123 / handlers |
| 未使用: ON_BEFORE_ACTION, ON_CHECK_SUBSTITUTE, ON_PROTECT_SUCCESS, ON_END, ON_CALC_FINAL_DAMAGE_MODIFIER | | | 0 | EventId は確保のみ |

### 2.2 ハンドラ登録の写像 (`core/handler.py:29-68`)

`Handler` フィールド → 静的メタ `HANDLER_META[key]`:
```rust
pub struct HandlerMeta { pub event: EventId, pub source: SourceKind /*ability item move ailment volatile field*/,
    pub role: Role /*source target attacker defender*/, pub side: Side /*self foe*/, pub priority: i16,
    pub once: bool, pub skip_subject_check: bool, pub allow_fainted: bool, pub ignored_reasons: u8 }
```
- 既定値はサブクラスで異なる: `MoveHandler` は `skip_subject_check=True, allow_fainted_subject=True` (`handlers/move.py:13-40`)。codegen は**実体の Handler オブジェクトの属性**を読むので気にしなくてよい。
- 実測: `once` 使用 0 件、`ignored_disable_reasons` は `とくせいなし`(5)・`ぶきよう`(1) のみ、skip=move のみ。priority 範囲 -200..200。
- **HandlerKey = (event, Handler の等価類)**。Python `Handler` は frozen dataclass で `==` は全フィールド (func は同一性) 比較。`EventManager.off` は `(handler == h and subject == s)` の**全エントリ**を消す (`core/event_manager.py:111-129`)。異なる効果が等価な Handler を共有している例が実在する (例: volatile `check_trapped_not_ghost` を にげられない/ねをはる/バインド/そらをとぶ… が共有、`tick_weather` を各天候が共有、`tick_terrain`)。**ねをはる+バインド状態でバインドが解除されると、ねをはるの ON_CHECK_TRAPPED エントリも消える**のが jpoke の挙動。これを再現するため鍵は等価類単位で振る (§7.2)。
- 効果 → 登録リスト: `EFFECT_HANDLERS[kind][id]: &[(EventId, HandlerKey)]` (data.handlers の dict 順、list は要素順に展開)。

### 2.3 Registry (EventManager の状態)

```rust
#[derive(Clone)]
pub struct Registry {
    pub entries: ArrayVec<Entry, 96>,     // 全イベント共通の登録順リスト (on = push, off = retain)
    pub ev_count: [u8; N_EVENTS],         // 空振り判定用
}
#[derive(Clone, Copy)] pub struct Entry { pub ev: EventId, pub key: HandlerKey, pub subject: Subject }
```
- jpoke のイベント別リストの順序 = 「全体の登録順をイベントで絞ったもの」なので単一リストで同値。
- `register_effect(kind,id,subject)` = `GameEffect.register_handlers` (`model/effect.py`): **効果が `enabled()` でなければ何もしない**。有効なら `EFFECT_HANDLERS` を順に push。
- `unregister_effect` = 各 (ev,key) について `entries.retain(|e| !(e.ev==ev && e.key==key && e.subject==subject))`。有効/無効に関係なく実行。
- 登録単位と主体: 交代時 ability→item→ailment (`core/switch_manager.py:436-454`)、volatile 付与時 (`core/volatile_manager.py:111`)、技実行中のみ move (`core/move_executor.py:326,405`; 予備動作 `turn_controller.py:391-395`)、場は活性化時に **owner ごと** (天候・地形・global は Seat(0) と Seat(1) の 2 回, side は Seat(owner)) (`core/field_manager.py:98-122`)。
- 登録は**主体の現在の効果と独立**。例: `mon.item = Item(x)` を unregister なしで差し替えると旧ハンドラが残る (jpoke の挙動として保持)。ただし有効性判定 (§2.4-3) は現在の `subject.ability/item/ailment` を見る。

### 2.4 emit の厳密な意味論 (`core/event_manager.py:131-258`)

```text
emit(ev, ctx: Option<&mut C>, value, stop_if_winner=false):
 0. if reg.ev_count[ev]==0: return value                         # 高速路 (結果同値)
 1. list = [e for e in reg.entries if e.ev==ev]                   # スナップショット (コピー)
    if ev は DomainEvent: 並べ替えない (登録順)                     # :159-160
    elif len(list) > 1: 安定ソート key=(meta.priority, -calc_effective_speed(subject_mon(e)))  # :205-223
        - key は list の各要素について先頭から順に 1 回ずつ計算 (Python sorted の仕様)
        - 同 key は登録順 (安定)。**RNG は使わない**
 2. for e in list:
      c = ctx があればそれ (全ハンドラで同一オブジェクト, 変更は後続と呼び出し元に見える)
          なければ build_ctx(e): mon = subject_mon(e); side==foe なら mon = foe(mon);
                                role==target なら EventCtx{target:mon} それ以外 EventCtx{source:mon}   # :194-203
      if !valid(e, c): continue
      r = dispatch(e.key, battle, c, value)
      if meta.once: reg.off(ev, e.key, e.subject)                 # 未使用だが実装
      value = r.value
      if r.stop: return value
      if stop_if_winner && battle.winner.is_some(): break
 3. return value
```
`valid(e, c)` (`:225-258`) — **この順で**:
1. `!skip_subject_check` かつ `subject_mon(e) != c.resolve_role(role, side)` → 偽。
2. `!allow_fainted` かつ `resolve_role(...)` が Some かつ瀕死 → 偽。
3. source 種別: ability → `subject.ability.enabled_ignoring(ignored)`、item → 同 item、ailment → `subject.ailment.id != NONE` (`is_active`)。volatile/move/field は判定なし。

`resolve_role(role, side)` (`core/context.py:45-86`): `mon = ctx.<role>`; mon が Some かつ side==foe なら「mon が actives に無ければ None、あれば foe(mon)」。
`subject_mon(e)`: Mon ならそれ、Seat(i) なら `states[i].active` (None なら jpoke は assert 失敗 = Rust は panic)。
`calc_effective_speed(mon)` (`core/speed_calculator.py:56-92`): `mon ∈ computing_speed` なら `stats.spe` を返す。そうでなければ集合に入れて `emit(ON_CALC_SPEED, E{source:mon}, stats.spe)` (Domain なので未ソート)、終了時に外す。
**実装上の許可**: 1 回の emit 内で同一 subject の速度をキャッシュしてよい (ON_CALC_SPEED と、その中で呼ばれうる ON_CHECK_WEATHER_IMMUNE/ENABLED のハンドラは純粋。debug ビルドで「RNG 呼び出し数・ログ seq が変化しない」ことを assert)。
**スナップショットの帰結** (再現必須): emit 中に解除されたハンドラも同じ emit 内では (valid なら) 実行される。emit 中に登録されたハンドラは実行されない。

### 2.5 静的ディスパッチ (codegen)

`gen_events.rs`: イベントごとに ZST と trait 実装。
```rust
pub trait EventSig { const ID: EventId; const DOMAIN: bool; type Ctx: CtxRoles; type Val;
    fn dispatch(key: HandlerKey, b: &mut Battle, c: &mut Self::Ctx, v: Self::Val) -> HR<Self::Val>; }
pub struct OnCalcPowerModifier;  // impl EventSig { ID=..., Ctx=AttackCtx, Val=i32 }
```
`gen_dispatch.rs`:
```rust
fn dispatch_on_calc_power_modifier(key: HandlerKey, b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    match key.0 {
        412 => crate::handlers::ability::かたいツメ_modify_power(b, c, v),
        413 => crate::handlers::lambdas::λ_あなをほる_ON_MOVE_CHARGE(b, c, v),
        ...
        _ => unported(b, key, v),          // 未移植 → b.unsupported=true, 値素通し (§8.3)
    }
}
```
呼び出し側 API: `b.emit::<OnCalcPowerModifier>(Some(&mut ctx), 4096)`、ctx なしは `b.emit_noctx::<OnTurnEnd>((), true)`。emit 本体は汎用 1 実装 (`event/emit.rs`)。
高速路: `ev_count` 1 回の比較で抜ける (jpoke 計測で emit の 91% が空振り)。候補 1 件ならソートなし。候補は `SmallVec<[Entry;16]>`。

---

## 3. ターン進行

### 3.0 方策 (コマンド決定) の扱い

jpoke は割り込み交代・瀕死交代の交代先をターン途中で `player.choose_command(build_observation(...))` で同期的に問い合わせる (`core/command_manager.py:187-228`)。Rust は
**[§12 で訂正]** 方策は `step` の引数ではなく `Battle.policies: [SwitchPolicy; 2]` (Clone 可能な enum: `FirstLegal | FallbackCopy | SharedRandom | Scripted(..) | External(Arc<dyn Fn(&Battle,u8)->Command>)`) に持たせる。ハンドラ経由でも方策に到達するため (`handlers/item.py:2198` レッドカード, `move_attack.py:2071`, `move_status.py:189` が `run_switch_at` → `_process_events_after_switch` → `resolve_pending_interrupts` → `run_interrupt_switch` → `choose_command`)。
(旧記述)
```rust
pub trait SwitchPolicy { fn choose_switch(&mut self, b: &Battle, seat: u8) -> Command; }
```
を `step` に渡す。`resolve_command_at("switch")` 相当は (a) 各席の `last_available` を更新 (`:209`)、(b) `required_command_type` 設定、(c) policy 呼び出し、の順を守る (a/b は観測・検証に影響)。探索内の既定方策は §9.3。

### 3.1 start (`core/turn_controller.py:133-152`)
```
turn=0; selection(各席の selected を設定; jpoke は choose_selection。Rust は引数)
log(seat0, GAME_STARTED)
run_initial_switch:  for 席0,1: _switch_in(state, selection[0])  # 登録 ability→item→ailment, SWITCHED_IN ログ
                     emit_noctx(ON_SWITCH_IN)                      # ctx なし: 全 ON_SWITCH_IN を優先度+速度でソート (switch_manager.py:229)
                     override_ejectpack_interrupt(EJECTPACK_ON_START)
run_interrupt_switch(EJECTPACK_ON_START)
```

### 3.2 step (`core/battle.py:1260-1300`, `core/turn_controller.py:162-204`)
前提 `is_new_turn()` (= どの席も interrupt なし)。コマンド検証 `validate_command_at` (`core/command_manager.py:234-250`)、`use_command_snapshot=false`。
```
_begin_turn: turn += 1; if is_new_turn: action_order.clear(); 各席 reset_turn_state (has_switched/switched_in_by_faint/last_move_succeeded, active.mem_turn)
reserve: 席0, 席1 の順に reserved.push(cmd)     # jpoke は dict 順 = players 順
switch_phase → resolve_action_order → terastal → megaevolve → before_move → move_phase → end_phase → discard_stale
```
**switch_phase** (`:242-297`):
```
order = [index_of(m) for m in resolve_speed_order()]       # RNG①: 両 active の calc_speed_order_key が全て等しい時のみ shuffle(=randbelow(2) 1 回)
for idx in order:
   if winner: break
   ip = EJECTPACK_ON_SWITCH_idx
   if is_new_turn():
       if !has_switched && next_command.is_switch: action_order.push(idx); cmd=pop; run_switch_at(idx, team[cmd.index])
       override_ejectpack_interrupt(ip)
   run_interrupt_switch(ip)
discard_stale_commands
```
`calc_speed_order_key(m)` = `emit(D:ON_CHECK_SPEED_REVERSE, E{source:m}, calc_effective_speed(m))` (`core/speed_calculator.py:94-119`)。`resolve_speed_order` は速度降順の安定ソート (同値なら actives 順 = 席順)。**全員同値の時だけ shuffle** (`:149-165`)。

**resolve_action_order** (`core/speed_calculator.py:167-237`, `turn_controller.py:299-307`): is_new_turn の時のみ。has_switched の席を除き、各席で `(priority=emit(D:ON_MODIFY_MOVE_PRIORITY, A{att,def=foe,move}, move.priority), back_tier=emit(D:ON_CALC_BACK_TIER, A{att, def=None, move}, 0), speed_key)`。この 3 つの計算順は席ごとに speed_key → priority → back_tier。`move = resolve_move_at(idx, next_command)` (**FORCED/STRUGGLE は新規 Move**)。降順安定ソート後、同一 key グループごとに `shuffle(group)` (RNG②: グループ長 2 なら randbelow(2) 1 回、長さ 1 は消費なし)。結果を `actives.index(mon)` で action_order に追記。

**terastal** (`:309-328`): action_order 順、予約ありかつ `cmd.is_terastal && can_terastallize` → `is_terastallized=true`、log TERASALLIZED、`emit(ON_TERASTALLIZE, E{source})`。
**megaevolve** (`:330-367`): 同順、`is_megaevol && can_megaevolve` → unregister ability → `megaevolve()` (set_form + 既定特性) → register ability → log MEGA_EVOLVED → `emit(ON_ABILITY_ENABLED, E{source})`。ループ後 `resolve_pending_interrupts(EJECTPACK_ON_AFTER_MEGAEVOLVE)` → discard_stale。
**before_move** (`:369-395`): 同順、`cmd.is_move && !fainted` → move を解決し **一時登録** → `emit(ON_BEFORE_MOVE, E{source})` → 解除。
**move_phase** (`:426-501`):
```
for idx in action_order:
   if winner: break
   if states[idx].has_switched: continue
   acted=false
   if is_new_turn():
      cmd=pop; att=active; if att.fainted: continue
      run_move(att, resolve_move_at(idx, cmd)); acted=true
      if winner: break
   resolve_action_interrupts(idx)      # EJECTBUTTON → EMERGENCY → PIVOT → override(EJECTPACK_ON_AFTER_MOVE_idx) → それ
   if acted && winner.is_none():
      emit(ON_AFTER_ACTION_RESOLVED, E{source:att})
      if winner.is_none(): resolve_action_interrupts(idx)
discard_stale
```
**end_phase** (`:503-552`):
```
if is_new_turn() && winner.is_none():
    begin_deferred_winner_log; emit_noctx(ON_TURN_END, stop_if_winner=true); end_deferred_winner_log
    override_ejectpack_interrupt(EJECTPACK_ON_TURN_END)
late_field_activation = true:
    run_interrupt_switch(EMERGENCY); run_interrupt_switch(EJECTPACK_ON_TURN_END); run_faint_switch()
late_field_activation = false
```
ON_TURN_END の処理順 (どく・やけど・天候・場のカウント・きのみ等) は**全てハンドラの priority と主体速度**で決まる (固定の順序表はない)。

### 3.3 交代 (`core/switch_manager.py`)
- `run_switch_at(idx,new,emit=true)` (`:70-139`): `fainted_switch = interrupt==FAINTED`; interrupt=NONE; baton 取得・クリア; old があれば `_switch_out(old)`; `_switch_in`; `switched_in_by_faint`; バトン: boosts 上書き (差分があれば STAT_CHANGED ログ)・volatile を挿入順に apply (とくせいなし の除外条件 `:125-132`); `emit` なら `emit(ON_SWITCH_IN, E{source:new})` → `resolve_pending_interrupts(EJECTPACK_ON_AFTER_SWITCH)`。
- `_switch_out` (`:375-400`): `emit(ON_SWITCH_OUT, E{source})` → switching_out=Some → `remove_all_volatiles` (挿入順に remove, 各々 ON_VOLATILE_END) → switching_out=None → unregister ability/item/ailment → `reset_on_switch_out` → log SWITCHED_OUT。
- `_switch_in` (`:360-373`): active=team.index, has_switched=true, `reset_on_switch_in` (revealed, mem_switch クリア), register ability→item→ailment, log SWITCHED_IN。
- `resolve_pending_interrupts(flag)` (`:157-216`): EJECTPACK_REQUESTED があれば override(flag)+run_interrupt_switch(flag)、EMERGENCY があれば run_interrupt_switch(EMERGENCY)、どちらも無くなるまで反復。
- `run_interrupt_switch(flag, each=true)` (`:234-295`): 席 0→1 で interrupt==flag の席について、アイテム消費を要する flag はアイテム一致を確認 (不一致なら NONE にして skip)・consume_item → 予約に交代コマンドがあれば pop、無ければ policy → run_switch_at(…, each)。`each=false` (瀕死交代) なら全交代後に `resolve_speed_order()` 順 (RNG①相当の shuffle 可能性あり) で交代した席だけ `emit(ON_SWITCH_IN)`、最後に resolve_pending(EJECTPACK_ON_AFTER_SWITCH)。
- `run_faint_switch` (`:297-358`): `judge_winner()` 済みなら return; has_interrupt でなければ瀕死 active の席に FAINTED; FAINTED 席を `run_interrupt_switch(FAINTED,false)`, EMERGENCY 席を `run_interrupt_switch(EMERGENCY)`; 再帰。
- `override_ejectpack_interrupt(flag)` (`:402-434`): REQUESTED が 1 席以下ならその席に flag。2 席なら `resolve_speed_order()` (RNG①可能性) 順で最初の席に flag、他は NONE。

### 3.4 技実行 `run_move` (`core/move_executor.py:298-405`)

RNG 消費点を **[R]** で示す。
```
reset mx 監視フラグ                                   # 入れ子でもリセットされる
ctx = A{attacker, defender=foe(attacker), move}
move = emit(ON_MODIFY_MOVE, ctx, move); None なら return       # アンコール等
if move.pp==0 && !attacker.mem_turn.sleep_talk_active: move = わるあがき(一時)
ctx.mv = move; register(move, attacker)
run_move_depth += 1
try:
  emit(ON_SETUP_MOVE)                                            # かたやぶり: 相手特性に disabled 理由付与
  ctx.mv.ty = emit(ON_MODIFY_MOVE_TYPE, 新A, data.type)
  ctx.mv.category = emit(ON_MODIFY_MOVE_CATEGORY, 新A, mv.category)
  ctx.mv.base_power = emit(ON_MODIFY_BASE_POWER, ctx, mv.base_power)
  mx.action_success = emit(ON_TRY_ACTION, ctx, true)              # [R] まひ 0.125 / こおり解凍 0.25 / こんらん 1/3 (+自傷 roll_damage [R]) / ねむり …
  if action_success:
     consume_pp (§下)
     if depth==1: attacker.selected_move = mv.id
     emit(ON_BEGIN_MOVE)
     execute_move
finally:
  depth -= 1; mv.reset()
  overall = action_success!=Some(false) && move_success!=Some(false) && move_applied!=Some(false) && !move_missed
  attacker.mem_switch.failed_or_immobile = !overall; acted = true; states[seat].last_move_succeeded = overall
  emit(ON_END_MOVE); emit(ON_TEARDOWN_MOVE); unregister(move, attacker)
```
**consume_pp** (`:809-841`): revealed=true; `v = forced_continuation ? 0 : emit(ON_MODIFY_PP_CONSUMED, ctx, 1)`; `pp = max(0, pp-v)`; v>0 なら pp_consumed_moves に追加・pp_consumed_move 更新; log PP_CONSUMED{move,value:v}; `emit(ON_PP_CONSUMED, ctx, pp)`。
**execute_move** (`:466-646`):
```
if !emit(ON_MOVE_CHARGE, ctx, true): return
mx.move_success = emit(ON_TRY_MOVE_1, ctx, true)
if !move_success:
   if ctx.blocked_by_protect: deferred{ emit(ON_PAY_HP); emit(ON_MOVE_END) }; return
   if ctx.missed_hidden_target: move_missed=true; emit(ON_MISS); emit(ON_MOVE_END); return
   emit(ON_MOVE_END); return
deferred_begin
  emit(ON_PAY_HP)
  if mv.target==foe && defender.fainted: log MOVE_FAILED(相手がいない); move_success=false; emit(ON_MOVE_END); return
  if mv.is_attack && calc_def_type_modifier(ctx)==0: log MOVE_IMMUNED(タイプ無効); move_success=false; ON_MOVE_END; return
  move_success = emit(ON_TRY_MOVE_2, ctx, true); 偽なら ON_MOVE_END; return
  if powder && defender くさ && defender.ability.name()!=そうしょく: log; move_success=false; ON_MOVE_END; return
  attacker.last_move = mv; if !non_negoto: battle.last_used_move = mv.id
  if emit(ON_CHECK_REFLECT, ctx, false): log MOVE_REFLECTED; swap(attacker, defender)
  hit_count = resolve_hit_count                    # [R] (min,max)==(2,5): random() 1 回 (閾値 .375/.75/.875/1.0)
                                                   #     その他 min<max: randint(min,max)。max<=1 or min==max: 消費なし
                                                   #     → emit(ON_MODIFY_HIT_COUNT) は RNG 後 (スキルリンクでも消費する)
  ctx.hit_count = hit_count; was_asleep = attacker ねむり
  each = emit(ON_MODIFY_HIT_CHECK_EACH_TIME, ctx, flag check_hit_each_time)
  for i in 1..=hit_count:
     ctx.hit_index = i; mv.base_power = hit_power(i)    # power_sequence or (base_power=data.power にして ON_MODIFY_BASE_POWER 再評価し元に戻す) (:145-171)
     mx.move_power = mv.base_power
     if mv.accuracy.is_some() && (i==1 || each) && !check_hit(ctx):   # [R] §3.5
         move_missed=true; log MOVE_MISSED; emit(ON_MISS); break
     mx.move_applied = emit(ON_BEFORE_APPLY_MOVE, ctx, true); 偽なら return   # ★ON_MOVE_END を発火しない (jpoke TODO :620-628 を再現)
     execute_hit(ctx)
     if defender.fainted || attacker.fainted: break
     if !was_asleep && attacker ねむり: break
  emit(ON_MOVE_END)
deferred_end
```
**execute_hit** (`:648-725`):
```
if category==status: execute_status_hit; return
critical = fixed_damage ? false : check_critical(ctx)          # [R] 必ず random() 1 回 (下)
if critical: log CRITICAL_HIT
damage = roll_damage(att, def, mv, critical)                    # [R] damage_roll==Normal の時のみ random() 1 回
damage = emit(ON_MODIFY_MOVE_DAMAGE, ctx, damage)
deferred{
  actual = -modify_hp(def, -damage, source=att, reason=move_damage)
  emit(ON_HIT, ctx, Int(actual))                                # [R] 反動・吸収・追加効果の一部
  if actual<=0: if def.fainted: emit(ON_MOVE_KO, ctx, actual); return
  def.mem_turn.hits_taken += 1
  def.mem_turn.last_damage_taken = (actual, physical if category==physical||flag physical_damage else special)
  emit(ON_DAMAGE_HIT, ctx, Int(actual))                         # [R] 追加効果 (resolve_secondary_chance → chance<1 なら random())
  if def.fainted: emit(ON_MOVE_KO, ctx, actual)
  if att.active_tera_type()==ステラ: stellar_boosted_types |= mv.ty
}
```
**execute_status_hit** (`:727-753`): `r = emit(ON_STATUS_HIT, ctx, Bool(true))`; `!r.truthy()` なら move_success=false、**直前ログが MOVE_FAILED でなければ** MOVE_FAILED を記録 (ログ有無に関係なく `log.last_code` で判定, §5)。

### 3.5 命中・急所・ダメージ乱数
- **check_hit** (`:173-220`): `test.accuracy` が Some → `100*random() < acc` [R]。`accuracy None` → true。`acc = emit(ON_MODIFY_ACCURACY, ctx, acc)`; None → true。`ranks = emit(ON_GET_STAT_RANK, ctx, (att.boosts[acc], def.boosts[eva]))`; `acc = int(acc * hit_rank_modifier(a,e))` (f64, `clamp(a-e)`; >0: `(3+d)/3` else `3/(3-d)` `:30-36`); **`accuracy_fix_threshold` が Some かつ acc>=thr → true (RNG 消費なし)**; else `100.0*random() < acc as f64` [R]。
- **check_critical** (`:222-259`): `critical_mode==Always` → `rank=clamp_critic(crit_ratio)`, `random() < CRIT_RATES[rank]` [R]。通常: `rank = clamp_critic(emit(ON_CALC_CRITICAL_RANK, ctx, crit_ratio))`; `rate = emit(ON_MODIFY_CRITICAL_RATE, ctx, CRIT_RATES[rank])`; `random() < rate` [R]。`CRIT_RATES=[1/24,1/8,1/2,1]` (f64)。
- **roll_damage** (`core/damage.py:173-211`): Average → `round_half_down(sum/16)` (f64); Max/Min; Normal → `idx=min(int(random()*16),15)` [R]。
- 状態異常: `apply_ailment(..ねむり, count=None)` は**付与可否判定より前に** `count = random()<1/3 ? 2 : 3` [R] (`core/ailment_manager.py:85-86`)。こんらん付与 `randint(2,5)` [R] (`core/volatile_manager.py:179`)。
- ハンドラ内: `random()` 39 箇所, `choice` 13, `randint` 5, `shuffle` 2 (handlers/*.py)。`random.choice(list)` は `list[randbelow(len)]`。
- `option.effect_chance_threshold`: `chance < thr` なら 0.0 (`core/battle.py:2036-2039`)。`test.secondary_chance` が Some ならそれを返し ON_MODIFY_SECONDARY_CHANCE を発火しない。

### 3.6 HP・ランク・状態・場の基本操作
- **modify_hp(target, v | r, source, reason)** (`core/battle.py:1400-1438` → `core/status_manager.py:49-134`): r 指定時 `raw=int(max_hp*r)`、r>0 → `max(1,raw)`、r<0 → `min(-1,raw)`。v==0 → 0 を返す (イベントなし)。`ctx=E{source,target,hp_reason}`; reason==poison → `v=emit(ON_MODIFY_POISON_DAMAGE)`; v>0 → `emit(ON_MODIFY_HEAL)`; v<0 → `emit(ON_MODIFY_NON_MOVE_DAMAGE)` (move_damage でも発火する); clamp 適用; v≠0 なら HP_CHANGED ログ; v<0: 瀕死なら `judge_winner()`・ally_fainted_turn・total_fainted_count+1; reason∈{recoil,fixed_recoil} → hits_taken+1; `emit(ON_HP_CHANGED, ctx, -v)`; `flush_winner_log()`。
- **judge_winner** (`core/turn_controller.py:68-91`): 決着済みならそれ。`tod_score` が 0 の席があれば (席 0 優先で) 敗者決定、pending_winner_log 設定。flush は deferred_depth==0 の時のみ GAME_WON→GAME_LOST を記録。
- **modify_stats(target, StatDelta, source, reason)** (`core/status_manager.py:136-192`): `stats=emit(ON_BEFORE_MODIFY_STAT, E{target,source,stat_reason}, stats)`; 挿入順に `modify_stat` (clamp ±6) し実変化のみ収集; 変化あり → stat_lowered/raised フラグ, STAT_CHANGED ログ, `emit(ON_MODIFY_STAT, ctx, actual)`; なし → STAT_CHANGE_BLOCKED ログ。戻り値 actual (空=偽)。
- **ailment apply** (`core/ailment_manager.py:51-144`): fainted→偽; [R]ねむり count; 既存あり&&!overwrite→偽; 既存 uncurable→偽; 同名→偽; タイプ免疫 (`:146-165`, ふしょく例外) → AILMENT_PREVENTED; `name=emit(ON_BEFORE_APPLY_AILMENT)`; NONE→偽; 既存があれば AILMENT_REMOVED; unregister 旧; AILMENT_APPLIED; 置換; register; `emit(ON_APPLY_AILMENT)`。
- **volatile apply/remove** (`core/volatile_manager.py:51-171`): apply: fainted/重複→偽; `name=emit(ON_BEFORE_APPLY_VOLATILE)`; 偽なら直前ログが VOLATILE_PREVENTED でなければ VOLATILE_IMMUNE; APPLIED ログ→挿入→register→`emit(ON_VOLATILE_START, E{source:target}, name)`。remove: pop → deferred{ `emit(ON_VOLATILE_END)` → unregister → REMOVED ログ }。tick: count-1、0 で remove。
- **場** (`core/field_manager.py`): Exclusive.apply (`:183-222`): 同名→偽; 現在 active なら `_deactivate`; `(_,cnt)=emit(ON_MODIFY_DURATION, E{source}, (name,count))`; `_activate` (count 設定 → owner ごと register → FIELD_STARTED ログ → `emit_noctx(ON_FIELD_ACTIVATE, field)`); current 更新; change_version+1; `emit_noctx(ON_FIELD_CHANGE)`; `late_field_activation && ON_TURN_END ハンドラを持つ` なら即 tick_down。`_deactivate` (`:112-122`): count=0 → FIELD_ENDED → `emit(ON_FIELD_DEACTIVATE)` → unregister。天候は WEATHER_PRIORITY 比較 (`:354-362`)。Stackable.activate (`:285-317`)、Side.apply (`:401-433`)、swap_fields (`:435-479`, イベント・ログなし)。
- **ability/item 管理** (`core/ability_manager.py`, `core/item_manager.py`): disabled 理由の追加は登録を外さない (有効性判定で弾かれる)。change_ability は DISABLED→unregister→差替→register→ENABLED。

### 3.7 外部問い合わせ (`core/battle.py:1676-1832`)
`calc_damages / roll_damage / calc_move_power / calc_move_base_power` は `_prepare_move_for_query`: 関連イベント (MODIFY_MOVE_TYPE/CATEGORY/BASE_POWER, SETUP/TEARDOWN) のハンドラが一切無く技にもハンドラが無ければ素通し、そうでなければ move を一時登録 → ON_SETUP_MOVE → type → category → base_power → 計算 → ON_TEARDOWN_MOVE → 解除・reset。Rust も同一 (bot の `_switch_risks` が使用)。

---

## 4. ダメージ計算 (`core/damage.py`)

### 4.1 数値ヘルパ (`utils/math.py` → `fj-core/src/py.rs`)
```rust
pub fn round_half_down(v: f64) -> i64 { (v - 0.5).ceil() as i64 }        // :26-33
pub fn round_half_up(v: f64) -> i64 { (v + 0.5).floor() as i64 }         // :36-41
pub fn apply_modifier_half_down(v: i64, m: i64) -> i64 { (v * m + 2047) >> 12 }   // :44-54 (int 経路。算術右シフト=floor)
pub fn apply_modifier_half_down_f(v: f64, m: f64) -> i64 { round_half_down(v * m / 4096.0) }  // float 経路 (ハンドラが float を返す場合)
pub fn apply_fixed_modifier(v: i64, m: i64) -> i64 { floordiv(v * m, 4096) }      // :57-59  (負値は floor)
pub fn clamp_stats(v) = v.clamp(-6,6); clamp_critic(v) = v.clamp(0,3)
pub fn floordiv(a,b), pymod(a,b), trunc(f64)->i64, round_half_even(f64)->i64
```

### 4.2 パイプライン
```
calc_damages(att, def, mv, critical) -> [i64;16]:            # :73-171
  reset dmg 監視値
  if !mv.base_power: return [0]                               # 長さ 1 (Rust は ArrayVec<_,16>)
  ctx = 新 A{att, def, mv, critical}
  P = final_power(ctx); A = final_attack(ctx); D = final_defense(ctx)
  lf = int(att.level as f64 * 0.4 + 2.0)
  base = int((lf * P * A) as f64 / D as f64)                  # Python: int*int*int / int (真の除算)
  maxd = int(base as f64 / 50.0 + 2.0)
  if ctx.critical: maxd = round_half_down(maxd as f64 * 1.5)
  m_stab  = atk_type_modifier(ctx)            # emit ON_CALC_ATK_TYPE_MODIFIER
  m_type  = def_type_modifier(ctx)            # emit ON_CALC_DEF_TYPE_MODIFIER
  m_burn  = emit(ON_CALC_BURN_MODIFIER, ctx, 4096)
  m_dmg   = emit(ON_CALC_DAMAGE_MODIFIER, ctx, 4096)
  m_prot  = emit(ON_CALC_PROTECT_MODIFIER, ctx, 4096)
  floor1  = m_type * m_dmg > 0
  for i in 0..16:
     d = maxd * (85+i) / 100            # 整数 floordiv (非負)
     d = amhd(d, m_stab); d = amhd(d, m_type); d = amhd(d, m_burn); d = amhd(d, m_dmg); d = amhd(d, m_prot)
     if floor1 && d < 1: d = 1
```
- **final_power** (`:327-353`): `power = mv.base_power`; `m=emit(ON_CALC_POWER_MODIFIER, ctx, 4096)`; `power=amhd(power,m)`; テラ底上げ (`:355-373`: active_tera_type==mv.ty かつ max_hits<=1 かつ priority<1 → `max(power,60)`); `max(1,power)`。
- **final_attack** (`:375-423`): イカサマ → def.stats.atk & def の atk ランク; ボディプレス → att.def; else physical→atk, special→spa。`r = emit(ON_CALC_ATK_RANK_MODIFIER, ctx, rank_modifier_f64)`; critical → `r=max(r,1.0)`; `A = int(A as f64 * r)`; `m=emit(ON_CALC_ATK_MODIFIER, ctx, 4096)`; `A=max(1, amhd(A,m))`。
- **final_defense** (`:425-468`): `deals_physical_damage(att,mv)` (`core/query.py:168-178`) → def else spd。`r = emit(ON_CALC_DEF_RANK_MODIFIER, …)`; critical → `min(r,1.0)`; 以下同様 ON_CALC_DEF_MODIFIER。
- **atk_type_modifier** (`:213-257`): テラなし: 元タイプ一致 6144; ステラ: 元一致 (既ブースト 6144 / 初回 8192), 不一致 (既 4096 / 初回 4915); 通常テラ: 両一致 8192, 片方 6144; → emit。
- **def_type_modifier** (`:259-300`): mv.ty==ステラ && def テラ済 → emit(…, 8192)。`base=4096`; じめん: `is_floating(def)` (emit ON_CHECK_FLOATING) なら 0、そうでなければ ひこう を 1.0 扱い; def.types() の順に `base = int(base as f64 * rate)` (rate は type_chart の f64); → emit。**move_executor のタイプ無効判定 (§3.4) でも同関数を呼ぶ** (ON_CHECK_FLOATING・ON_CALC_DEF_TYPE_MODIFIER が発火する)。
- 補正値 (ハンドラの戻り) は i32 で 4096 基準。ハンドラ内の `apply_fixed_modifier` は floor。ハンドラが `int(value * 0.5)` 等の f64 演算をする箇所はそのまま f64 で書く (例 `handlers/item.py:138`, `handlers/move_attack.py:3108`)。

---

## 5. ログ (差分テスト用)

- **挙動に影響する部分は常時保持**: `LogSink { seq: u32, last_code: Option<LogCode>, entries: Option<Vec<EventLog>> }`。`last_code` は `execute_status_hit` (`core/move_executor.py:735-753`) と `volatile_manager.apply` (`core/volatile_manager.py:85-103`) が参照する。`seq` は「emit 前後でログが増えたか」の判定と純粋性 assert に使う。
- **全文ログ**: 実行時フラグ `Battle::set_logging(true)` で `entries` を有効化 (探索・sim_eval では無効、clone 時は空にできる = jpoke の `copy_logs=False`)。Vec は Option 内なので無効時は clone コスト 0。cargo feature `event-log`(既定 on) で型ごと外せるようにする。
- **EventLog** (`core/event_logger.py:24-66`): `{seq, turn: i32, idx: u8, code: LogCode, pokemon: Option<SpeciesId> (呼び出し時の mon.name = 現フォルム), payload: Payload}`。`idx`: add_event_log の source が int ならその席、Pokemon なら所属席 (`core/battle.py:1871-1885`)。
- **Payload** (`core/log_payload.py`): `Failure{move, reason}`, `HpChange{value, hp, max_hp, source: Option<SpeciesId>, internal_reason}`, `StatChange{stats: StatDelta, source, reason}`, `Ailment{ailment, source, reason}`, `Volatile{..}`, `Ability{ability, message}`, `Item{item}`, `ItemReveal{target,item}`, `Field{field, count}`, `MoveAction{move, value}`, `MoveReveal{..}`, `Terastal{ty}`。`display_reason` は Python では任意文字列 (特性名・"タイプ無効" 等) → `ReasonStr` = `enum { Static(&'static str) | Ability(AbilityId) | Item(ItemId) | Move(MoveId) | StatReason(..) }` で表現し、正規化時に文字列化。
- **正規化形式** (`tests/diff`): jpoke `EventLog.to_dict()` と同じ JSON (名前は日本語文字列)。Rust 側 `to_json()` は fj-data の names テーブルで変換。比較は step ごと: (1) ログ列、(2) 状態ダンプ (各ポケモン hp/ailment{id,count}/boosts/volatiles[(id,count,hp,move)]/ability{id,disabled}/item{id,disabled}/moves pp・場の count・winner・turn)、(3) RNG 状態指紋 `(index, crc32(mt))` (Python `random.getstate()` と Rust `Random::state()` で比較: 最初の RNG ずれを即特定)。
- **RNG トレース** (デバッグ): Rust feature `rng-trace` で各呼び出し `(method, args, result, label)` を記録。jpoke 側は `tests/diff/jpoke_hooks.py` で `battle.random` を記録用サブクラスに差し替え (jpoke リポジトリは変更しない)。label は Rust 側で呼び出し箇所に `rng!(b, "crit")` のように付与。

---

## 6. ハンドラ移植規約

### 6.1 配置と命名
- Python `jpoke/handlers/<mod>.py` の関数 → `fj-core/src/handlers/<mod>/…` に**同名の Rust 関数** (日本語識別子をそのまま使う。Python 識別子は NFKC 済み XID なので Rust 識別子としても有効。クレートに `#![allow(non_snake_case, uncommon_codepoints, mixed_script_confusables, confusable_idents)]`)。
- 大きいモジュール (ability/item/move_attack/move_status) はサブモジュールに行分割: 関数名の先頭文字の五十音行 (`a ka sa ta na ha ma ya ra wa`、英字・記号は `common.rs`)。`mod.rs` は全サブモジュールを `pub use x::*;` し、パスは `handlers::ability::<fn>` で平坦 (codegen はモジュールまでしか知らなくてよい)。
- 共通ユーティリティ (`handlers/move.py` の `modify_attacker_stats` 等, `_announce_ability_triggered` 等) は `handlers/common.rs` / 各 `common.rs`。
- データファイル内 lambda (move 22 件) は codegen が `handlers/lambdas.rs` に `λ_<技名>_<EVENT>` のスタブ (Python ソースを doc コメント) を生成し、実装者が本体を書く。
- 定数 (`_EFFECT_SPORE_AILMENTS` 等) は同名 `const`。

### 6.2 シグネチャ
```rust
pub fn <name>(b: &mut Battle, c: &mut <Ctx>, v: <Val>) -> HR<<Val>>
```
`<Ctx>`/`<Val>` はそのハンドラが登録されたイベントの型 (§2.1)。同じ Python 関数が値型の異なる複数イベントに登録されている場合は、`V: HandlerVal` ジェネリックにするか、codegen が出す型別ラッパ名 (`<name>__<EVENT>`) で個別実装する (codegen が衝突を一覧出力)。

### 6.3 書き換え規則
| Python | Rust |
|---|---|
| `HandlerReturn(value=v)` / `(value=v, stop_event=True)` | `HR::cont(v)` / `HR::stop(v)` |
| `ctx.attacker` / `ctx.source` | `c.attacker` (MonRef) / `c.source.unwrap()`。実体は `b.mon(r)` / `b.mon_mut(r)` |
| `battle.foe(mon)` | `b.foe(r)` (場に居なければ panic = jpoke ValueError) |
| `mon.ability.name` / `.base_name` | `m.ability.name()` (無効なら NONE) / `m.ability.id` |
| `mon.has_item(x, consider_enabled=True)` | `m.has_item(Some(x), true)` |
| `battle.random.random()` 等 | `b.rng().random()` / `.randint(a,b)` / `.choice_index(len)` / `.shuffle(&mut s)` — **呼ぶ位置・回数を変えない** |
| `battle.modify_hp(t, r=1/3)` | `b.modify_hp(t, HpDelta::Ratio(1.0/3.0), None, HpReason::None)` |
| `battle.modify_stats(t, {"atk": -1, "spe": 1}, ...)` | `b.modify_stats(t, &[(Stat::Atk,-1),(Stat::Spe,1)], ...)` (dict の順を保つ) |
| `battle.add_event_log(mon, LogCode.X, payload=...)` | `b.log(LogSrc::Mon(r), LogCode::X, Payload::…)` (無効時も seq/last_code 更新) |
| `if not x` (dict/list/None/0) | Python の truthiness を明示 (`is_empty()`, `== 0`, `is_none()`) |
| `int(a * 0.5)` | `(a as f64 * 0.5) as i64` |
| `ctx._xxx = ...` (動的属性) | `c.xxx = Some(..)` (§1.8 の 3 フィールド) |
| `try/finally` | 早期 return 経路でも後処理が走るよう構造化 (guard 関数 or 明示) |
| 例外を投げる箇所 | `panic!` (jpoke でもバグ扱い)。ただし `battle.foe` の ValueError を握りつぶしている箇所は `Option` で同値に |

### 6.4 例 1: 単純な補正 (`handlers/ability.py:509-513`)
```python
def あついしぼう_reduce_fire_ice(battle, ctx: AttackContext, value: int):
    if ctx.move.type in {"ほのお", "こおり"}:
        value = apply_fixed_modifier(value, 2048)
    return HandlerReturn(value=value)
```
```rust
pub fn あついしぼう_reduce_fire_ice(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if matches!(c.mv.ty, TypeId::ほのお | TypeId::こおり) { v = apply_fixed_modifier(v as i64, 2048) as i32; }
    HR::cont(v)
}
```
登録 (`data/ability.py`): `ON_CALC_ATK_MODIFIER, subject_spec="defender:self"` → codegen が HANDLER_META に `role=Defender, side=Self_, priority=100, source=Ability` を出す。実装者は登録を書かない。

### 6.5 例 2: 状態操作とログ (`handlers/ability.py:596-604`)
```python
def いかく_lower_foe_atk(battle, ctx: EventContext, value):
    source = ctx.source
    target = battle.foe(source)
    _announce_ability_triggered(battle, source)
    if target.has_volatile("みがわり"):
        return HandlerReturn(value=value)
    battle.modify_stats(target, {"atk": -1}, source=source, reason="いかく")
    return HandlerReturn(value=value)
```
```rust
pub fn いかく_lower_foe_atk(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let source = c.source.unwrap();
    let target = b.foe(source);
    announce_ability_triggered_mon(b, source);   // ability.revealed=true + ABILITY_TRIGGERED{ability: base_name}
    if b.mon(target).has_volatile(VolatileId::みがわり) { return HR::cont(v); }
    b.modify_stats(target, &[(Stat::Atk, -1)], Some(source), StatReason::いかく);
    HR::cont(v)
}
```
(`modify_stats` 内で ON_BEFORE_MODIFY_STAT → クリアボディ等、ON_MODIFY_STAT → かちき/まけんき が連鎖する。ON_SWITCH_IN 中の入れ子 emit は通常どおり動く。)

### 6.6 例 3: 乱数・問い合わせ・状態異常 (`handlers/ability.py:4029-4048`)
```python
def ほうし_maybe_inflict_ailment_on_contact(battle, ctx: AttackContext, value):
    if (not battle.query.is_contact_reaction(ctx) or ctx.attacker.has_type("くさ")
            or ctx.attacker.ability.name == "ぼうじん" or ctx.attacker.has_item("ぼうじんゴーグル")):
        return HandlerReturn(value=value)
    r = battle.random.random()
    ailment = next((a for threshold, a in _EFFECT_SPORE_AILMENTS if r < threshold), None)
    if ailment is None:
        return HandlerReturn(value=value)
    battle.ailment_manager.apply(ctx.attacker, ailment, source=ctx.defender)
    return HandlerReturn(value=value)
```
```rust
const _EFFECT_SPORE_AILMENTS: [(f64, AilmentId); 3] =
    [(0.09, AilmentId::どく), (0.19, AilmentId::まひ), (0.30, AilmentId::ねむり)];
pub fn ほうし_maybe_inflict_ailment_on_contact(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let att = c.attacker;
    // 短絡評価の順序を保つ (is_contact_reaction は emit を伴う)
    if !b.is_contact_reaction(c)
        || b.has_type(att, TypeId::くさ)
        || b.mon(att).ability.name() == AbilityId::ぼうじん
        || b.mon(att).has_item(Some(ItemId::ぼうじんゴーグル), false) {
        return HR::cont(v);
    }
    let r = b.rng().random();                                  // [R] 1 回
    let Some(a) = _EFFECT_SPORE_AILMENTS.iter().find(|(t, _)| r < *t).map(|x| x.1) else { return HR::cont(v) };
    b.apply_ailment(att, a, AilmentOpts { source: c.defender, ..Default::default() }); // ねむりなら内部でさらに [R]
    HR::cont(v)
}
```
注意: `has_type` は types() (テラ・上書き・追加/除去) を通す。`stop_event` の例は `ちからずく_disable_secondary_effect` (`handlers/ability.py:2586-2590`: 追加効果技なら `HR::stop(0.0)`)。ctx 動的属性の例は `いかりのこうら_boost_on_half_hp` (`:607-631`, `c.angershell_hp_before.get_or_insert(hp + v)`)。

### 6.7 テスト
各ハンドラに jpoke の対応テスト (`jpoke/tests/abilities/…` 等) から最小シナリオを移した Rust 単体テスト (手作りの Battle ビルダで 2 体・数ターン、1 テスト <1s)。加えて `tests/diff` のシナリオ差分 (同 seed で jpoke と全ログ一致)。

---

## 7. codegen (`tools/codegen`, jpoke venv で実行)

### 7.1 抽出対象 (import 時のデータを直接読む)
| 出力 | 元 | 内容 |
|---|---|---|
| `fj-data/gen/types.rs` `type_chart.rs` | `types.Type`, `data/type_chart.py` TYPE_MODIFIER | TypeId, `[[f64;N];N]` (欠損=1.0, `get` の既定) |
| `natures.rs` | `data/nature.py` NATURE_MODIFIER | `[f64;6]` |
| `species.rs` | POKEDEX (`data/models.py:9-23`) | name, types(1-2), abilities(先頭=既定), base[6], weight f64, pre_evolution, regulations |
| `learnsets.rs` | `PokemonData.learnset` + Pokemon.learnset のフィルタ (`model/pokemon.py:637-655`) | 合法手判定・bot の候補生成用 (CSR 形式) |
| `moves.rs` | MOVES (common_setup 済みの値) | type, category, pp, power(Option), accuracy(Option), priority, crit_ratio, target, multi_hit{min,max,check_hit_each_time,power_sequence}, flags(bitset u64, MoveFlag 順) |
| `abilities.rs` | ABILITIES | flags (AbilityFlag bitset) |
| `items.rs` | ITEMS | removable, fling_power, no_fling, power/damage_modifier_by_type (f64), mega_evolve map, regulations, is_berry (名前が「のみ」で終わる `model/item.py:36-38`) |
| `ailments.rs` `volatiles.rs` `fields.rs` | AILMENTS/VOLATILES/FIELDS, `data/field/*` | is_sleep, uncurable / forced / max_count, WEATHER_PRIORITY, 各 Literal 順 |
| `mega.rs` | `data/megaevol.py` MEGA_STONES, MEGA_POKEMONS, get_mega_base/forms | |
| `names.rs` | 全 ID | `&[&str]` と名前→ID (ソート済み配列二分探索 or phf) |
| `fj-core/event/gen_events.rs` | `enums/event.py` | EventId, EventSig 実装 (Ctx/Val は §2.1 表 = codegen 内の手書きマップ + probe 結果で検証) |
| `gen_handlers.rs` | 全効果の `data.handlers` | HANDLER_META, EFFECT_HANDLERS[kind][id] |
| `gen_dispatch.rs` | 同上 + Rust ソース走査 | イベント別 match (未移植は `unported`) |
| `handlers/lambdas.rs` (初回のみ) | lambda の `inspect.getsource` | スタブ |
| `docs/gen/handler_progress.md` | | 移植状況 (チャンピオンズ使用分を上に) |

チャンピオンズ優先度: `data/ps-champ-ja` の使用可能種族・learnset・`regulations` を集計し、HandlerKey ごとに「チャンピオンズで到達しうるか」を付与 (§8 の割当順)。

### 7.2 HandlerKey の振り方
`(event, Handler)` を Python の `==` (frozen dataclass: func 同一性 + 全フィールド) で同値類にまとめ、初出順に番号付け。lambda は個別。等価類が複数効果に跨るもの (実測 69 件、volatile 3・field 5 種を含む) を `docs/gen/shared_handlers.md` に出力 (§2.2 の off 意味論の根拠)。func の Rust パス = `handlers::<module 末尾>::<__name__>`。

### 7.3 識別子化
定数名は日本語名から: `(`→`_`, `)`→削除, `-`/空白/`・`/`'`→`_`, 先頭数字は `_` 前置 (`10まんボルト`→`_10まんボルト`)、NFKC 正規化、衝突は `_2` 付与。`names.rs` に元文字列。

### 7.4 検査スクリプト
- `probe_value_types.py`: jpoke の `EventManager.emit` をモンキーパッチし (fast-jpoke 側から)、fuzz 数千戦で `(event, type(value_in), type(result.value))` を集計 → §2.1 の値型と矛盾があれば失敗。PyVal 化が必要なイベントを確定する。また 4096 系補正で float が返る例が無いことを確認。
- `check_shared_handlers.py`: §7.2 の共有一覧と、**同一主体に同じ HandlerKey が二重登録される状況** (jpoke では 2 回発火する) の検出 (fuzz で `on()` 時に重複を記録)。Rust の Registry は重複も保持するので一致はするが、一覧は監視用に出す。

---

## 8. 作業分割 (Phase 2 / 3)

### 8.1 Phase 2 (コア) — 依存順
0. **契約 PR (指揮者)**: §1 の型定義・`EventSig`/`HR`/`PyVal`・`Battle` のメソッド署名 (本体 `todo!()`)・`py.rs`。以降の並列作業はこれに依存。 **完了** — 担当ファイルと関数一覧は [CONTRACT.md](CONTRACT.md)、訂正は §12。
1. 並列 (担当ファイルが重ならない):
   | ストリーム | 担当ファイル | 内容 | 検証 |
   |---|---|---|---|
   | P2-A 状態 | `state/*` | 構築 (add_pokemon/set_nature/set_evs/ivs)、stats、types()/weight()、reset 系、clone | 種族×性格×努力値の実数値を jpoke と全件突合 |
   | P2-B イベント | `event/*`, `tools/codegen/gen_events.py`, `gen_handlers.py`, `gen_dispatch.py` | Registry, emit, valid, build_ctx, dispatch 生成 | 合成ハンドラでの順序・stop・snapshot 単体テスト |
   | P2-C 計算 | `engine/damage.rs`, `engine/speed.rs`, `py.rs` | §4, §2.4 速度 | ハンドラなし素の技で calc_damages を jpoke と 1 万ケース突合 |
   | P2-D 進行 | `engine/{turn,move_exec,switch,command,query}.rs` | §3.1-3.4 | 差分テスト (ハンドラなし特性/道具) |
   | P2-E 管理 | `engine/{status,ailment,volatile,item,ability,field}.rs` | §3.6 | 単体 + 差分 |
   | P2-F ログ/差分 | `log/*`, `tests/diff/*` | §5、jpoke フック、RNG 指紋 | ハーネス自体のテスト |
2. 統合: 素の技 (handlers 無しの攻撃技) + 状態異常 ailment 8 種 + 天候/場の tick (field.py の tick 系のみ先行移植) で `tests/diff` 全一致。

### 8.2 Phase 3 (ハンドラ) — ファイル所有
**実運用の担当は [PHASE3.md](PHASE3.md) (champions 作業量で再配分: field/ailment は H-it、行の割当も変更)。下表は原案。**

| ストリーム | 所有ファイル (これ以外は編集禁止) | 規模 (関数) |
|---|---|---|
| H-ab1/2 | `handlers/ability/{a,ka,sa,ta}.rs` / `{na,ha,ma,ya,ra,wa}.rs` (+`ability_paradox.rs` は ab1) | 370+4 |
| H-it | `handlers/item/*` | 206 |
| H-ma1/2 | `handlers/move_attack/{前半行}` / `{後半行}` | 429 |
| H-ms1/2 | `handlers/move_status/{前半行}` / `{後半行}` + `lambdas.rs` は ms1 | 269 + 22 |
| H-vf | `handlers/volatile.rs`, `handlers/field.rs`, `handlers/ailment.rs` | 132+60+9 |
| 共通 | `handlers/common.rs`, `*/common.rs` は**指揮者のみ** (追加要望は依頼) | |
- 生成物 (`gen_*.rs`, `names.rs`) は codegen 再実行でのみ更新 (誰も手編集しない)。`gen_dispatch` は Rust ソースを走査して移植済み関数を拾うので、各自は関数を足して codegen を回すだけ。衝突しうるのは生成物だけ → 統合時に指揮者が再生成。
- 順序: チャンピオンズ到達可能 HandlerKey を先 (codegen の progress 表順)。ON_TURN_END/ON_SWITCH_IN 系 (順序が効く) は早めに差分で固める。
- 各ストリームの DoD: 担当関数の単体テスト + 該当効果を含む diff シナリオ一致 + `cargo clippy` 警告なし。

### 8.3 未移植ハンドラの扱い
`unported(b, key, v)`: `b.unsupported = true` を立て値素通し。debug ビルドは panic オプション。Python 層は `unsupported` を見て sim_eval の「評価不能」に回す (bot の既存方針 `party/sim_eval.py` の unevaluable と整合)。チーム構築時に「チーム内の効果が全て移植済みか」を静的判定する `Battle::check_supported(team)` も提供。

---

## 9. 探索・sim_eval (Phase 4) と PyO3 (Phase 5)

### 9.1 poke-champ-bot が使う jpoke 機能 (全列挙)
`decision.py`:
- 構築: `Player.add_pokemon(name, nature, ability, item, moves, evs, ...)`, `Battle(me, opp, seed=0, terastal=False, mega_evolution=True, open_sheet=True, n_selected=n)`, `start()`, `get_team/get_active/opponent/index_of/state`。
- 盤面同期: `mon.hp = x` (直接代入, `decision.py:296-303`), `set_ailment`, `modify_stats` (イベント発火あり), `mv.pp = x`, `set_weather/set_terrain/activate_side_field/activate_global_field`。
- 問い合わせ: `calc_damages(attacker, mon, mv)` (`_switch_risks :331-354`), `available_commands`。
- 探索: `_ProbePlayer(MinimaxPlayer)` (`decision.py:118-198`) の上書き: `_node_limit_reached` (締切で例外), `choose_selection`, `evaluate` (= HP 割合差 + `eval_extras` `:201-215`), `_score_command` (`blend_responses` `:218-229`: w>=1 で minimax), `configure_sim` (`damage_roll="average"`, `accuracy_fix_threshold=1`), `choose_command` (反復深化: depth=1..max_depth, `max_plies=depth`, `evaluate_commands`、時間見積 `elapsed + last*growth > time_limit` で打切、depth>=2 は締切超過で破棄)。結果は `_Decided` 例外で持ち出す (`battle.step()` 内の choose_command 呼び出しを利用)。
- 後処理 (Python のまま可): `penalize_risky_switches`, `_best`, `_move_value` (`:416-458, 546-561`)。
`party/sim_eval.py`:
- `JpokeSimulator.play` (`:553-586`): `Battle(p0, p1, seed, n_selected=3, terastal=False, mega_evolution=True)` → `play_out(max_turns)` → `winner`。
- `BotPolicyPlayer(MinimaxPlayer)` (`:445-505`): `max_plies=1`, `choose_selection`, `configure_sim` (上と同じ), `_has_estimate_opponent`, `estimate_opponent_team` = `fill_from_belief` (`:379-430`: 未公開技を 4 まで追加 revealed=False、未公開 item/ability を差替え (active はハンドラ付替え)、`set_nature(keep_ratio)`, `set_evs(keep_ratio)`)、`choose_command` (探索中は `fallback`; それ以外 `evaluate_commands` → 空なら fallback → action フェーズなら `_switch_risks`+`penalize_risky_switches` → `_best(tiebreak=_move_value)`)。
- `bot-full` (`party/bot_adapter.py`) は観測→BattleState 変換して decision を呼ぶ (読み取り: weather_manager.active, terrain_manager.current, global/side fields の count, boosts 等)。

### 9.2 jpoke の探索の正確な意味論 (再現対象)
- `TreeSearchPlayer` (`players/tree_search_player.py`): `choose_command` (`:221-232`) 再入時 `fallback`; `_best_command` (`:234-298`) トップは `_toplevel_commands` (`:363-396`: 自分=available_commands, 相手=観測スナップショット `last_available` のコピー + estimate 有効時は推定コマンドを末尾に追加 (重複除外) → filter)、内側は `phase=action` で両者の available_commands (`required_command_type="any"`); 最大スコアの手 (同点は先勝ち, 初期値 `my_commands[0]`, `-inf`)。`_score_commands` (`:300-329`) は自分の手順に評価、ノード上限で打切 (evaluate_commands では無効)。
- `MinimaxPlayer._score_command` (`players/minimax_player.py:19-50`): 相手手順に `sim = branch(battle)` → `configure_sim(sim)` → `sim.step({self:my, opp:opp})` → `nodes+=1` → `_evaluate_node` (決着 or plies<=1 → `evaluate`, それ以外 `_best_command(sim, plies-1)` のスコア) → min。
- **分岐の乱数** (`core/battle.py:503-545`): `branch(parent)`: `child.reseed_count = parent.reseed_count; parent.reseed_count += 1; child.seed = pyhash::reseed(parent.seed, parent.reseed_count)` (= `hash((seed, n)) & 0xFFFFFFFF`); `child.rng = Random(child.seed)`; `child.decision_rng = Random((child.seed+0x9E3779B9)&mask)`; ログ空。分岐順 (自分の手 外側 × 相手の手 内側、再帰は深さ優先) で reseed_count が進むので、**逐次実行なら jpoke と同一の探索結果**。
- 観測 (`core/observation_builder.py`): トップの `battle` は `build_observation(observer)` の結果: clone (decision_rng は本体と共有) → 相手席を mask (`:95-125`: 全員 nature=まじめ・evs=0 (keep_ratio)・非テラなら tera_type=base_types[0] (open_sheet 除く)・未公開 ability (特性候補 2 以上の種族のみ)・item を NONE に (active は登録付替え)・未公開技を除去しコマンド添字を詰め替え・selected を revealed のみに・コマンドスナップショットを変換) → `use_command_snapshot=true` → 相手は stub (既定 `Player()` = 合法手の先頭)。Rust: `engine/observe.rs::build_observation(&Battle, seat) -> Battle`。
- 探索 sim 内の割り込み交代: 自分席 = `fallback` = **`sim.decision_rng` の複製から** `choice(available_commands)` (sim の decision_rng は進まない: 観測由来盤面の `build_observation` は `copy()` で decision_random を複製するため `core/battle.py:762-764`)。相手席 = stub = 先頭。トップレベル (本物の対戦) の fallback は共有 decision_rng を進める。

### 9.3 Rust 探索 API (fj-search)
```rust
pub struct SearchConfig {
    pub max_depth: u8,                 // 反復深化の上限 (bot ACTION_MAX_DEPTH)
    pub time_limit: Option<Duration>,  // None = 深さ 1 は必ず完走 (bot と同じ)
    pub growth: f64,                   // 次の深さの見積倍率 (DEFAULT_GROWTH)
    pub max_nodes: Option<u32>,
    pub sim_overrides: SimOverrides,   // configure_sim: { damage_roll: Some(Average), accuracy_fix_threshold: Some(1), effect_chance_threshold, critical_mode }
    pub aggregate: Aggregate,          // Minimax | Blend { w, win_value }   (OPP_WORST_WEIGHT / WIN_VALUE)
    pub eval: EvalWeights,             // { boost_w, status_w }  (EVAL_BOOST_W / EVAL_STATUS_W); 0 なら jpoke 既定 evaluate
    pub belief: Option<Belief>,        // estimate_opponent_team 相当 (fill_from_belief のネイティブ実装)
    pub parity: bool,                  // true: 逐次・jpoke と同一結果 / false: rayon 並列 (打切り無し時は同一)
}
pub struct SearchResult { pub scores: ArrayVec<(Command, f64), 24>, pub depth_done: u8, pub nodes: u64 }
pub fn evaluate_commands(b: &Battle, seat: u8, cfg: &SearchConfig) -> SearchResult;   // 観測構築を含む (b は本物の盤面)
```
- 評価関数 `eval::evaluate` = jpoke 既定 (`tree_search_player.py:83-97`: 決着 ±inf、`Σ hp/max_hp (非瀕死, get_team = 選出外含む team 全体)` の差) + `eval_extras`。
- **ネイティブで表現できない上書き**の逃げ道: `EvalFn::Python(PyObject)` — 葉評価だけ Python コールバック (葉でのみ GIL 取得、読み取り専用の軽量ビュー `PyBattleView` を渡す)。既定は使わない。
- 反復深化と締切: `_node_limit_reached` 相当を各ノードで判定し締切超過なら深さごと破棄 (depth>=2)。並列時は `AtomicBool` で全スレッド停止。

### 9.4 sim_eval (fj-search/sim_eval.rs)
```rust
pub struct BotPolicy { pub team: [Build; 6], pub selection: [u8; 3], pub belief: Belief, pub search: SearchConfig /*max_depth=1*/,
                       pub switch_ohko_penalty: f64, pub mega_bonus: f64, pub tiebreak: TiebreakTable }
pub fn play(p0: &BotPolicy, p1: &BotPolicy, seed: u32, max_turns: u32) -> Outcome;      // play_out 相当
pub fn play_many(jobs: &[(…)]) -> Vec<Outcome>;   // rayon。1 戦は単一スレッド・決定的
```
`BotPolicyPlayer.choose_command` を完全ネイティブ化: `evaluate_commands` → `_switch_risks` (calc_damages) → `penalize_risky_switches` → `_best` (MEGA_BONUS, `_move_value` tiebreak, 無効技除外, 全 -inf 時の最大打点) を Rust に移植 (bot の Python 実装 `decision.py:331-458, 546-561` と同値テストを bot 側に追加)。play_out 中の `start` の選出は引数。
性能メモ: `LazyRandom` で reseed した分岐の MT 初期化 (≈2µs) を初回使用まで遅延 (damage_roll=Average・命中固定の探索 sim では急所・追加効果判定まで RNG 不要のことが多い)。decision_rng はほぼ未使用なので必ず遅延。

### 9.5 PyO3 面 (fj-py, `python/fast_jpoke`)
全メソッドで `py.allow_threads`。名前は文字列 (日本語) で受け、内部で ID 化。
```python
import fast_jpoke as fj
t = fj.Team(); t.add_pokemon(name, nature="まじめ", level=50, ability="", item="", moves=[...], tera_type=None, evs={...}, ivs={...})
b = fj.Battle(t0, t1, seed=0, n_selected=3, terastal=False, mega_evolution=True, open_sheet=True, selections=([..],[..]))
b.start()
b.step(cmd0, cmd1); b.play_out(max_turns=100, policies=(p0, p1))   # policies: fj.BotPolicy | fj.FirstLegal | fj.Random
b.available_commands(seat) -> list[str]        # "MOVE_0" 等 (jpoke Command.name)
b.calc_damages(atk_ref, def_ref, move_name, critical=False) -> list[int]
# 盤面同期 (decision._probe 用)
b.set_hp(ref, hp)                 # 直接代入 (イベントなし) = mon.hp = x
b.set_pp(ref, slot, pp); b.set_ailment(ref, name); b.modify_stats(ref, {"atk": 1})
b.set_weather(name, count); b.set_terrain(name, count); b.activate_side_field(seat, name, count); b.activate_global_field(name, count)
# 参照・観測
b.get_team(seat) -> list[PokemonView]; b.get_active(seat); b.winner; b.turn; b.finished; b.weather; b.terrain; b.side_fields(seat)
# 探索
b.evaluate_commands(seat, fj.SearchConfig(max_depth=2, time_limit=1.5, growth=100.0, damage_roll="average",
                    accuracy_fix_threshold=1, opp_worst_weight=1.0, win_value=100.0, eval_boost_w=0.0, eval_status_w=0.0,
                    belief={...}, parity=True)) -> dict[str, float]
fj.sim_eval_many(jobs, threads=None) -> list[float]        # (team, opp_team, seat, seed, policy params)
# データ
fj.data.pokedex(name) / moves(name) / items / abilities / natures / type_effectiveness(atk, defs) / get_mega_base / get_mega_forms / learnset
b.event_logs(turn=None) -> list[dict]   # set_logging(True) 時。jpoke EventLog.to_dict 互換
```
互換層 `python/fast_jpoke/compat.py`: bot の `decision._probe` を「Battle 構築 → 同期 → `evaluate_commands`」に置換するアダプタ (`_Decided` 例外の仕組みは不要)。`party/sim_eval.JpokeSimulator` を `fj.sim_eval_many` に差し替える `FastSimulator` (同じ `Simulator` プロトコル)。

---

## 10. Lethal (Phase 6, 概要)
`core/lethal.py` の `calc_lethal` は独立した HP 分布計算 (`LethalHandler` 117 件, LethalEvent 6 種) で bot は未使用。Phase 6 で `lethal/` に移植 (分布は `BTreeMap<LethalState,u64>`、同じ codegen 方式で `LETHAL_HANDLERS`)。

---

## 11. リスク・未決事項
1. **Handler 等価類の共有と off 全削除** (§2.2): jpoke の挙動 (ねをはる+バインド等で他方の登録が消える) をそのまま再現する設計。jpoke 側のバグの可能性が高いので、上流へ報告するかは指揮者判断。修正された場合は codegen の鍵を (効果, Handler) に変えるだけで追従できる。
2. **動的型の値** (`PyVal`): ON_HIT/ON_DAMAGE_HIT/ON_STATUS_HIT/ON_MOVE_KO で bool/int/dict が混在 (`handlers/move.py:64-67` の isinstance 分岐)。probe で確定するまで該当イベントは PyVal。
3. **登録と現在効果の乖離**: unregister せずに効果を差し替える経路 (bot の `fill_from_belief` は付替えている) は jpoke の結果に合わせる。Rust API の `set_item/set_ability` は jpoke の同名 API と同じ手順のみ提供。
4. **ON_BEFORE_APPLY_MOVE 失敗時に ON_MOVE_END が出ない** (jpoke TODO `core/move_executor.py:620-628`) を再現する。jpoke が直したら追従。
5. **速度ソートのキャッシュ前提**: ON_CALC_SPEED 系ハンドラの純粋性に依存。debug assert で監視。
6. **f64 一致**: 体重 (`int(w*0.5*10)/10`)、性格補正、ランク倍率、`modify_hp(r=1/3)`、`int(acc*rank)`。Python と同じ演算順を守れば一致する (Rust f64 は IEEE754 で同じ)。`round()`(偶数丸め) を使う箇所 (`_apply_hp_policy` keep_ratio, bot `_scaled_hp`) に注意。
7. **PYTHONHASHSEED**: jpoke に set 反復順依存の箇所があると jpoke 自体が非決定的。差分テストは `PYTHONHASHSEED=0` 固定で実行し、2 種の hashseed で jpoke 同士が一致することを先に確認する。
8. **ActiveMove とスロットのミラー**: 実行中技のスロットを他ハンドラが読むケースの網羅は未確認 (grep: `for m in .*moves` 系)。差分で検出する。
9. **探索の並列化**: jpoke と同一結果を保証するのは逐次 (`parity=true`) のみ。並列は reseed_count を事前割当てするので打切りが無ければ同一、締切打切り時は異なる。
10. **bot の Python 側ロジック** (`_best`/`_move_value`/`fill_from_belief`) のネイティブ移植は bot リポジトリと二重管理になる。同値テストを bot 側 CI に置くことを提案。
11. `Pokemon.learnset` が `MOVES` 実装有無で変わる等、データ側のフィルタは codegen 時点で固定される (jpoke 更新時は再生成必須)。

---

## 12. 契約段階 (Phase 2 step 0) での訂正・決定

実装した契約 (crates/fj-core の型と署名) を正とする。ストリーム別の担当は [CONTRACT.md](CONTRACT.md)。
1. **ID 型** (§1.1): fj-data の英名 enum を使う (上記)。`Move`/`Species` は None 無し → `Option<Move>` (`selected_move`, `last_used_move`, `ItemState.move_name` 等)。
2. **イベント数**: `Event` は 94 (本書 §1.1 の 96 は誤り)。`EventId` (fj-core, `u8`) = DomainEvent 4 → Event 94 の順 (計 98)。fj-data の `EventKind` から `EventId::from_kind`。
3. **HandlerKey** (§2.2/§7.2): `(event 名, Handler)` を Python の `==`/hash でそのまま束ねて 1586 個 (宣言 1873)。`HANDLER_META[key]`、効果ごとの登録リスト `effect_handlers(EffectRef)`。生成は `tools/codegen/gen_core.py` (gen.py の Gen を再利用。§0/§7.1 の gen_events/gen_handlers/gen_dispatch.py の 3 本は 1 本に統合)。check.sh が `--check` を実行。
4. **ディスパッチ** (§2.5): `gen_dispatch.rs` はイベントごとに `pub fn <event小文字>(key, b, c, v) -> HR<V>`。gen_core が `handlers/<mod>{.rs,/*.rs}` の `pub fn` を走査し、`<name>__<EVENT>` → `<name>` の順に見つかった関数を呼ぶ。無ければ `unported`。jpoke `handlers/move.py` は `handlers::common` に写す (予約語回避)。
5. **lambda** (§6.1): fj-data が lambda を `func + HandlerArg::Volatile(x)` に解決済みなので `lambdas.rs` は作らない。`HandlerArg::Volatile` 付きハンドラは第 4 引数 `name: Volatile` を取る (例 `charge_into_volatile`)。等価類は lambda ごとに別キー (Python の同一性どおり)。
6. **ctx/値型** (§2.1): gen_core.py の `SIG` 表が正。全ハンドラの role が ctx 型に存在することを codegen で検査済み (`skip_subject_check && allow_fainted_subject` は resolve_role されないので除外)。ctx なしイベントは EventCtx。
7. **emit API**: `b.emit::<ev::X>(&mut ctx, v)` (Option ではない)、`b.emit_noctx::<ev::X>(v, stop_if_winner)`。
8. **効果状態** (§1.6): jpoke `Volatile` は ID enum と衝突するので `VolatileState`。無効化理由は `DisableReason` (10 値, fj-data) をビットにした `Disabled(u16)` (§1.6 の u8 では足りない)。
9. **方策** (§3.0): `Battle.policies` (上記)。`step(cmds)` は方策引数なし。
10. **Registry** (§2.3): `ArrayVec<Entry, 128>` (96 は余裕不足の恐れ)。
11. **fj-data**: `Type/Ability/Item/Volatile/Ailment/Field/Weather/Terrain` に `Default (= None)` を追加。
