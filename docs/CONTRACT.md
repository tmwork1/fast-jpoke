# Phase 2 契約: ストリーム別の担当ファイルと実装対象

DESIGN.md §8.1 step 1 の並列作業用。契約 (型・署名・生成表) は commit 済みで `cargo build --workspace` が通る。
各ストリームは**担当ファイルの `todo!()` を埋めるだけ**で他と衝突しない。設計判断の訂正は DESIGN.md §12。

## 共通ルール
- 型 (struct/enum のフィールド) と公開メソッドの署名は契約。変更が必要なら指揮者に依頼 (勝手に変えない)。
  例外: 自ファイル内の非公開ヘルパ追加、`todo!()` 本体の実装、doc の追記。
- `impl Battle` は全ファイル共通の名前空間。自ファイルで足すメソッドは非 pub の `fn` にするか、ストリーム固有の名前にする。
- 他ストリームの関数は署名どおり呼んでよい (相手が未実装なら実行時 `todo!` で落ちるだけでビルドは通る)。
  単体テストで他ストリームの未実装関数が要る場合は、テスト内で状態を直接組み立てて回避する。
- 各関数の doc に jpoke の `file:line` がある (起点 `jpoke/src/jpoke/`)。挙動の正は jpoke。RNG の呼び出し位置・回数を変えない。
- crate 先頭の `#![allow(unused_variables, unreachable_code, dead_code, …)]` (lib.rs) は契約段階用。Phase 2 統合時に外す。
- 生成物 (`crates/fj-core/src/event/gen_*.rs`, `crates/fj-data/src/generated/*`) は手編集禁止。`tools/codegen/gen_core.py` / `gen.py` を再実行。
- DoD: 担当関数の最小単体テスト (1 テスト <1s) + `bash scripts/check.sh` 通過 + commit。

## 契約 (指揮者所有, 編集禁止)
`lib.rs`, `state/enums.rs`, `state/refs.rs`, `event/value.rs`, `event/mod.rs` (EventSig), `engine/mod.rs` (HpDelta/AilmentOpts/DamageRolls),
`handlers/mod.rs` (unported/prelude), `handlers/common.rs`, `handlers/*/common.rs`, `handlers/*/mod.rs`, `contract_tests.rs`。

## P2-A 状態 — `state/{battle,player,pokemon,effects,field,memory,option}.rs`
- option.rs: `BattleOption::default` (`core/battle.py:81-112`)。
- effects.rs: `AbilityState::{new, reset_on_switch_out, reset_enable_state}`、`ItemState::{new, reset_on_switch_out, reset_enable_state, is_berry}`、
  `AilmentState::{new, reset_on_switch_out, tick}`、`VolatileState::{new, tick}`、`MoveSlot::{new, reset}`、`ActiveMove::{temp, from_slot, is_attack}`。
- pokemon.rs: `PokemonBuild::new`、`Pokemon::new` と全 `todo!` メソッド (reset 系 / set_level・nature・base・ivs・evs・stats / update_stats /
  hp_fraction / modify_hp_raw / modify_stat / rank_modifier / critical_rank / base_types・types_before_tera・types・has_type・weight /
  set_form / テラ・メガ / paradox_boost_active / set_moves・has_move・first_turn / has_item・has_ailment / sub_hp)。
- player.rs: `PlayerState::{new, reveal_sheet, reset_turn_state, bench, tod_score}`。
- battle.rs: `Battle::{new, copy, branch}` (reseed 規則 DESIGN §9.2)。
- 検証: 種族×性格×努力値の実数値を jpoke と突合、types()/weight() の上書き規則、branch の seed 列。

## P2-B イベント — `event/{ctx,registry,emit}.rs`, `tools/codegen/gen_core.py`, (新規) `tools/codegen/probe_value_types.py`
- ctx.rs: `impl CtxRoles for EventCtx / AttackCtx` (`resolve_role`, `core/context.py:45-86`)。
- registry.rs: `Registry::{on, off}`、`Battle::{register_effect, unregister_effect}`。
- emit.rs: `Battle::{emit, emit_noctx, build_ctx}` (DESIGN §2.4 の valid/ソート/スナップショット/stop/once/stop_if_winner)。
  ソート key の速度は `Battle::calc_effective_speed` (P2-C) を呼ぶ。
- handlers/mod.rs の `Battle::check_supported` 用に gen_core.py へ「移植済み HandlerKey 表」生成を追加 (この関数本体の実装も P2-B に許可)。
- gen_core.py: `SIG` 表 (ctx/値型) の検証 (probe)、イベント別所有ビットセット等の最適化は任意。
- 検証: 合成ハンドラ (テスト内で `Registry` に直接 push したエントリ + 移植済み関数) で順序・stop・snapshot・off 全削除。

## P2-C 計算 — `engine/{damage,speed}.rs`, `py.rs`
- damage.rs: `reset_damage_monitor`, `calc_damages`, `roll_damage`, `calc_atk_type_modifier`, `calc_def_type_modifier`,
  `calc_final_power`, `calc_final_power_ctx`, `can_apply_terastal_power_floor`, `calc_final_attack`, `calc_final_defense`,
  `query_calc_damages`, `query_roll_damage`, `query_move_base_power`, `query_move_power`。
