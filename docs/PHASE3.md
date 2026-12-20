# Phase 3: ハンドラ移植 — ストリーム別の担当と規約

DESIGN §6 (移植規約) / §8.2 (所有) の運用版。状況表は `tools/port_status.py` → [PORT_STATUS.md](PORT_STATUS.md)。

## 担当 (DESIGN §8.2 を champions 作業量で再配分)

行 = jpoke 関数名の先頭文字の五十音行 (濁音・半濁音・小書きは清音の行、カタカナ→ひらがな)。英字・数字始まりの効果名は
`port_status.py` の `READING` で読む (`_10まんボルト`→じ, `DDラリアット`→だ 等)。それ以外の英字始まりの汎用ハンドラは
item なら `item/common.rs`、他は `<mod>/a.rs` に置く。

| stream | 所有ファイル (`crates/fj-core/src/handlers/` 起点) | 関数 | champions | champions 行数 |
|---|---|---:|---:|---:|
| H-ab1 | `ability/{a,ka,sa,na,ya,ra,wa}.rs`, `ability_paradox.rs` | 207 | 139 | 1282 |
| H-ab2 | `ability/{ta,ha,ma}.rs` | 161 | 126 | 1303 |
| H-it | `item/*` (common.rs 含む), `field.rs`, `ailment.rs` | 275 | 174 | 1293 |
| H-ma1 | `move_attack/{a,ka,sa,ta}.rs` | 254 | 178 | 1055 |
| H-ma2 | `move_attack/{na,ha,ma,ya,ra,wa}.rs` | 171 | 124 | 1046 |
| H-ms1 | `move_status/{a,ka,sa,ta}.rs` | 157 | 130 | 1204 |
| H-ms2 | `move_status/{na,ha,ma,ya,ra,wa}.rs` | 112 | 93 | 1026 |
| H-vf | `volatile.rs` | 132 | 117 | 1156 |
| 指揮者 | `common.rs`, `ability/common.rs`, `move_attack/common.rs`, `move_status/common.rs`, `mod.rs`, `test_util.rs` | 13 (移植済) | | |
| P6 | `lethal` (LethalFn, Phase 6) | 93 | 76 | 609 |

DESIGN 原案からの変更: H-vf の field/ailment (628 行) を H-it へ (item 単独 635 行と釣り合わせる)。ability は行を
ab1={a,ka,sa,na,ya,ra,wa} / ab2={ta,ha,ma}、move_* は {a,ka,sa,ta} / 残り、で均した。

## コマンド
```
.venv/Scripts/python.exe tools/port_status.py --stream H-ab1        # 自分の todo (champions 優先 → jpoke ファイル順)
.venv/Scripts/python.exe tools/port_status.py --stream H-ab1 --all  # 移植済み [x] も
.venv/Scripts/python.exe tools/port_status.py --scenario a.json ... # jpoke で走らせ、到達した未移植ハンドラを表示
.venv/Scripts/python.exe tools/codegen/gen_core.py                  # 関数追加後に必ず (gen_dispatch.rs 更新)
.venv/Scripts/python.exe -m maturin develop --release               # 差分テスト前 (必ずリポジトリ直下で。-F panic-unported で未移植到達を panic)
```

## 規約
- 署名: `pub fn <jpoke 関数名>(b: &mut Battle, c: &mut <Ctx>, v: <Val>) -> HR<<Val>>`。Ctx/Val は gen_core.py の `SIG`
  (= gen_events.rs)。値型が違う複数イベントに登録された関数は `<name>__<EVENT>`。HandlerArg::Volatile 付きは第 4 引数 `name: Volatile`。
  doc に jpoke `file:line`。RNG の呼び出し位置・回数・短絡評価順を変えない (DESIGN §6.3)。
- `use crate::handlers::prelude::*;` で `handlers::common::*` (下記) も入る。モジュール内共通ヘルパ (`_announce_ability_triggered` 等)
  は `use super::common::...`。
- ヘルパ: **自ファイル内の非 pub 関数**にする (他ストリームと名前衝突しない。`pub fn` は gen_core が移植済み判定に使うので
  ハンドラ以外を pub にしない)。複数ストリームで要るヘルパは自作せず、報告で指揮者に依頼 (common 系は指揮者のみ編集)。
  依頼が通るまでは自ファイル内 private で実装してよい (統合時に指揮者が common へ寄せる)。
- 生成物 (`event/gen_*.rs`, `fj-data/src/generated/*`, `docs/PORT_STATUS.md`) は手編集禁止。gen_dispatch.rs は各自再生成して
  commit してよい (統合時の衝突は指揮者が再生成で解消)。PORT_STATUS.md は指揮者が統合時に再生成 (ストリームは commit しない)。
- 契約 (型・公開メソッド署名, CONTRACT.md) の変更が必要なら依頼。engine 側のバグを見つけたら報告 (自分では直さない)。
- 差分ファジング対象: `tests/diff/supported/<stream>.json` に移植済みの技/特性/道具を追記 (loader が supported.json と和集合で
  マージ)。**効果の全ハンドラ (+ それが付与する揮発状態・状態異常・場のハンドラ) が移植済み**になってから追記する
  (例: かえんほうしゃ は やけど (H-it ailment.rs) が揃うまで追記しない)。