- speed.rs: `calc_effective_speed`, `calc_speed_order_key`, `calc_move_priority`, `resolve_speed_order`, `resolve_action_order`。
- py.rs: 実装済み (必要なら追加)。
- 検証: ハンドラなし素の技で calc_damages を jpoke と 1 万ケース突合。

## P2-D 進行 — `engine/{turn,move_exec,switch,command,query,observe}.rs`
- turn.rs: `start`, `step`, `can_continue`, `finished`, `judge_winner`, `flush_winner_log`, `begin/end_deferred_winner_log`,
  `has_interrupt`, `is_new_turn`, `begin_turn`, `discard_stale_commands`, `run_switch_phase`, `resolve_action_order_phase`,
  `run_terastal_phase`, `run_megaevolve_phase`, `run_before_move_phase`, `resolve_action_interrupts`, `run_move_phase`, `run_end_phase`。
- move_exec.rs: `hit_rank_modifier`, `reset_move_monitor`, `is_nested_move_execution`, `run_move`, `resolve_hit_count`, `resolve_hit_power`,
  `check_hit`, `check_critical`, `check_hit_substitute`, `check_substitute_blocks_effect`, `check_hit_by_type`,
  `check_grass_type_powder_immunity`, `check_target_fainted`, `execute_move`, `execute_hit`, `execute_status_hit`,
  `resolve_move_type`, `resolve_move_category`, `resolve_base_power`, `consume_pp`,
  `set_active_move_{type,category,base_power}`, `active_move_pp`, `reset_active_move` (ActiveMove↔スロットのミラー)。
- switch.rs: `run_switch_at`, `process_events_after_switch`, `resolve_pending_interrupts`, `run_initial_switch`, `run_interrupt_switch`,
  `run_faint_switch`, `switch_in`, `switch_out`, `override_ejectpack_interrupt`, `register/unregister_handlers_on_switch_{in,out}`。
- command.rs: `available_switch_commands`, `available_action_commands`, `available_commands`, `is_struggle_only`, `resolve_move_at`,
  `resolve_switch_command` (`self.policies[seat]` を使う), `validate_command`, `can_use_megaevol`, `can_use_terastal`。
- query.rs: 全 `todo!` (`is_floating` 等。`query_move_category` は `PokemonQuery.resolve_move_category`)。
- observe.rs: `build_observation` (Phase 4 まで後回し可)。
- 検証: 差分テスト (ハンドラなし特性/道具の素の対戦)。

## P2-E 管理 — `engine/{status,ailment,volatile,item,ability,field}.rs`
- status.rs: `modify_hp`, `faint`, `modify_stats`, `transform`, `resolve_secondary_chance`。
- ailment.rs: `apply_ailment`, `can_apply_ailment_by_type`, `remove_ailment`, `tick_ailment`, `set_ailment`。
- volatile.rs: `apply_volatile`, `remove_volatile`, `remove_all_volatiles`, `apply_confusion`, `tick_volatile`, `set_volatile`。
- item.rs: `add/remove_item_disabled_reason`, `can_change_item`, `change_item`, `gain_item`, `remove_item`, `set_item`, `swap_items`,
  `take_item`, `consume_item`, `force_trigger_berry`。
- ability.rs: `register/unregister_ability_handlers`, `is_ability_change_blocked`, `change_ability`, `swap_ability`,
  `add/remove_ability_disabled_reason`。
- field.rs: 参照 (`raw_weather`, `weather`, `weather_for`, `terrain`, `field_count`)、共通 (`tick_down_field`, `activate_field_slot`,
  `deactivate_field_slot`, `field_has_turn_end_tick`)、天候・地形 (`apply/remove/tick_down_{weather,terrain}`)、
  全体・サイド (`activate/deactivate_global`, `apply_side`, `activate/deactivate_side`, `swap_side_fields`)、
  公開 API (`set_weather`, `set_terrain`, `activate_global_field`, `activate_side_field`)。
- 検証: 単体 + 差分。

## P2-F ログ/差分 — `log/{mod,payload}.rs`, `tests/diff/*`
- log/mod.rs: `LogCode::name`, `Battle::{log, set_logging, event_logs}`, `EventLog::to_json`。payload の文字列化 (ReasonStr → jpoke 文字列)。
- tests/diff: jpoke フック (`jpoke_hooks.py`: RNG 記録サブクラス差し替え、状態ダンプ)、RNG 指紋比較、first_divergence。
  Rust 側の状態ダンプ JSON 出力 (fj-py 経由が必要なら `crates/fj-py/src/` に追加してよい)。
- 検証: ハーネス自体のテスト。

## Phase 3 (ハンドラ) 向けメモ
- 署名: `pub fn <jpoke関数名>(b: &mut Battle, c: &mut <Ctx>, v: <Val>) -> HR<<Val>>`。`<Ctx>/<Val>` は `event::ev::<Event>` の型
  (gen_events.rs の doc に列挙)。値型が異なる複数イベントに登録された関数は `<name>__<EVENT名>` で個別定義。
- `use crate::handlers::prelude::*;` 済み。関数を足したら `gen_core.py` を再実行して gen_dispatch.rs を更新・commit。