## 指揮者が移植済みの共通部 (handlers/common.rs ほか)
- `common.rs` (jpoke `handlers/move.py`): `modify_attacker_stats` / `modify_defender_stats` / `apply_ailment_to_defender` /
  `apply_volatile_to_{attacker,defender}` (`init: VolatileInit` = count + kwargs) / `apply_confusion_to_defender` /
  `get_forced_switch_commands_at` (team 添字) / `gravity_restricted_fail` / `charge_into_volatile` /
  `suppress_pp_on_charge_continuation`、小物 `roll_secondary` / `is_sheer_force_blocked` / `crossed_half_hp` / `stats(&[..])`。
- `ability/common.rs`: `announce_ability_triggered`, `_announce_ability_triggered`, `_announce_ability_effect_ended`, `_crossed_half_hp`,
  `_modify_by_move_condition`, `_activate_weather`, `_activate_terrain`, `_block_stat_drop_by_foe`, `_prevent_ailment`,
  `_prevent_volatile`, `prevent_{poison,paralysis,burn,sleep,freeze}_ailment`。
- `move_attack/common.rs`: `ohko_damage`, `half_damage`, `level_fixed_damage`, `reduce_damage_in_double_battle`, `_is_sheer_force_blocked`,
  `_drain_hp`, `_recoil`。
- `move_status/common.rs`: `_blocked_by_ougon_no_karada`, `_blocked_by_bouon`。
- `item/common.rs` (以後 H-it 所有): `announce_item_triggered`, `_announce_item_triggered`。
- 未移植の ability.py 共通ヘルパ (`_apply_contact_counter_*`, `_trigger_emergency_switch`, `_apply_type_absorb`,
  `_deactivate_strong_weather`, `_ignore_sandstorm_damage`, `_cure_*_on_enable`, `_set_cramorant_form_by_hp`, `_boost_on_move_ko` 等) は
  ab1/ab2 の両方が使う → 先に必要になった側が依頼 (or 自ファイル private で仮実装)。move_attack.py の `_clear_spin_effects`,
  `_weight_to_power`, `_hp_low_to_power`, `_force_switch_random`、move_status.py の `on_blow_*`/`blow`、`pivot`, `apply_bind_to_defender` も同様。
- 見本 (DoD の雛形): `ability/a.rs` いかく、`item/ta.rs` たべのこし、`move_attack/{a,ka}.rs` アイアンテール・かえんほうしゃ。
  差分シナリオ `tests/diff/scenarios/p3_examples.json`。

## テスト
- `handlers::test_util` (cfg(test)): `mon(sp, mv)` / `battle_with(p0, p1)` / `battle_teams` / `battle1` / `battle3` (公開 API で構築・
  start 済み・ログ有効)、`active` / `foe_of` / `attack_ctx(b, seat, mv)` / `log_codes`。追加効果の確率は `b.test.secondary_chance`。
- 単体: ハンドラ群ごとに jpoke `../jpoke/tests/` の対応テストを最小化して移す (1 テスト <1s)。ハンドラを直接呼ぶか、対戦を数ターン回す。

## DoD (ストリーム)
1. 担当関数を champions 優先で移植、`gen_core.py` 再実行。
2. 単体テスト (ハンドラ群ごと)。
3. `supported/<stream>.json` 追記 + `FJ_FUZZ_N=500 pytest tests/diff -k fuzz` で xfail/divergence なし
   (xfail は未移植到達: `--scenario` か `-F panic-unported` で特定)。必要なら `tests/diff/scenarios/<stream>_*.json` を追加。
4. `bash scripts/check.sh` (fmt / clippy -D warnings / test / pytest) 通過、commit。報告に: 移植数、common への依頼、engine の疑義。

## 統合後の共通部 (Phase 3 統合で追加)
- `common.rs`: `def`, `is_rainy`/`is_sunny`, `log_move_failure`/`fail_move`/`fail`, `pyval_i32`, `ranked_stat`, `last_damage_received`,
  `toggle_move_handlers`, `pp_consumed_slot`, `ability_name_to_copy`, `heal_ratio`, `thaw_attacker`, きのみ (`is_ripen`/`BerryHeal`/
  `berry_heal_amount`/`himeri_pp_restore_cap`/`himeri_select_move_to_restore`)。いずれも `pub(crate)` (gen_core は `pub fn` をハンドラ扱い)。
- `ability/common.rs`: 旧 ab1_shared + H-ab2 ta.rs の private ヘルパ (`_apply_type_absorb`, スキン系, `_apply_contact_counter_*`,
  `_cure_*_on_enable`, `_deactivate_strong_weather`, `_overwrite_ability_on_contact`, `_trigger_emergency_switch`, `_boost_on_move_ko` 等)。
- `move_attack/common.rs`: `recoil_on_hit`/`drain_on_hit` (ON_HIT 値版), `sucker_punch_can_apply`, `remove_protect`。
