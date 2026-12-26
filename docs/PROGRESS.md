# 進捗

## サマリ (2026-12-21 最終統合時点)

### フェーズ
| フェーズ | 状態 | 内容 |
|---|---|---|
| 0 足場 | 完了 | workspace / maturin (abi3, windows-gnu) / CPython 互換 MT / 差分ハーネス |
| 1 データ codegen | 完了 | `tools/codegen/gen.py` → fj-data。実数値・相性・性格を jpoke と全件突合 |
| 2 コア | 完了 | 状態・ターン進行・イベント・ダメージ・命中・交代。素の技で差分一致 |
| 3 ハンドラ | 完了 | **1,586/1,586** 移植 (champions 技 512 / 特性 213 / 道具 173 = 100%)、観測ベースの合法手 |
| 4 観測・探索 | 完了 | build_observation、fj-search (minimax/blend、反復深化、Nested/Fallback、rayon)、bot 方策 sim_eval |
| 5 PyO3・互換層・bot | 完了 | `fast_jpoke` API、`compat`、`利用側アダプタ`、A/B 不一致 0 |
| 6 致死率 | 完了 | LethalFn **93/93**、`calc_lethal` |

### パリティ (jpoke をオラクル。状態 + イベントログ + RNG 指紋を毎ターン比較)
- 最終統合での実行 (全て不一致 0、xfail 0。詳細は末尾「最終統合」節):
  - `bash scripts/check.sh` 緑: cargo test 458 (fj-core 424 / fj-data 6 / fj-search 27 + core_parity 1)、pytest 233 passed。
  - `pytest -m slow` 1,405 passed (fuzz 基本/拡張 各 200、lethal 900、observe 100、bot parity 300 戦、core parity 1,000 局面、決定性ほか)。
  - 大量ファジング: tests/diff の fuzz 基本 / 拡張 / champions を seed 10000〜27999 で各 18,000 (計 54,000 シナリオ)、
    lethal 3 種 × 4,000 seed (12,000 シナリオ)、observe 3 種 × 4,000 seed (12,000 シナリオ)。
- これまでの累計: 差分ファジング数十万シナリオ、lethal 41,636 クエリ、観測レコード約 7.8 万、探索 scores ビット一致 998/998 局面、
  bot parity 910 戦、bot A/B (decision 648 局面 + sim_eval 500 戦 + mega 1,294 名) 不一致 0。

### 性能 (release、8 スレッド機)
| 項目 | jpoke | fast-jpoke |
|---|---|---|
| 1 ステップ (champions 3v3、SharedRandom) | 約 930 µs | 2.08 µs |
| Battle clone / branch | — | 320 / 261 ns |
| probe depth 1 中央値 (200 局面) | 16 ms | 91 µs |
| depth 2 完走 (≤1.5 s) | 中央値 1.59 s / max 29.6 s | 100% (逐次 中央値 8.9 ms、8 並列 2.5 ms) |
| bot `choose_action` depth 1 / 2 中央値 | 16 ms / 0.5〜1.1 s | 0.29 ms / 3〜5 ms (x56 / x160〜200) |
| sim_eval 1 戦 (Python 込み) | 253 ms | 2.5 ms (Rust 内 1.5 ms) |
| sim_eval 18,200 戦 (8 スレッド) | 約 1.5 h (1 プロセス換算) | 5.4 s (+ ジョブ構築 1.8 s) |
| calc_lethal 1 クエリ | 0.82 ms | 0.015 ms (x53) |
| depth 3 到達率 (time_limit 1.5 s, growth 100) | — | 逐次 38% / 8 並列 65% |

### jpoke の疑わしい挙動 (全て fj で再現済み。上流での修正検討用)
1. **探索 sim の技スロット範囲外 (`resolve_move_at` IndexError)**: 割り込み交代待ちの盤面 (とんぼがえり等の入れ子探索 = bot F1) から
   sim が `step` すると、交代フェーズは `is_new_turn()==False` で予約済みの `SWITCH_i` を消費せず、同じ step 内で割り込みが解消した後の
   行動順決定 (`speed_calculator.resolve_action_order` → `resolve_move_at`) が `SWITCH_i` を技スロット i として解決する。
   i ≥ 技数で IndexError (bot の depth 3 で 23/193 局面)、**i < 技数では無言でスロット i の技として扱う** (評価が誤る)。
   fj は同じ局面で `MoveIndexError` (EngineError + IndexError)。jpoke の depth 3 で 4 局面を突合し同じく IndexError を確認。
2. Literal 外の reason: ムラっけ/ぎゃくじょう/あめまみれ の `modify_stats(reason=...)`、ゆうばく/うのミサイル の `modify_hp(reason="ability")`。
3. VOLATILE_REMOVED の二重ログ: フェイント・いじげんホール・いじげんラッシュ。`_FAINT_REMOVE_VOLATILES` の "みきり" は存在しない揮発状態。
4. トライアタックは `resolve_secondary_chance` の結果に関わらず `random()` を必ず 1 回引く (他の追加効果は chance<1 のときだけ)。
5. 追加効果ヘルパ (`apply_ailment_to_defender` 等) が ON_HIT/ON_DAMAGE_HIT の値 (実ダメージ) を bool に置き換える。
6. アイアンローラー (`value <= 0`) とアイススピナー (`value == 0 and not attacker.fainted`) の解除条件が不揃い。
7. デカハンマー_apply_reuse_block: 揮発状態付与に失敗すると技自体が失敗する。
8. はきだす_check_can_use: `count == 0` 判定のため count=None のたくわえるで失敗しない (calc_power は 0 扱い)。
9. フライングプレス: 静的相性表 × `defender.types` で補正 (ON_CALC_DEF_TYPE_MODIFIER の他の特例を通らない)。
10. みをけずる の HP 消費が `reason="self_cost"` 無し・source 無し (はらだいこ・みがわりは self_cost)。
11. まほうのこな/みずびたし の失敗判定が `name in ("アルセウス", "シルヴァディ")` の完全一致 (別フォルム対象外)。
12. いやしのねがい / さむいギャグ / しっぽきり が `can_switch_at` (とらわれ込み) を使い、とらわれ中は交代しない (テレポート・すてゼリフと不統一)。
13. マルチタイプ_block_item_change / ARシステム が防がない場合も値を True に置き換える。
14. さわぐ_start が ON_VOLATILE_START の値を True に置き換える。
15. 観測ベースの合法手: 未公開のありじごく/じりょく/かげふみ下で方策が交代を選ぶと、本体は再検査せず交代を実行する (とらわれを無視できる)。
16. MOVES 未収録の技名 (アイスボール・しぜんのめぐみ・マルチアタック・マグニチュード・おんがえし等) を含む集合定数 (比較は常に偽)。
17. 観測: 既定 `copy_logs=True`。`_mask_command` は active 無しの非 selection フェーズで `OBSERVED_MOVE_INDEXES[None]` の KeyError。
18. `Battle.step` はコマンドの型しか検証せず、存在しない技スロット・team 外の交代先は IndexError / 盤面破損 (fj は `InvalidCommandError`)。
19. 致死率: メテオビームの lethal ハンドラが `boosts["spa"] += 1` で ±6 にクランプしない。状態異常・揮発状態の付与が直接代入でイベント非発火。
    いのちがけで攻撃側が倒れた分岐があるとそのラウンドの残りを打ち切る。

### bot の現挙動 F1〜F3 (A/B 一致を優先してそのまま再現。PHASE4_5 §1.6 / 利用側統合メモ §4)
- F1: 探索 sim 内の自分の割り込み交代は入れ子の完全探索 (`interrupt="nested"`)。コスト増・上記 1 の IndexError の温床。
  → 推奨 (速度・例外の面): `probe(..., interrupt="fallback")` (jpoke 既定) に変える。判断は変わる。
- F2: decision の探索は観測マスクで相手の性格/努力値が まじめ/0 (推定型の性格・努力値は `_switch_risks` にしか効かない)。
  → 改善候補: 推定型の性格・努力値を探索側の相手にも反映する。
- F3: 観測が相手の未登場個体を選出から外すため、公開済みの相手が全員倒れると TOD 勝ち (+inf) と評価。
  → 改善候補: 未登場の相手を推定型で選出に残す (交代候補として評価する)。
- いずれも修正すると jpoke との A/B は一致しなくなる。切替・A/B 確認の後に offline_eval の自己対戦で評価すること。
  depth 3 を常用するなら growth を `probe_result(...).depth_seconds` の depth3/depth2 比 p90 で再調整。

### 残課題
- 上記 1 (depth 3 の IndexError) と控えのなげつけるの API 差は jpoke 2026-12-21 の修正に追従して解消 (末尾「jpoke 追従 2026-12-21」)。
- `FastSimulator` は未移植効果・対戦中 unsupported/panic を SimError (jpoke より厳格)、seed は u32、bot-full/bot-shadow 方策は非対応。
- bot の growth 未調整・depth 3 到達率 (逐次 38%)。Python 3.12 以上では `sum` の補償加算で blend の最終ビットが変わりうる (F5)。
- `bench_search sample` は Windows 専用。

## Phase 0: 足場 (完了)

### 実施内容
- Cargo workspace (`crates/fj-data`, `fj-core`, `fj-search`, `fj-py`)。release: `lto="fat"`, `codegen-units=1`。
  `panic="abort"` はプロファイル単位でしか指定できず、fj-py は PyO3 がパニック→Python 例外変換に unwind を要するため見送り。
- fj-py: PyO3 0.30 (`abi3-py311`) + maturin mixed layout (`python/fast_jpoke`, モジュール `fast_jpoke._native`)。
- 開発 venv `.venv` (uv 管理 CPython 3.11.15): maturin / pytest / jpoke (editable, `../jpoke`)。
- `fj-core::rng::Random`: CPython `random.Random` 完全互換 (seed / genrand / `random` / `getrandbits` / `randbelow` /
  `randrange` / `randint` / `choice` / `shuffle` / `sample` / `uniform`、`Clone` と `state()/from_state()`)。
- `fj-core::pyhash`: CPython 3.11 の int hash (mod 2^61-1, -1→-2) と xxHash 系 tuple hash、jpoke の `reseed()` / `decision_seed()`。
- ゴールデン値は `tools/gen_rng_golden.py` で CPython から生成 (`crates/fj-core/src/*_golden.rs`)。
- 差分テスト骨格 `tests/diff/`: `jpoke_runner.run_jpoke(scenario)` (ScriptedPlayer で決定列を再生し、turn 0 と各 step 後の
  正規化状態を返す)、`normalize.snapshot_from_jpoke` / `first_divergence`。jpoke 側スモーク 1v1 のみ。
- `scripts/check.sh`: fmt --check / clippy -D warnings / cargo test / pytest。

### セットアップ手順
```bash
uv venv --python 3.11 --managed-python .venv
uv pip install --python .venv/Scripts/python.exe maturin pytest -e ../jpoke
export PATH="$HOME/.cargo/bin:$PATH"; source .venv/Scripts/activate
maturin develop --release
bash scripts/check.sh
```

### 注意点 (gotchas)
- **windows-gnu リンク**:
  - pyo3-ffi 0.30 は Windows で既定 raw-dylib を使い、windows-gnu の rustc は dlltool + `as` を要求する。
    rustup の self-contained には dlltool はあるが `as` が無く失敗する (`generate-import-lib` も同じ経路で不可)。
    → `.cargo/config.toml` で `PYO3_USE_RAW_DYLIB=0`、`PYO3_PYTHON=.venv/Scripts/python.exe`。
  - Microsoft Store 版 Python は `libs/` が見えずリンク不可。**uv 管理 Python (`--managed-python`) 必須**。
  - maturin は abi3 + Windows でインタプリタを渡さないため `-lpython3` の検索パスが無い
    → `crates/fj-py/build.rs` が `PYO3_PYTHON` の `sys.base_prefix/libs` を link-search に追加 (python3.lib は GNU ld で読める)。
  - fj-py のテストバイナリは実行時に python3.dll が見つからないため `test=false` (Python 側は pytest で検証)。
- **jpoke の乱数**:
  - `Battle.random = Random(seed)`、`decision_random = Random((seed + 0x9E3779B9) & 0xFFFFFFFF)`。
    seed 省略時は `secrets.randbits(32)` (差分テストでは必ず指定)。
  - `copy(reseed=True)`: `new.seed = hash((self.seed, self._reseed_count + 1)) & 0xFFFFFFFF` (複製元のカウントを先に +1)、
    `new._reseed_count` は +1 前の値。reseed=False は状態ごと複製 (`getstate/setstate`)。
    `build_observation` は decision_random を本体と**共有**する。
  - 使用メソッドと主な呼び出し箇所 (`battle.random`):
    - `random()`: 命中 (`move_executor.py` 185/220)、急所 (240/259)、ダメージ乱数 (`damage.py` 208 は
      `choice` ではなく `int(random() * len)`)、連続技回数 (move_executor 135)、追加効果確率 (handlers 多数)、
      こおり解凍・まひ・混乱・メロメロ等 (`handlers/ailment.py`, `volatile.py`)、ねむり回数 (`ailment_manager.py` 86)。
    - `randint`: 連続技 (move_executor 141)、volatile 継続 (`volatile_manager.py` 179)、バインド 4-5 / 2-3 / 3-5 (`move_attack.py`)。
    - `shuffle`: 同速の行動順 (`speed_calculator.py` 156, 224)。
    - `choice`: ランダム能力上昇 (ムラっけ等 `ability.py` 4416/4421)、ゆびをふる系・アンコール系の技選択
      (`move_status.py`, `move_attack.py` 2070, `item.py` 2197) など。
  - `decision_random`: `RandomPlayer.choice`、`TreeSearchPlayer.choice`、`mixins.py` の
    `sample(range(len(team)), n_selected)` (選出)。
  - `uniform` / `gauss` / `choices` は jpoke 未使用 (uniform は念のため実装)。`gauss_next` は扱わない。
- **差分ランナー**: ScriptedPlayer はその席が方策を問われた順 (行動・瀕死交代・割り込み交代) に決定列を消費。
  `strict=True` で非合法手は例外。イベントログは `idx|LogCode名|pokemon|payload(JSON, sort_keys)` 形式。

## Phase 1: データ codegen (完了)

### 実施内容
- `tools/codegen/gen.py` (`.venv` の python で実行) が `jpoke.data` を import し `crates/fj-data/src/generated/*.rs` を生成 (コミット対象)。
  `--check` で差分検出 (CRLF は無視)、`scripts/check.sh` に組込み。並びは jpoke の dict 順で決定的。
- 生成物 (件数): ID enum `#[repr(u16)]` — Type 20 / Nature 25 / Ability 322 (うち実装 314、末尾 8 は図鑑にのみ現れる未実装特性) /
  Item 277 / Move 717 / Species 1294 / Volatile 76 / Ailment 8 / Field 32 (+ Weather 8 / Terrain 5 / GlobalField 5 / SideField 15、`.field()` で統合 id) /
  DisableReason 10 / Event 94 / DomainEvent 4 / LethalEvent 6 / HandlerFn 1482 / LethalFn 93 (宣言数は Handler 1,873 / LethalHandler 107)。MoveFlag / AbilityFlag / Regulation はビットフラグ enum。
  - variant 名: 種族・技は showdown_name、他は langmap の英名を sanitize。英名が無いものは `{Prefix}{index}` (doc に jpoke キー)。
  - `name()` → jpoke キー、`from_name()` → ソート済み配列の二分探索、`ALL` / `COUNT` / `from_index()`。
- テーブル: `SPECIES_DATA` (種族値/タイプ/特性/体重/高さ/進化/性別比/requiredItem/レギュレーション/禁止技/メガ関係/learnset 範囲)、
  `MOVE_DATA` (type/category/pp/power/accuracy(None=必中)/priority/crit_ratio/target/multi_hit/flags/exist)、`ABILITY_DATA`、`ITEM_DATA`
  (removable/fling_power/no_fling/タイプ別補正/mega_evolve/regulations)、`FIELD_DATA` / `AILMENT_DATA` / `VOLATILE_DATA`、
  `TYPE_CHART` (f64、jpoke の float をそのまま。欠損は 1.0)、`NATURE_MODIFIER` (f64)、`MEGA_STONES`、`PLATE_TO_TYPE` / `MEMORY_TO_TYPE`、`WEATHER_PRIORITY`。
- ハンドラ宣言: 各データ行に `handlers: &[HandlerDecl]` (event / func / arg / source / role / side / priority / once /
  skip_subject_check / allow_fainted_subject / ignored_disable_reasons) と `lethal_handlers: &[LethalHandlerDecl]`。jpoke の dict 順・リスト順を保持。
  jpoke の lambda 22 件 (`lambda b,c,v: h.charge_into_volatile(b,c,v,"そらをとぶ")` 等) はソース解析で中身の関数 + `HandlerArg::Volatile(..)` に解決。
- learnset: `LEARNSET_DATA: [u16; 73k]` に連結、種族は (start,len)。jpoke `MOVES` に無い技は除外。`learnset()` は `no_effect_in_singles` も除外 (jpoke `Pokemon.learnset` 相当)。
- 手書き: `model.rs` (行型)、`stats.rs` (calc_hp / calc_stat / chmp_to_legacy_effort)、`mega.rs` (`mega_base` / `mega_forms` / `stone_forms` / `is_mega`)、
  `type_effectiveness`、`Nature::modifier`、`Weather::priority` 等。

### 検証
- Rust 単体テスト (`crates/fj-data/src/tests.rs`): 全 ID の名前往復・相性/種族/技/メガ/ハンドラのサンプル・実数値式。
- `tests/test_fj_data.py`: `cargo run -p fj-data --example dump` の JSON を jpoke と**全件**比較 (タイプ相性表・性格・
  種族全フィールド・learnset・メガ API・技全フィールド・特性/道具/場/状態異常/揮発状態の全フィールドとハンドラ宣言・Event 列・
  実数値式グリッド 13,770 件)。

### 判断・注意点
- 生成ファイルは `#[rustfmt::skip]` + `#[allow(clippy::all)]` (lib.rs の `mod generated`)。
- 追加効果の確率などはハンドラ関数内のロジックで、データ宣言ではないため生成対象外 (Phase 3 で手移植)。
- `requiredItem` は jpoke ITEMS に無い道具 (べにいろのたま等) を含むため文字列のまま。
- イベント別のハンドラ所有 ID ビットセット (PLAN のディスパッチ最適化) は未生成。Phase 2 でディスパッチ形が決まってから gen.py に追加する。
- jpoke 側でデータを更新したら `gen.py` を再実行してコミット (check.sh の `--check` が検知)。

## Phase 2 step 0: 契約 (完了)

### 実施内容
- `crates/fj-core` に DESIGN §0/§1/§2 の全モジュール骨格: `state/*` (型は全て定義済み・Clone)、`event/*` (EventSig/HR/PyVal/ctx/Registry/emit 署名)、
  `engine/*` (14 ファイル、`impl Battle` の公開メソッド署名 + jpoke file:line の doc、本体 `todo!()`)、`log/*`、`handlers/` ツリー (行別ファイル + `unported`)、`py.rs` (実装済み)。
- `tools/codegen/gen_core.py` (新規): `event/gen_events.rs` (EventId 98 + イベント ZST の EventSig)、`gen_handlers.rs` (HandlerKey 1586、HANDLER_META、効果別登録リスト)、
  `gen_dispatch.rs` (イベント別 match。handlers/ を走査して移植済み関数を呼び、残りは `unported`)。check.sh に `--check` を追加。
- ストリーム別担当は `docs/CONTRACT.md`、DESIGN の訂正は §12。

### 判断・注意点
- 全ハンドラの role が SIG 表の ctx 型に存在することを codegen で検査 (通過) → §2.1 の E/A 割当は jpoke と整合。値型は未検証 (P2-B の probe)。
- 方策は `Battle.policies` (Clone enum + `External(Arc<dyn Fn>)`)。ハンドラ (レッドカード等) → run_switch_at → だっしゅつパック → 方策 の経路があるため引数渡し不可。
- 依存追加: `arrayvec`。fj-data に `Default (=None)` impl を追加。
- `#![allow(unused_variables, dead_code, …)]` は契約段階用 (Phase 2 統合時に外す)。

## Phase 2 P2-A: 状態 (完了, ブランチ worktree-agent-a07f0044aafb19967)

### 実施内容
- `state/{option,effects,pokemon,player,battle}.rs` の `todo!` を全て実装 (jpoke `model/*.py`, `core/player_state.py`, `core/battle.py`)。
- テスト `state/state_tests.rs` (19 件, 計 <0.1s)。ゴールデン `state/state_golden.rs` は `tools/gen_state_golden.py` (jpoke から生成、80KB):
  実数値 600 件 (全種族・性格から固定 seed 抽出, ヌケニン含む)、体重 200 件 (ライトメタル/ヘヴィメタル/かるいし)、HP 追従 120 件 (keep_absolute/keep_ratio/reset)。
  タイプ上書き規則は jpoke 実測値で確認。

### 判断・注意点
- `Battle::branch` = jpoke `copy(reseed=True, copy_logs=False)` (`players/tree_search_player.py:319-342`)。ログは seq=0・last_code=None・全文ログの有効状態は維持して空。
- `copy`/`branch` とも `late_field_activation=false` (`_clone`)。`Battle::new` の `log` は `LogSink::default()` (全文ログ無効)。差分テストでは `set_logging(true)` が必要。
- `added_types` は「上書き後の base に無いもの」を追記 (base が上書きされると種族タイプも added 側から戻りうる。jpoke どおり)。
- `ItemState::is_berry` は jpoke どおり無効時 (name="") は false。`AilmentState::is_active` (契約側実装) は id 判定で、jpoke の `name != ""` (無効時 false) と異なる (ailment の無効化は実際には起きない想定)。
- jpoke の data.weight は int の種族もある (Python では int のまま返る)。f64 比較で同値。
- `set_form` の `set_default_ability` は非公開 `Pokemon::set_form_ex(.., bool) -> bool` (`pub(crate)`)、`megaevolve` が使う。
- `PlayerState::{bench, reset_turn_state}` は active 無しで panic (jpoke ValueError)。`MoveSlot.pp` は u8 (データ pp>255 はクランプ)。
- 共有型の変更なし。
## Phase 2 P2-E: 管理 (status/ailment/volatile/item/ability/field) (完了・統合待ち)

### 実施内容
- `engine/{status,ailment,volatile,item,ability,field}.rs` の全 `todo!()` を jpoke の各 Manager と同順 (emit・ログ・RNG 位置) で実装。
- 単体テスト (`engine/field.rs` の `tests`): 他ストリームの `todo!()` に到達しない経路 7 件 (場のスロット対応・早期 return・
  ねむり count の RNG 消費位置・secondary_chance の test 上書き)。emit/log/P2-A 状態メソッドに到達する 6 件は `#[ignore]` (統合後に外す)。
  テスト用 Battle/Pokemon リテラル構築ヘルパ `engine::field::tests::{battle, mon}` (pub(crate))。

### 判断・注意点
- 共有型変更: `Battle.suppress_berry_consumed: bool` を追加 (`ItemManager.suppress_berry_consumed_event`、はんすう用)。P2-A の `Battle::new` で false 初期化が必要。
- 追加 pub API: `swap_side_fields_from(self_seat, names) -> bool` (jpoke は self=攻撃側。登録順が変わるため)。契約の `swap_side_fields(names)` は self=席 0 として委譲。
- 状態異常の「有効」は jpoke どおり `ailment.name() != None` で判定 (`AilmentState::is_active` は id 判定で、無効化時に差が出る)。
- 効果状態の生成は P2-A の `AbilityState/ItemState/AilmentState/VolatileState::new` を使う (jpoke の GameEffect 既定 revealed=True を P2-A 側で合わせること)。
- `transform`: `SwitchMem.transform_types` が `ArrayVec<Type,2>` のため `types()` の先頭 2 つのみ保持 (jpoke は追加タイプ込みの list)。要検討。
- `force_trigger_berry` は jpoke が None を返すため常に false。
- 場の `Field.name` 相当 (count>0 かつ有効) を `raw_weather()/terrain()/FIELD_STARTED payload` に使う。`tick_down_field` で天候を消しても current は残る (jpoke と同じ)。
- StatChangeReason `""` は `ReasonStr::Empty`、それ以外は `ReasonStr::StatReason(..)`。
## Phase 2 P2-C: ダメージ・素早さ (完了, 統合待ち)

### 実施内容
- `engine/damage.rs`: `calc_damages` / `roll_damage` / `calc_{atk,def}_type_modifier` / `calc_final_{power,attack,defense}` /
  テラ威力底上げ / 監視値 `dmg` / 外部問い合わせ `query_*` (`_prepare_move_for_query` 相当の `with_query_move`)。全 ON_CALC_* を jpoke と同順で emit。
  整数演算は非公開純関数 (`stab_base` `type_chart_modifier` `final_power_arith` `final_stat_arith` `max_damage` `apply_rolls`
  `tera_floor_applies` `attack_stat_source` `crit_rank`) に分離。
- `engine/speed.rs`: `calc_effective_speed` (computing_speed ビットで再入ガード) / `calc_speed_order_key` / `calc_move_priority` /
  `resolve_speed_order` (全員同値時のみ shuffle) / `resolve_action_order` (降順安定ソート + 同 key グループ毎に shuffle、長さ 1 は RNG 非消費)。
- `py.rs` は変更なし。

### 検証
- `tools/gen_damage_golden.py` (jpoke venv): 特性・持ち物なし、ハンドラを持たない攻撃技 105 種 (イカサマ/ボディプレス/physical_damage 技を 10% 混ぜる)、
  種族・レベル・性格・個体値・努力値・ランク・テラ (ステラ消費済み含む)・急所をランダムに 1200 ケース。`battle.events.handlers` が空のケースのみ。
  出力 `engine/damage_golden.txt` (214KB、ダメージ列は先頭値+差分桁)。
- `golden_pure` (常時, 0.01s): 純関数を Battle メソッドと同順に組み、実数値は fj_data::stats で再計算して全件一致。
- `golden_battle` (`#[ignore]`): Battle 構築 → `query_calc_damages` で全件突合。**P2-A (PokemonBuild/Pokemon::new/Battle::new/types 等)・
  P2-B (emit/register_effect)・P2-D (is_floating/deals_physical_damage/resolve_base_power) 統合後に ignore を外すこと**。

### 判断・注意点
- `calc_final_power(.., critical)`: jpoke 公開版は critical 引数なし (ctx.critical=False)。契約署名に合わせ ctx.critical に入れる。`query_move_power` は false。
- 問い合わせの素通し判定は `mv.data().handlers.is_empty()` と `reg.has_any(ON_MODIFY_MOVE_TYPE/CATEGORY/BASE_POWER, ON_SETUP_MOVE)` (jpoke は空リストを del するので同値)。
- 天候補正はハンドラ (ON_CALC_DAMAGE_MODIFIER) 経由なのでゴールデン対象外 (Phase 3 の差分テストで扱う)。
## Phase 2 P2-B: イベント (完了)
- `Registry::{on,off}` (off は (ev,key,subject) 等価の全エントリ削除 = jpoke `handler == h and subject == s`)、`register/unregister_effect`。
- `CtxRoles::resolve_role` (EventCtx/AttackCtx。foe 側は actives に無ければ None、相手席空は panic = jpoke IndexError)。
- `emit` / `emit_noctx` / `build_ctx`: スナップショット → (非 Domain かつ 2 件以上) 安定挿入ソート key=(priority, -speed) → valid (主体照合 → 瀕死 → 発生源) → dispatch → once off → stop / stop_if_winner。
  素早さは `calc_effective_speed` (P2-C) を呼び、1 emit 内で subject 単位にキャッシュ (DESIGN §2.4 の許可)。ヒープ確保なし。
- 高速路: `EventId::has_handlers()` (codegen 定数表、データ上ハンドラ 0 件のイベントは分岐ごと消える) + `ev_count` 1 バイト比較。本体は `#[inline(never)]`。
- 本体は `emit_core` (dispatch/build_ctx/speed を引数化) に集約 — 単体テストは合成ハンドラと stats.spe を差し込む (`event/emit_tests.rs`, 10 件)。
- gen_core.py: `has_handlers` 表、`gen_dispatch::PORTED`/`is_ported` (移植済み HandlerKey ビット集合) → `Battle::check_supported` (チーム全員の特性・道具・技)。
- 未実施: `probe_value_types.py` (任意) は未着手。
## Phase 2 P2-F: ログ・差分テストハーネス

### 実施内容
- `log/mod.rs`: `LogCode::name`、`Battle::{log, set_logging, event_logs}` (`LogSink::record` 経由。seq/last_code は常時更新、
  全文は `entries=Some` のときのみで pokemon 名の解決も有効時のみ)、`EventLog::{to_json, to_j, diff_line}`。
  `event_logs(None)` は契約 doc どおり全件 (jpoke の None=現ターンとは異なる)。cargo feature `event-log` は未導入 (Cargo.toml は契約外)。
- `log/payload.rs`: `Payload::to_j` (= `asdict`、dataclass のフィールド順)、`ReasonStr::as_str`、`hp_reason_str`/`stat_reason_str`。
- `log/json.rs` (新規): 依存なし JSON (出力は Python `json.dumps(ensure_ascii=False[, sort_keys])` と同一文字列、シナリオ用パーサ)。
- `log/dump.rs` (新規): `Battle::diff_snapshot` (normalize.py と同じ Snapshot)、`RngTracker`/`RngFingerprint`
  (`{draws, index, crc32}`; draws は影 RNG を 1 語ずつ進めて一致まで数える → `rng.rs` に計数器不要)、`crc32`。
- `crates/fj-py/src/diff.rs` (新規) + lib.rs に登録: `fast_jpoke._native.run_diff_scenario(json) -> json`。
  方策は `SwitchPolicy::External` で席ごとの決定列を共有カーソルから「問われた順」に消費 (行動選択と同じ列)。合法手判定は Battle の複製上で行う。
- tests/diff: `jpoke_hooks.py` (`RecordingRandom` を `battle.random` に差し替えて語数・呼び出しトレース記録)、
  `scenario.py` (形式・検証・読み込み、`battle_kwargs` は `options` の旧名)、`scenarios/*.json` (固定シナリオ)、
  `normalize.py` (MonState に `moves`=[[base_name, pp]]、Snapshot 末尾に `rng`、`find_divergence` → ターン・パス・両側 RNG 指紋・RNG 初出 snap)、
  `fj_runner.py` (`run_fast_jpoke` / `compare` / CLI `python -m tests.diff.fj_runner X.json [--trace]`)、
  `scenario_gen.py` (seed 固定ランダムシナリオ、`supported.json` の技・特性・道具のみ使用)、
  `test_harness.py`、`test_diff_fast_jpoke.py` (fast_jpoke 未ビルドで skip、`todo!` パニックは xfail、slow で 200 件ファジング)、`test_determinism.py` (slow)。
- `supported.json`: 初期値はハンドラ宣言の無い実在技 69 件・特性/道具なし・全種族。**ハンドラを移植したら追記**。

### 決定性の確認
- jpoke は seed 固定なら PYTHONHASHSEED に依らず決定的: RandomPlayer によるランダム 30 対戦 (全種族・全道具・ランダム特性/技) を
  PYTHONHASHSEED=0/1/12345 で別プロセス実行し、全ログ + 最終 RNG 状態のハッシュが一致。`test_determinism.py` (slow) でも固定+ファジングシナリオで確認。
- ただし jpoke の `Pokemon.learnset` 等は frozenset (反復順がハッシュ依存)。シナリオ生成側では必ず sorted する。

### 注意点
- fj-py の拡張をワークツリーで試すときは共有 `.venv` に `maturin develop` せず、`cargo build -p fj-py --features pyo3/extension-module`
  → `target/debug/_native.dll` を `python/fast_jpoke/_native.pyd` にコピーし `PYTHONPATH=<worktree>/python` で pytest。
- Rust 側 Snapshot の実出力は P2-A/D 未実装のため未検証 (現状は全て xfail)。統合後に `test_diff_fast_jpoke.py` を回して形式差を潰すこと。
- jpoke の `ailment.count` / `volatile.count` は None になりうるので Rust 側も `Option` をそのまま null で出す。
## Phase 2 P2-D: ターン進行 (ブランチ実装済み・統合待ち)

### 実施内容
- `engine/turn.rs`: start / step / judge_winner / 勝敗ログ遅延 / 各フェーズ (交代→行動順→テラ→メガ→予備動作→技→終了) を
  `core/turn_controller.py` どおりに移植。追加 API: `step_auto()` (= jpoke `step()` commands=None、行動も `policies` で解決)、
  `play_out(max_turns)` (開始済み前提。選出は `start` の引数)。
- `engine/move_exec.rs`: run_move / execute_move / execute_hit / 命中・急所・連続技回数 (RNG 位置は jpoke と同一)、
  consume_pp、ActiveMove↔スロットのミラー (type/category/base_power/pp/revealed)。
- `engine/switch.rs`: run_switch_at (バトン引継ぎ含む) / 割り込み・瀕死交代 / だっしゅつパック上書き / 登録・解除。
- `engine/command.rs`: 合法手 (ON_MODIFY_COMMAND_OPTIONS)、resolve_move_at、`resolve_command_at` 相当 (全席の
  last_available・required_command_type を先に設定 → 方策)。方策の合法手は観測を作らず `last_available` を使う (自席は同一)。
- `engine/query.rs`: 全関数。`observe.rs` は Phase 4 へ後回し。
- 単体テスト (状態を直接組み立てる `turn::test_util`)、統合後用の `#[ignore]` テスト 1 件 (jpoke seed=1 の素の対戦と HP 一致)。
- 差分シナリオ `tests/diff/scenarios_p2d/` (ハンドラなし攻撃技 13 本: 優先度・同速・命中・連続技・タイプ無効・瀕死交代・任意交代・
  テラ・オプション)。jpoke 側で経路 (`expect` LogCode) とハンドラ無しを検査する pytest 付き。

### 判断・注意点
- 共有型変更: `BatonData.boosts` を `Option<[i8; 8]>` に (しっぽきりは空 dict = ランク引継ぎなし)。
- `finished()`/`can_continue()` は `&self` のため jpoke の `judge_winner()` 副作用 (TOD 決着時の winner/保留ログ設定) を行わない。
- `SwitchPolicy::Scripted` は尽きたら合法手の先頭 (jpoke テストランナーの ScriptedPlayer と同じ。契約 doc の「panic」と異なる)。
  非合法手は panic。External 方策には観測ではなく本体 `&Battle` を渡す。
- `step(cmds)` は jpoke 同様 `required_command_type` で検証する (直前の解決が "switch" だと MOVE は不正 → panic)。

## Phase 2 統合 (完了)

### 実施内容
- ビルド: テスト用 Battle リテラル (turn.rs `test_util` / emit_tests) に `suppress_berry_consumed` を追加。lib.rs の契約段階
  `#![allow(unused_variables, unreachable_code, dead_code, ..)]` を削除 (警告は doc 空行 1 件のみ → 修正)。clippy -D warnings 通過。
- `#[ignore]` 全解除 (damage `golden_battle`、turn `plain_attack_battle_matches_jpoke_seed1`、P2-E 6 件)。修正なしで全て通過。fj-core 81 件。
- ストリーム間の課題:
  - 効果オブジェクトの `revealed` 既定 true: P2-A で既に jpoke どおり (Pokemon 自体は false、PlayerState::new が open_sheet で上書き)。
  - `AilmentState::is_active` を jpoke どおり `name() != None` (無効化中 false) に変更。ailment.rs/emit.rs の判定と一致。
  - `SwitchMem.transform_types` を `ArrayVec<Type, 6>` に (jpoke `list(target.types)`、base 2 + added 最大 3)。`transform` は全タイプを保持。
  - `finished()`/`can_continue()` (&self) は判定のみのまま、jpoke と同じ副作用 (`judge_winner`: TOD 決着時の winner + 保留ログ) 付きの
    `finished_mut()` / `can_continue_mut()` を追加。`play_out` と差分ランナーはこちらを使う。
- 差分ハーネス (fj-py `diff.rs`): ループを jpoke と同じ `step_auto()` (行動も方策で解決) に変更。方策の合法手は `last_available`
  (複製上の再計算をやめた: 旧実装は phase=None で panic)。終了時 `Battle.unsupported` なら `NotImplementedError("unported ...")` → pytest は xfail。
- シナリオ修正: 固定シナリオのハンドラ付き技 (でんきショック=まひ追加効果, はねる) を たいあたり に。p2d `stat_variants` の evs をリスト形式に。
  `test_diff_fast_jpoke.py` に p2d 13 本と拡張ファジング (`scenario_gen.random_scenario_ext`: 1〜6 体/選出 1〜3、レベル・個体値・性別・
  テラタイプ・TERASTAL 指示、急所/乱数/命中固定/テラ可否オプション) を追加。
- ハンドラ 1 件を先行移植: `わるあがき_self_damage` (PP 切れでハンドラなし対戦でも到達するため)。gen_dispatch 再生成。

### 差分結果 (state + ログ + RNG 指紋の全 snapshot 一致)
- 固定 2 本 + p2d 13 本: 全一致。
- ファジング (supported.json = ハンドラなし技 69 種・全種族): 基本 seed 0〜6999 (7,000 件)、拡張 seed 0〜4999 (5,000 件) 全一致。
  `panic-unported` feature 付きビルドで基本 2,000 件を回し未移植ハンドラ到達ゼロを確認 (わるあがき移植後)。
- divergence の修正は fj-core 側には不要だった (差分は全てハーネス・シナリオ側)。

### 性能 (release, `cargo run -p fj-core --release --example bench_playout`)
- ハンドラなし 3v3、SharedRandom 方策、ログ無効: **1.42 µs/step** (26 µs/対戦、構築・start 込み、平均 18.5 ターン)。
- `Battle` clone **642 ns**、branch (reseed) 700 ns。`size_of::<Battle>()` = 10,992 B。
- 参考: jpoke 同条件 (RandomPlayer、観測生成込み) 約 930 µs/step。

### 残課題
- Phase 3: ハンドラ移植 (移植済み 1/1586)。移植したら supported.json に追記してファジング対象を広げる。
- Battle リテラル構築のテスト用ヘルパが 3 箇所 (turn.rs `test_util`, emit_tests, field.rs `tests`) に重複。フィールド追加時は全て直す必要あり。
- `observe.rs::build_observation` 未実装 (Phase 4)。ExternalPolicy には本体 `&Battle` を渡している。
- `event_logs(None)` は全件 (jpoke は現ターン)。cargo feature `event-log` 未導入。

## Phase 3 準備 (完了)

### 実施内容
- `tools/port_status.py`: jpoke ハンドラ関数 (+ LethalFn) ごとに担当ストリーム・Rust ファイル・移植済み (gen_dispatch と同じ走査)・
  champions 到達可能・jpoke `file:line` を出す。`docs/PORT_STATUS.md` 生成、`--stream H-xx` (todo)、`--balance`、
  `--scenario` (jpoke で走らせ到達した未移植ハンドラを表示)。
  champions 判定: `POKEDEX.regulations` 非空の種族 (+ 合法メガストーンのメガ形態) の特性・learnset (MOVES 実装済み・
  no_effect_in_singles 除外) + `ITEMS.regulations` 非空の道具 + わるあがき + 状態異常全部 + それらのハンドラ/jpoke core・model の
  文字列リテラルから不動点で辿れる揮発状態・場 (過大評価寄り)。合法: 種族・特性・道具・技の数は PORT_STATUS.md 冒頭。
- 担当の再配分と規約: `docs/PHASE3.md` (champions 行数 1026〜1303 に均した)。
- 共通部を移植 (`handlers/common.rs` = move.py 全ヘルパ + 登録関数 3、`ability/common.rs`、`move_attack/common.rs`、
  `move_status/common.rs`、`item/common.rs`) + テスト。prelude に `handlers::common::*` と `GlobalField` を追加。
- テスト用ビルダ `handlers/test_util.rs`。
- 見本ハンドラ: いかく / たべのこし / アイアンテール / かえんほうしゃ (単体テスト)、差分 `scenarios/p3_examples.json` 一致。
- `tests/diff/scenario_gen.load_supported`: `supported.json` + `supported/*.json` (ストリーム別) を和集合マージ。
  H-ab1: いかく、H-it: たべのこし、H-ma1: アイアンテール を追加。ファジング基本・拡張 各 600 件一致 (xfail 0)。
- fj-py に feature `panic-unported` (`maturin develop -F panic-unported`)。

### 注意
- `maturin develop` はリポジトリ直下で実行すること (crates/fj-py で実行すると別名パッケージ fj-py が入り、古い `_native` が残る)。
- 移植済み関数: 1 → 18 (lead 13 + 見本 4 + わるあがき)。

## H-ms2 (move_status na〜wa 行) 完了

### 実施内容
- `handlers/move_status/{na,ha,ma,ya,ra,wa}.rs` に担当 112 関数を全移植 (champions 93/93, 全 112/112)。`gen_core.py` 再生成。
- 単体テスト 37 件 (jpoke tests/moves_status を最小化: なまける/ねむる/のみこむ/のろい/ねがいごと/なやみのタネ・なかまづくり・なりきり/
  ねごと (PP 非消費・ハンドラ off/on の復元)/はらだいこ/はいすいのじん/はねやすめ/ハートスワップ・ひっくりかえす/パワー系/バトンタッチ/
  ほろびのうた (ぼうおん)/みがわり/まもる系・みちづれ連続/ミラータイプ/メロメロ/マジックルーム・ワンダールーム/みかづきのまい/みをけずる/
  まねっこ/ゆびをふる/リサイクル/リフレクター・ロックオン 等)。
- `tests/diff/supported/H-ms2.json`: 依存 (付与する揮発状態・場・状態異常) が全移植済みの 37 技を追加
  (ランク変化技、なまける/ミルクのみ/みかづきのいのり、ねごと、まねっこ、のみこむ、なかまづくり、ミラータイプ、リサイクル、ふしょくガス、
  ほおばる、パワー系、ハートスワップ、ひっくりかえす、バトンタッチ 等)。固定シナリオ `scenarios/H-ms2_{status_moves,heal_ability}.json`。
- 差分: `FJ_FUZZ_N=500 -k fuzz` 1000 件一致 (xfail 0)、slow 含む tests/diff 全 464 件一致。
- 差分用ビルドは worktree 内で `cargo build --release -p fj-py --features pyo3/extension-module` → `python/fast_jpoke/_native.pyd`
  にコピーし `PYTHONPATH=python` で実行 (共有 .venv の fast_jpoke を上書きしないため)。

### 未追加 (依存ハンドラ未移植)
- 揮発状態 (H-vf): まもる/みきり/ニードルガード/ワイドガード/ファストガード/みがわり/やどりぎのタネ/のろい/ほろびのうた/みちづれ/メロメロ/
  ロックオン/ねをはる/にげられない/はねやすめ/ハロウィン/もりののろい/みずびたし/まほうのこな/ふういん/こんらん (フラフラダンス)/まるくなる。
- 場・状態異常 (H-it): 天候・地形技、リフレクター/ひかりのかべ/まきびし/ねばねばネット/ねがいごと/みかづきのまい/フェアリーロック/
  マジックルーム/ワンダールーム、ねむる/ねむりごな (ねむり)/へびにらみ (まひ)。
- なやみのタネ (ふみん: H-ab1)、ゆびをふる (全技から選ぶ)、なりきり (ごりむちゅう)、へんしん。

### 共通化候補 (指揮者へ)
- MOVE_FAILED + `HR::stop(false)` (`FailureLogPayload(move, display_reason)`): move_status 全体で多用 (各ファイル private `fail`)。
- `toggle_move_handlers` (技自身の特定イベントのハンドラを attacker から off/on): ねごと/まねっこ/ゆびをふる (na/ma/ya に重複)。
- `_ability_name_to_copy` (うつしえ = H-ms1 と共用)、HP 満タン失敗付き 1/2 回復 (じこさいせい等と共用)。

### 契約・engine の疑義
- `SwitchMem.move_override_types: ArrayVec<Type, 2>` だが jpoke ミラータイプは `list(defender.types)` (追加タイプ込みで最大 5)。
  3 タイプ以上は `unsupported` を立てて先頭 2 つで代用中 → 容量拡張を依頼。

### jpoke の疑わしい挙動 (再現済み)
- みをけずる の HP 消費が `reason="self_cost"` / source 無しで `modify_hp(r=-0.5)` (はらだいこ・みがわりは self_cost)。マジックガード等の扱いが異なる可能性。
- まほうのこな/みずびたし の失敗判定が `name in ("アルセウス", "シルヴァディ")` の完全一致 (別フォルム名は対象外)。
## Phase 3 H-ma1: move_attack {a,ka,sa,ta} (ブランチ実装済み・統合待ち)

### 実施内容
- `handlers/move_attack/{a,ka,sa,ta}.rs` に担当 **252/252 件** (champions 到達可能 176 件 + その他 76 件。見本アイアンテール・かえんほうしゃを除く) を移植。
  単純ラッパ 127 件 (modify_*_stats / apply_* / `_recoil` / `_drain_hp`) は jpoke ソースから一時スクリプトで機械生成、残り 125 件は手書き。
- 単体テスト 41 件 (反動/吸収・交代技・溜め技・天候命中・威力計算・失敗判定・壁/設置物解除・強制交代・トライアタックの乱数消費 等)。
- `tests/diff/supported/H-ma1.json`: 技 89 件 (うち新規 88。効果の全ハンドラ + 付与する揮発状態/状態異常/場のハンドラが移植済みのもの)。
  `panic-unported` 付き release ビルドで `FJ_FUZZ_N=3000 pytest tests/diff -k "not many"` 6051 件全一致 (xfail 0)。
- ひるみ・状態異常・こんらん・にげられない・バインド等を付与する技 66 件は H-vf / H-it の移植待ちで supported 未追加
  (`cands` 判定: 技ハンドラ中の揮発状態/状態異常/場の名前リテラルを辿って全ハンドラ移植済みか)。

### 共通化候補 (a.rs に `pub(super)` で仮置き、ka/sa/ta から `use super::a::...`)
- `pyval_i32` (ON_HIT 値の int 読み)、`fail_move` (MOVE_FAILED/MOVE_IMMUNED + FailureLogPayload + stop(False))、`thaw_attacker`、
  `hp_low_to_power` / `weight_to_power`、`ranked_stat` (`ranked_stats[s]`)、`terrain_is_active`、`break_screens` (レイジングブル H-ma2 も)、
  `clear_spin_effects`、`crash_damage`、`force_switch_random`、`sucker_punch_can_apply` (ふいうち H-ma2 と共用)、
  `charge_volatile` (メテオビーム H-ma2)、`is_rainy`/`is_sunny` (Weather のメソッドにすべき)、`positive_rank_sum`、
  `remove_protect` + `_FAINT_REMOVE_VOLATILES` (フェイント H-ma2)、`thrash_tick` (= volatile.py `あばれる_tick` の複製, H-vf 所有)。

### jpoke の疑義 (挙動はそのまま再現)
- いじげんホール/いじげんラッシュ (フェイントも同様): `volatile_manager.remove` 自身が VOLATILE_REMOVED を出した後に
  ハンドラが同じログをもう一度出す (二重)。`_FAINT_REMOVE_VOLATILES` の "みきり" は揮発状態データに無く常に偽。
- トライアタック: `resolve_secondary_chance` の結果に関わらず `random()` を必ず 1 回引く (ちからずく等で chance=0 でも消費)。
  他の追加効果ヘルパ (chance<1 のときだけ引く) と RNG 消費が異なる。
- アイアンローラーは `value <= 0`、アイススピナーは `value == 0 and not attacker.fainted` で ON_HIT 側の解除条件が不揃い。
- デカハンマー_apply_reuse_block は ON_TRY_MOVE_1 で apply 結果を値にするため、揮発状態の付与に失敗すると技自体が失敗する。
## Phase 3 H-ma2: move_attack {na,ha,ma,ya,ra,wa} (ブランチ実装済み・統合待ち)

### 実施内容
- 担当 171 関数を全て移植 (champions 124 / 全 171、わるあがき は移植済みだった)。単純ラッパ 94 件 (能力変化・状態異常・ひるみ・
  こんらん・反動・吸収・自己解凍) は jpoke ソースから機械生成、残り 76 件は手書き。`gen_core.py` 再実行 (ported arms 212)。
- 単体テスト 38 件 (na 8 / ha 12 / ma 7 / ya 1 / ra 4 / wa 2 + 既存)。jpoke `tests/moves_attack/test_move_{na,ha,ma,yarawa}.py` の
  主要ケースを最小化 (なげつける・ふいうち・はやてがえし・はきだす・みらいよち・ふくろだたき・ミラーコート・みねうち 等)。
- `tests/diff/supported/H-ma2.json`: 63 技 (依存が自ストリーム + 既存移植分だけで閉じるもの: 能力変化系・威力計算系・反動/吸収・
  条件失敗系・なげつける/はたきおとす/ポルターガイスト/むしくい/ついばむ 等)。差分シナリオ `scenarios/H-ma2_{items,power}.json`。
- 差分: 固定 5 本 + ファジング 基本/拡張 各 2,000 件 + slow 400 件 全一致 (xfail 0)。fj-py は共有 .venv を汚さないよう
  `maturin build` → scratch に展開して `PYTHONPATH` で読み込んで実行。

### 未追記 (依存待ち)
- 状態異常 (H-it ailment.rs) 待ち: やけど/まひ/どく/こおり付与の追加効果技、フェイタルクロー、ひゃっきやこう、ふぶき 等。
- 揮発状態 (H-vf) 待ち: ひるみ (ねこだまし・はやてがえし・〜キバ 等)、こんらん、リチャージ、あめまみれ、ブラッドムーン、れんぞくぎり、
  メテオビーム。場 (H-it field.rs) 待ち: みらいよち・はめつのねがい・ひけん・ちえなみ (まきびし)。
- はきだす は たくわえる (H-ms2) が無いと常に失敗するだけなので追記済み。

### 共通化候補 (自ファイル内 `pub(super) fn ma2_*` で仮実装)
- `ma2_recoil` / `ma2_drain` / `ma2_damage_of` (na.rs): `_recoil` / `_drain_hp` の PyVal (ON_HIT 値) 版。common の `_recoil` は `HR<i32>` を返すため ON_HIT から使いにくい。
- `ma2_thaw` (na.rs): self_thaw 技の ON_TRY_ACTION 解凍 (H-ma1 の かえんぐるま・せいなるほのお 等も同じ)。
- `ma2_fail` (na.rs): `MOVE_FAILED(FailureLogPayload(move, reason))` + `HR::stop(false)` (全 move_* ストリームで頻出)。
- `ma2_rainy` / `ma2_sunny` (na.rs): jpoke `Weather.rainy/sunny`。`ma2_last_{physical,special}_damage` (ma.rs): Pokemon の同名プロパティ。
- `ma2_defender_reserved_move` (ha.rs): `_ふいうち系_can_apply` (じんらい = H-ma1 も使う)。`ma2_weight_ratio_to_power` (ha.rs)。
- きのみ系 `ma2_is_ripen` / `ma2_berry_heal_amount` / `ma2_himeri_select_move` (na.rs): jpoke `handlers/item.py` の `is_ripen` 等 (H-it と重複)。
- `_NAGETSUKERU_BERRY_EFFECT_ITEMS` (na.rs): jpoke では はんすう (ability) も参照。

### jpoke 疑義 (再現済み)
- `apply_ailment_to_defender` 等の追加効果ヘルパは ON_HIT/ON_DAMAGE_HIT の値 (実ダメージ int) を bool に置き換える (後続ハンドラが値を読むと影響)。
- フェイント: `volatile_manager.remove` 自体のログに加えて VOLATILE_REMOVED(display_reason="フェイント") をもう 1 回出す。
  `_FAINT_REMOVE_VOLATILES` の "みきり" は揮発状態に存在しない (常に無視される)。
- はきだす_check_can_use: `count == 0` 判定のため count=None のたくわえるでは失敗しない (はきだす_calc_power は 0 扱い)。
- フライングプレス: 静的相性表 × `defender.types` で補正 (ON_CALC_DEF_TYPE_MODIFIER の他の特例を通らない)。
## Phase 3 H-ms1: move_status {a,ka,sa,ta} (ブランチ実装済み・統合待ち)

### 実施内容
- `handlers/move_status/{a,ka,sa,ta}.rs` に担当 157 関数を全て移植 (champions 130 / 非 champions 27)。英字始まりの
  `on_blow_apply` / `on_blow_check_switch_target` / `blow` は a.rs (PHASE3 の担当表どおり)。gen_dispatch 再生成。
- 単体テスト 41 件 (ハンドラ直接呼び出し、最小データ)。
- 差分: `supported/H-ms1.json` に依存の揃った 64 技 (能力変化・回復・いたみわけ・ガードシェア/スワップ・スピードスワップ・
  くろいきり・さいはい・ほえる/ふきとばし・すてゼリフ・テレポート・おきみやげ・コートチェンジ・うつしえ/スキルスワップ・
  テクスチャー/テクスチャー２・つぼをつく・ちからをすいとる・うらみ・さいきのいのり 等)。固定シナリオ
  `scenarios/H-ms1_status_moves.json`。
- 依存判定は「技のハンドラ全移植 + ハンドラ本体が文字列で参照する揮発状態/場/状態異常のハンドラ全移植」で機械判定し、
  `apply_confusion` (こんらん) 経由のあやしいひかり/ちょうおんぱ/てんしのキッス と たんじゅん (H-ab2) 依存の
  シンプルビームを手で除外。残り (状態異常・揮発状態・天候/地形/場の技) は H-it / H-vf のマージ後に追記できる。

### 差分結果
- `FJ_FUZZ_N=500 pytest tests/diff -k fuzz`: 1000 件一致 (xfail 0)。
- H-ms1 の技 + 攻撃技 4 種だけで組んだ重点ファジング (基本 + 拡張、max_turns=20) 4,600 件一致 (xfail 0)。

### 判断・注意点
- `テクスチャー2` の `last_move.type`: スロットの技はスロットの ty、一時技 (slot=None) はデータ値で近似
  (jpoke は Move オブジェクトの type)。非 champions。
- `_INSTRUCT_BLOCKED_MOVES` / テクスチャー2 の判定タイプ上書きは技データに無い名前を含むので名前文字列で比較。
- `さいはい_instruct`: `effect_handlers(Move)` から ON_BEFORE_APPLY_MOVE / ON_STATUS_HIT を `reg.off` → run_move →
  `reg.on` (jpoke の events.off/on と同順。再登録は末尾追加)。
- しっぽきり: `BatonData { boosts: None, volatiles: [(みがわり, hp)] }` (jpoke の `"boosts": {}`)。

### 共通化候補 (指揮者へ)
- MOVE_FAILED ログ + `HR::stop(false)` (`fail`)、`def(c)` (defender unwrap) — a/ka/sa/ta で重複、他の move_* でも必要。
- `pp_consumed_slot` (最後に PP を消費した技のスロット添字; うらみ/さいはい、ms2 側のねごと等でも要りそう)。
- `cure_team_ailment` (いやしのすず/アロマセラピー)、`heal_ratio` (HP 満タン失敗 + 割合回復)、`bench(seat)` の MonRef 反復。
- engine 側 API があると良いもの: `Pokemon::ranked_stat(Stat)` (jpoke `ranked_stats`)、`LastMove` の type 解決
  (`last_move.type`)、サイド場の `is_active(seat, SideField)` (現状 `b.sides[s].slots[f as usize]` 直参照)。

### jpoke 疑義 (再現済み・未修正)
- `いやしのねがい_apply` / `さむいギャグ` / `しっぽきり_check` は `can_switch_at` (とらわれ判定込み) を使うため、
  とらわれ状態だと失敗/交代しない。いやしのねがい・さむいギャグはとらわれでも交代できるはず (テレポート・すてゼリフは
  控え生存のみで判定しており不統一)。
## Phase 3 H-vf: volatile.rs (ブランチ worktree-agent-ac7e9bed5777184bd)

### 実施内容
- `handlers/volatile.rs`: jpoke `handlers/volatile.py` の 132 関数中 **131 を移植** (champions 116/117)。jpoke のモジュール内ヘルパ
  (`tick_volatile` / `remove_volatile` / `can_hit_hidden_target` / `restrict_commands` / `_run_protect` / `HIDDEN_MOVE_ALLOWED_MOVES`)
  は非公開関数。`くちばしキャノン_end_heating` は `__ON_TRY_ACTION` / `__ON_TURN_END` の 2 本。gen_dispatch 再生成。
- 単体テスト 19 件 (jpoke tests/volatiles の要点を直接呼び出しで最小化): こんらん (自傷/解除時は乱数非消費)、メロメロ/ひるみ/リチャージ、
  まもる系 (変化技・自分対象の素通し、接触反撃、ファストガードの実効優先度)、みがわり (肩代わり・消滅・音技貫通)、こらえる、潜伏回避、
  コマンド制限 (ちょうはつ/かいふくふうじ/アンコール/かなしばり + アンコールの差し替え)、やどりぎ、バインド、ほろびのうた (交代中は非瀕死)、
  ねむけ→ねむり、さわぐ (起床・ねむり防止・さわがしい連動解除)、タイプ変更系、おんねん、ころがる/まるくなる。
- 差分: `supported/H-vf.json` に あなをほる/ダイビング/シャドーダイブ/ゴーストダイブ/じしん/なみのり (技側の全ハンドラ=ため技共通部が移植済みで、
  付与する揮発状態も揃ったもの)。固定シナリオ `scenarios/H-vf_hidden.json` (一致)、`scenarios/H-vf_status.json` (まもる/みがわり/ちょうはつ/
  やどりぎ/アンコール/あやしいひかり。技側ハンドラ未移植のため現状 xfail、move_status 統合後に一致確認する)。
  ファジング基本・拡張 各 500 件 一致 (xfail 0、生成シナリオの約 6 割が上記技を含む)。

### 保留・依頼
- `あめまみれ_turn_end` 未移植: `modify_stats(..., reason="あめまみれ")` の `StatReason` に該当 variant が無い (契約 state/enums.rs)。
  jpoke では他に `ぎゃくじょう` / `ムラっけ` も同様 (ability.py)。**StatReason への追加を依頼** (ログ display_reason と ctx.stat_change_reason に出る)。
- 共通化候補: `Battle::set_active_move_pp` の公開 (おんねん で pp=0 書き込みに自前 `set_move_pp` を使用)、
  `is_blocked_by_protect` / `is_blocked_by_wide_guard` / `is_reflectable` (jpoke `Move` プロパティ、ActiveMove のメソッドにすると他ストリーム
  (マジックミラー等) も使える)、ターン終了 1/16 回復 (`self_heal_sixteenth`)。

### 判断・注意点
- `さわぐ_start` は jpoke で値を `True` に置き換えるが、同じ ON_VOLATILE_START チェーンの他ハンドラ (ふくつのこころ・メンタルハーブ・キーのみ・
  ラムのみ・あかいいと) はいずれも「さわぐ」でも True でも不一致なので、Rust は値を素通し (Val=Volatile)。
- `HIDDEN_MOVE_ALLOWED_MOVES` の マグニチュード、`まるくなる_boost_power` の アイスボールは fj-data に無い (jpoke MOVES 未実装) ので省略。
- display_reason は `ReasonStr::Volatile(..)` (文字列は揮発状態名と同一)。
## Phase 3 H-ab2: ability ta/ha/ma 行 (ブランチ完了・統合待ち)

### 実施内容
- `handlers/ability/{ta,ha,ma}.rs`: 担当 161 関数を全移植 (champions 126 / 非 champions 35)。gen_dispatch 再生成 (ported arms 223)。
- 単体テスト 50 件 (ta 17 / ha 18 / ma 10 + 既存)。jpoke tests/abilities の該当ケースを最小化 (ハンドラ直接呼び出し + 登場時・1 ターン対戦)。
- `tests/diff/supported/H-ab2.json`: 特性 108 件 (全ハンドラ移植済みで、未移植の状態異常・揮発・場ハンドラに到達しないもの)。
  ファジング基本・拡張 各 2000 件 一致 (xfail 0)。`panic-unported` ビルドで各 500 件、未移植到達ゼロ。
- 除外 (依存未移植、統合後に追記): ひでり/ひひいろのこどう/メガソーラー (はれ補正), デルタストリーム/はじまりのうみ (場), ハドロンエンジン/ミストメイカー (地形),
  とびだすハバネロ/どくしゅ/どくのくさり/どくのトゲ/ほのおのからだ/ほうし (状態異常), どくくぐつ (こんらん), どくげしょう (どくびし),
  ほろびのボディ (ほろびのうた), でんきにかえる/ふうりょくでんき (じゅうでん), メロメロボディ (メロメロ), もらいび (もらいび揮発)。

### 共通化候補 (ストリーム内は ta.rs に `pub(super)` で置いた)
- `_apply_type_absorb`, `_skin_modify_move_type`/`_skin_boost_power` (+ `_skin_is_exempt`), `_cure_ailment_on_enable`, `_cure_volatile_on_enable`,
  `_apply_contact_counter_ailment`, `_deactivate_strong_weather`, `_overwrite_ability_on_contact` (ab1 の かんそうはだ/よびみず/そうしょく,
  スカイスキン等, せいでんき, パステルベール系, とれないにおい 等でも使う)。
- `_ignore_sandstorm_damage` は ぼうじん_block_sandstorm_damage に展開 (すながくれ等でも使う)。

### 判断・注意点
- **契約**: jpoke ムラっけ は `modify_stats(..., reason="ムラっけ")` と StatChangeReason に無い文字列を渡す (ログ display_reason に出る)。
  `StatReason` に該当値が無いため ma.rs に `Battle::modify_stats` と同手順の private 版 `_modify_stats_moody` を置いた。
  `StatReason::Moody` (="ムラっけ") を契約に追加すれば置換可能 → 指揮者へ依頼。
- メガソーラー: 天候スロットの handler を直接 register/unregister し `weather.current` を書き換える (change_version は進めない, jpoke どおり)。
- `set_form` の戻り値が要る箇所 (てんきや・マイティチェンジ) は `Pokemon::set_form_ex` (pub(crate)) を使用。
- しぜんのめぐみ・マルチアタック は fj-data に技が無い (スキン系の除外リストから省略、到達しない)。
- jpoke 側の疑義: `マルチタイプ_block_item_change` / ARシステム は防がない場合も値を True に置き換える (前段の False を上書き)。そのまま再現。
## Phase 3 H-ab1: 特性 (a/ka/sa/na/ya/ra/wa 行 + ability_paradox)

### 実施内容
- 移植: **204/207** (champions **137/139**)。`ability/{a,ka,sa,na,ya,ra,wa}.rs`、`ability_paradox.rs`。gen_dispatch 再生成。
- 行ファイル共有ヘルパは `ability/a.rs` の `pub(super) mod ab1_shared` (非 pub fn なので port 判定に影響しない)。
- 単体テスト (各行ファイル + paradox、計 32 件): jpoke tests/abilities の代表ケースを最小化 (かちき・がんじょう・かるわざ・ぎたい・
  きけんよち・ごりむちゅう・いかりのこうら・おやこあい・よちむ RNG 消費・こだいかっせい 等)。
- 差分: `supported/H-ab1.json` に特性 144 件。特性を 1 つに固定して全員に持たせるファジング (基本+拡張 各 80 seed/特性) で
  対象 144 件は全一致。`FJ_FUZZ_N=500 pytest tests/diff -k fuzz` 1000 件一致 (xfail 0)。

### supported に入れていないもの
- 依存未移植 (xfail): あめふらし・ゆきふらし・すなおこし・おわりのだいち (天候場), エレキ/グラス/サイコメイカー・こぼれダネ (地形場),
  すなはき, せいでんき (まひ), のろわれボディ (かなしばり), あくしゅう (ひるみ)。依存側 (H-it field/ailment, H-vf) が揃えば追加可。
- **ありじごく・かげふみ・じりょく (差分ハーネス/観測の問題)**: jpoke の ScriptedPlayer は観測盤面上で合法手を計算し、
  観測では相手の未公開特性 (ありじごく等) のハンドラが登録されないため「交代可」と判断 → 本体でもそのまま交代が通る。
  fj ハーネスは `last_available` (本体基準 = とらわれ) を使うので交代コマンドが非合法扱いになり分岐する。ハンドラは一致。
  観測 (observe.rs, Phase 4) かハーネスで合わせる必要あり (指揮者判断)。

### 未移植 (契約変更待ち)
- `ぎゃくじょう_boost_spa_on_half_hp`: `modify_stats(reason="ぎゃくじょう")` → `StatReason` に値が無い (ログ display_reason に出る)。
- `ゆうばく_damage_attacker_on_ko`, `うのミサイル_spit_out_prey`: `modify_hp(reason="ability")` → `HpReason` に値が無い
  (HP_CHANGED の internal_reason に出る)。いずれも jpoke の Literal 外の値 (jpoke 側の型違反)。enums に追加されれば即移植可。

### 共通化候補 (ab1_shared → ability/common.rs)
- `rainy`/`sunny` (Field.rainy/sunny), `max_hits`, `targets_foe`, `log_failure` (FailureLogPayload を attacker に),
  `_apply_type_absorb`, `_apply_contact_counter_{ailment,chip}`, `_trigger_emergency_switch`, `_cure_ailment_on_enable`,
  `_ignore_sandstorm_damage`, `_boost_on_move_ko`, `_deactivate_strong_weather`, ghost_immune_bypass (きもったま/しんがん),
  `_skin_*` (スキン系)、`held_item_name` (`mon.item.name if mon.has_item() else ""`)。H-ab2 (フェアリースキン/フリーズスキン/
  ちょすい/ちくでん/もらいび/てつのトゲ等) も使う。

### メモ
- jpoke の `random.choice` は Rust `choice_index` (random() ではない)。よちむは候補 1 件でも消費。
- MOVES 未収録の技名 (アイスボール・しぜんのめぐみ・マルチアタック・おんがえし等) を含む jpoke の集合は、比較が常に偽なので除外した。
## Phase 3 H-it (item / field / ailment)

### 実施内容
- 移植: champions 174/174、全体 274/275 (`handlers/ailment.rs` 9、`handlers/field.rs` 63、`handlers/item/*`)。
  未移植は `ブーストエナジー_refresh_paradox_charge` のみ (H-ab1 の `ability_paradox.refresh_paradox_charge_state` 待ち、非 champions)。
- 単体テスト: ailment 7、field 11、item 約 25 (各行ファイル + common)。
- `supported/H-it.json`: ハンドラが全て揃った道具 275 件。差分シナリオ `scenarios/H-it_orbs_berries.json` / `H-it_type_items.json`。
- 差分 (`panic-unported` ビルド): 固定 + fuzz 基本/拡張 各 2000 件で不一致 0。xfail 139 件は全て H-vf の揮発状態
  ハンドラ (こだわり・きゅうしょアップ 等) への到達。

### 共通化候補 (各ファイルに private 実装)
- `can_bypass_screen` / `can_bypass_status_guard` (field.rs): ON_CHECK_BYPASS_* の emit。
- `_reset_negative_ranks`、`is_ripen` / `berry_heal_amount`、`add_hits_taken` (item/common.rs)。
- `himeri_pp_restore_cap` / `himeri_select_move_to_restore` (ヒメリのみ)。
- `set_active_move_pp`: engine の同名関数が private のため複製。engine 側を `pub(crate)` にすれば不要。

### 注意
- 同一関数が値型の異なるイベントに登録されているものは `__EVENT` 変種 (例: `こだわり_lock_move__ON_PP_CONSUMED`、
  `キーのみ_cure_confusion__ON_VOLATILE_START`、`マジックルーム_apply__ON_SWITCH_IN`)。
- field の tick 系はマクロ展開せず明示的な `pub fn` (gen_core の検出対象にするため)。

## Phase 3 統合: 観測/合法手 (ありじごく・じりょく・かげふみ)

### jpoke の挙動
- `resolve_command_at` は本体で `last_available_commands` を記録した後、方策には `build_observation(ply)` の盤面を渡す
  (`core/command_manager.py:214-218`)。ScriptedPlayer / RandomPlayer / 既定 Player は**観測上の** `available_commands` で合法手を判定する。
- 観測 (`core/observation_builder.py`) は相手席を mask: 性格まじめ・努力値 0 (keep_ratio)、テラタイプ (open_sheet 以外)、
  特性 (特性候補 2 つ以上かつ未公開なら空特性に差し替え、場のポケモンはハンドラ登録も解除)、持ち物 (未公開なら空)、未公開技の除去、
  選出の公開済みへの絞り込み、`last_available_commands` の再マップ。
- そのため未公開のありじごく/じりょく/かげふみは観測にハンドラが無く交代が合法になり、本体は交代コマンドを**再検査せず実行**する
  (`turn_controller._run_switch_phase` → `run_switch_at`)。

### 実装
- `engine/observe.rs`: `build_observation(seat)` (上記 mask を全て移植。`_mask_command` の required_command_type / 技添字の再マップ含む)。
  jpoke との差: decision_rng は共有せず複製、相手席の代役方策は `FirstLegal` (jpoke 既定 `Player()`)、ログは空 (`copy_logs=False` 相当)。
- `policy_commands(seat)`: 方策が見る合法手。相手の場のポケモンの**未公開**特性/持ち物が ON_CHECK_TRAPPED / ON_MODIFY_COMMAND_OPTIONS に
  foe 側ハンドラを持つとき (`observation_may_change_legality`) だけ観測を作って再計算、それ以外は `last_available` (ホットパス不変:
  bench_playout 1.42 µs/step で変化なし)。`choose_by_policy` の全方策で使用。External には呼び出し中だけ `state.last_available` を
  観測の合法手に差し替えて渡す (fj-py 差分ハーネスはこれを読む)。
- 差分シナリオ `scenarios/obs_trapping_{arena_trap,magnet_pull,shadow_tag}.json` (strict、交代を試みる) 一致。
  supported/H-ab1.json に 3 特性を追加。

### 差分
- 相手 (と一部自分) の特性を 3 特性に固定した重点ファジング (基本+拡張 各 300 seed) 600 件一致。
- `FJ_FUZZ_N=1000 -k "fuzz or fixed"` 2015 件一致 (xfail 0)。

### 残り (Phase 4)
- 観測の decision_rng 共有 (方策が観測上で decision_rng を引く設計の場合に必要)、`OBSERVED_MOVE_INDEXES` を使う方策側の
  技添字変換、相手代役 Player の差し替え API。`policy_commands` の判定は現行データで合法手に影響する mask (相手の未公開特性/持ち物の
  foe 側 trap/command ハンドラ) に限定している — 相手の技・性格・努力値の mask が合法手に効くハンドラが増えたら条件を広げること。

## Phase 3 統合 (完了)

### 実施内容
- 契約: `StatReason::{Moody, Berserk, SyrupBomb}` (="ムラっけ"/"ぎゃくじょう"/"あめまみれ")、`HpReason::Ability` (="ability")。
  いずれも jpoke の Literal 外の値 (jpoke 側の型違反) をログ文字列どおりに表現。`_modify_stats_moody` の複製を `Battle::modify_stats` に置換。
  `SwitchMem.move_override_types` を `ArrayVec<Type, 6>` に (ミラータイプの unsupported 退避を削除)。`Battle::set_active_move_pp` を
  `pub(crate)` にして item/volatile の複製を削除。
- 残りハンドラ移植: ゆうばく・うのミサイル_spit_out_prey・ぎゃくじょう・あめまみれ_turn_end・ブーストエナジー_refresh_paradox_charge
  (+ 単体テスト)。**P6 (lethal) 以外の全 1,586 ハンドラが移植済み**。
- 観測/合法手: 上節 (build_observation + policy_commands)。
- 共通化: `handlers/common.rs` に `def` / `is_rainy` / `is_sunny` / `log_move_failure` / `fail_move` / `fail` / `pyval_i32` / `ranked_stat` /
  `last_damage_received` / `toggle_move_handlers` / `pp_consumed_slot` / `ability_name_to_copy` / `heal_ratio` / `thaw_attacker` /
  きのみ (`is_ripen` / `BerryHeal` / `berry_heal_amount` / `himeri_*`)。`ability/common.rs` に ab1_shared と H-ab2 ta.rs の重複
  (`_apply_type_absorb` / スキン系 / `_apply_contact_counter_*` / `_cure_{ailment,volatile}_on_enable` / `_deactivate_strong_weather` /
  `_overwrite_ability_on_contact` / `_trigger_emergency_switch` / `_boost_on_move_ko` / `ghost_immune_bypass` / `held_item_name` 等)。
  `move_attack/common.rs` に `recoil_on_hit` / `drain_on_hit` (ma2_*)、`sucker_punch_can_apply`、`remove_protect` (+ `_FAINT_REMOVE_VOLATILES`)。
  重複定義を約 45 個削除 (move_status 各ファイルの fail/def、ma2_* 一式、field/volatile の def 等)。
  残した重複: `thrash_tick` (move_attack, AttackCtx) と volatile `あばれる_tick` (EventCtx) はイベント型が違う。`move_status/ta.rs` の
  `fail_r` (ReasonStr 版)。
- engine 修正 (fuzz で発見): **へんしん後の技スロット汚染**。jpoke は Move オブジェクトを直接持つので、へんしん (技リスト差し替え) 後の
  `run_move` finally の `reset()` は旧オブジェクトに効く。fj は ActiveMove が (所有者, 添字) を持つため、新しい技リストの同じ添字
  (例: はどうだん) に へんしん の type/category/power を書き戻し、次の使用が変化技扱いで無言失敗していた。
  `active_slot(_mut)`: 添字の技 id が一致するときだけ同一オブジェクトとみなし、無ければ `pre_transform_moves` の同添字、どちらも違えば
  書き込まない (`set_active_move_{type,category,base_power,pp}`、`consume_pp` の revealed)。
- 差分ハーネス: `scenario_gen.random_scenario_champ` (champions 合法の種族・特性・道具・技 (レギュレーション禁止技除外) で 6 体見せ合い
  3 体選出、テラ・メガ指示混入) と `test_fuzz_champ`、`FJ_FUZZ_START`、`fj_runner --logs` (不一致スナップショットのログ unified diff)。
- supported: `supported/integration.json` に残りの実在技 211・特性 57・道具 1 を追加 → 実在技 516 + ハンドラなし初期分・特性 314・道具 277 全部。
  **champions: 技 512/512、特性 213/213、道具 173/173 (100%)**。

### 差分結果 (`panic-unported` ビルド、xfail 0)
- 固定シナリオ・p2d 全一致。
- 統合前ビルド: 基本 5,000 + 拡張 5,000 一致、champions 10,000 で不一致 1 (上記へんしん) → 修正後 champions 0〜9,999 一致。
- 最終ビルド (共通化後): 基本 5,000 + 拡張 5,000 + champions 5,000 = 15,000 件全一致、`scripts/check.sh` 緑。bench_playout: 1.44 µs/step、clone 605 ns / branch 752 ns (Battle 11,168 B)。

### 性能 (release, `bench_playout`, SharedRandom, ログ無効)
- ハンドラなし 3v3: 1.41 µs/step (26 µs/対戦)。clone 645 ns / branch 885 ns、`size_of::<Battle>()` = 11,088 B。
- **champions 3v3 (ガブリアス@スカーフ/カイリュー@いのちのたま/サーフゴー@メガネ vs ハッサム@オボン/ミミッキュ@タスキ/ドドゲザン@たべのこし、
  特性・変化技込み): 2.08 µs/step (37 µs/対戦、平均 17.8 ターン)**。clone 666 ns / branch 927 ns。

### jpoke の疑わしい挙動 (全ストリームの報告を集約。全て fj で再現済み・未修正)
1. **Literal 外の reason**: ムラっけ/ぎゃくじょう/あめまみれ の `modify_stats(reason=...)`、ゆうばく/うのミサイル の `modify_hp(reason="ability")`
   (StatChangeReason / HPChangeReason の型違反。ctx の reason 比較は全て不一致扱いになる)。
2. **VOLATILE_REMOVED の二重ログ**: フェイント・いじげんホール・いじげんラッシュは `volatile_manager.remove` 自身のログの後に同じログをもう一度出す。
   `_FAINT_REMOVE_VOLATILES` の "みきり" は揮発状態に存在せず常に偽。
3. **追加効果の RNG 消費の不統一**: トライアタックは `resolve_secondary_chance` の結果に関わらず `random()` を必ず 1 回引く (他は chance<1 のときだけ)。
4. **追加効果ヘルパが値を bool に置換**: `apply_ailment_to_defender` 等は ON_HIT/ON_DAMAGE_HIT の値 (実ダメージ int) を bool に置き換える (後続ハンドラが値を読むと影響)。
5. アイアンローラー (`value <= 0`) とアイススピナー (`value == 0 and not attacker.fainted`) で ON_HIT 側の解除条件が不揃い。
6. デカハンマー_apply_reuse_block は ON_TRY_MOVE_1 で apply 結果を値にするため、揮発状態付与に失敗すると技自体が失敗する。
7. はきだす_check_can_use は `count == 0` 判定のため count=None のたくわえるで失敗しない (calc_power は 0 扱い)。
8. フライングプレス: 静的相性表 × `defender.types` で補正 (ON_CALC_DEF_TYPE_MODIFIER の他の特例を通らない)。
9. みをけずる の HP 消費が `reason="self_cost"` 無し / source 無しの `modify_hp(r=-0.5)` (はらだいこ・みがわりは self_cost)。マジックガード等の扱いが異なりうる。
10. まほうのこな/みずびたし の失敗判定が `name in ("アルセウス", "シルヴァディ")` の完全一致 (別フォルム名は対象外)。
11. いやしのねがい_apply / さむいギャグ / しっぽきり_check が `can_switch_at` (とらわれ判定込み) を使い、とらわれ中は交代しない
    (テレポート・すてゼリフは控え生存のみで判定しており不統一)。
12. マルチタイプ_block_item_change / ARシステム は防がない場合も値を True に置き換える (前段の False を上書き)。
13. さわぐ_start は ON_VOLATILE_START の値を True に置き換える (同チェーンの他ハンドラは揮発名との比較なので fj は素通しで等価)。
14. 観測ベースの合法手: 未公開のありじごく/じりょく/かげふみ下で方策が交代を選ぶと、本体は再検査せず交代を実行する
    (`_run_switch_phase` → `run_switch_at`)。実質的にとらわれを無視できる (fj は観測を作って再現)。
15. MOVES 未収録の技名 (アイスボール・しぜんのめぐみ・マルチアタック・マグニチュード・おんがえし等) を含む集合定数がある (比較は常に偽)。

### 残課題
- P6 (lethal, 93 関数) は Phase 6。
- 観測の decision_rng 共有・代役方策 (Phase 4)。
- `event_logs(None)` は全件 (jpoke は現ターン)。

## Phase 4 契約 (完了)

### 実施内容
- fj-core: `ExternalPolicy` を `&mut Battle` に、`try_step` (+ `InvalidCommand`)、`branch_nth`/`advance_reseed` (`branch` は `branch_nth(0)` 経由で
  同一性を保証)、`replace_item_raw`/`replace_ability_raw` (観測マスクもこれを使用)、`with_observation` (観測で消費した decision_rng を本体へ
  書き戻す = jpoke の共有の再現)、`obs_stub` (観測の相手代役方策、既定 FirstLegal)、観測由来盤面の `build_observation` は素の copy、
  `event_logs(None)` = 現在のターン。単体テスト `contract_tests::phase4`。
- workspace に rayon 1.12 / arrayvec。fj-search (config/eval/search/fork/policy/sim_eval) と fj-py (convert/errors/data/battle/search/sim) の
  型・署名スケルトン (本体 `todo!`)。担当表は docs/CONTRACT4.md。
- 差分: `FJ_FUZZ_N=300 -k "fuzz or fixed"` 1315 件一致、`scripts/check.sh` 緑。bench_playout: 1.44 µs/step、clone 605 ns / branch 752 ns (Battle 11,168 B)。


## S5-COMPAT (Python 互換層)

### 実施内容
- `fast_jpoke.compat`:
  - `Command` (生成物 `compat/command.py`): jpoke `Command` と同じ名前・値・順序。**62 メンバー** (STRUGGLE/FORCED + 6 種 × 0〜9。
    設計書の「72 名」は誤り)。メソッドは `_command_base.py` (jpoke と同挙動、STRUGGLE/FORCED が `is_move` になる点も同じ、
    identity hash)。`Command.of(str|Command|jpoke Command)`、`commands_to_enum(scores)`。
  - TeamSpec ヘルパ (`team.py`): `mon_spec` (add_pokemon kwargs 形に正規化、None→既定、evs 0..32 の Mapping=部分/6 列=全置換、
    能力値キー別名 H/A/B/C/D/S 等、`megaevolved`/`resolve`)、`from_build` (bot `PokemonBuild`/`meta.Build`/Mapping/属性オブジェクト)、
    `team_spec`、`validate_spec` (名前の既知判定のみ。最終判定は `fj.check_team`)、`mega_name`。
  - `compat.data`: jpoke.data 互換の読み取り Mapping (POKEDEX/MOVES/ITEMS/ABILITIES/TYPES/TYPE_MODIFIER/NATURES/NATURE_MODIFIER/
    MEGA_STONES/MEGA_POKEMONS/LEARNSETS、`get_type_effectiveness`)。値は凍結 dataclass (静的フィールドのみ、リストは tuple)。
    データは生成物 `_data_gen.py` (zlib+base85 の JSON 145 KB、初回アクセスで展開 ~0.15 s) でネイティブ非依存。
  - `compat.mega`: `get_mega_base`/`get_mega_forms` はネイティブ優先、無ければ Python 実装 (`py_*`, jpoke と同じ構築・後勝ち)。
    loose=True は「完全一致が空 かつ 括弧なし名」のときだけ `strip_form(base)==name` の和 (括弧付き未登録名は {})。
- `fast_jpoke/__init__.py`: ネイティブの公開名を再輸出 (古いビルドではあるものだけ)。`fast_jpoke.data`: `_native.data` の型付きラッパ。
  `_native.pyi` (CONTRACT4 署名)、`py.typed`。
- 生成器 `tools/codegen/gen_compat.py` (`--check` あり。jpoke 更新時に再実行)。鮮度は pytest `test_generated_up_to_date` でも検査。

### テスト (`tests/compat`, 0.5 s)
- 24 passed: Command/compat.data/mega(Python 実装) の jpoke 全件突合 (全種族・全技・全 learnset・相性表)、TeamSpec 正規化と
  jpoke `add_pokemon(**spec)` の受理。
- 10 xfail (`needs_native`, ネイティブに属性が無いと run=False): ネイティブ mega API の jpoke 全種族一致・loose の Python 実装一致、
  `data.species/move/is_known/type_effectiveness/resolve_species/mega_stones` の一致、`check_team`/`PreparedTeam` の受理。
  S5-PY マージ後は自動で実行される (属性があれば通常テスト)。

### 申し送り
- 例外を Python 側で多重継承定義する場合 (errors.rs のコメント) は `python/fast_jpoke/` に置くことになる → 統合時に調整。
- `scripts/check.sh` に `gen_compat.py --check` を足すとよい (指揮者所有のため未変更。pytest 側で検査済み)。
## S4-OBS: 観測 (build_observation) の jpoke 一致確認

### 実施内容
- `engine/observe.rs` の mask 実装 (P2-D/契約時点) は jpoke `core/observation_builder.py` と一致していたため本体ロジックは変更なし。
  差分用の状態ダンプ `Battle::obs_diff_dump` (`#[doc(hidden)]`) を追加: 性格・努力値・個体値・実数値・テラタイプ・特性/本来の特性/
  公開フラグ・道具・技 (pp, revealed)・pre_transform_moves・選出・予約・required・last_available・observer/from_observation/snapshot・
  seed/reseed_count・rng/decision_rng 指紋、最後に両席の `available_commands` (自席ライブ = ハンドラ付替えの検証、相手 snapshot)。
- 単体テスト: `_mask_command` の技添字再マップ・未公開技/控えの除去・予約クリア、switch フェーズの required (後攻生存→Move)、
  代役 `obs_stub` の配置、観測由来盤面からの観測 = 素の複製。
- `tests/diff/test_observe.py`: 方策呼び出し (行動・瀕死交代・割り込み交代) ごとに、(a) 観測ダンプ、(b) fj `policy_commands` が方策に
  見せた合法手 vs jpoke 観測上の自席合法手、(c) 観測の複製を両席の合法手の先頭で 1 step 進めた結果 (状態 + ログ + 再ダンプ。
  代役・from_observation 補完・マスク後のハンドラ登録・ターン途中 step を含む) を jpoke と比較。固定シナリオ + fuzz 基本/拡張/champ、
  slow (ext + champ 各 100 seed)。変異テスト (required 条件を壊す) で検出することを確認。
- 差分: fuzz ext + champ 2,200 シナリオ (観測レコード約 7.8 万) 全一致。`FJ_FUZZ_N=100` で tests/diff 678 件一致、test_observe slow 込み 130 件一致。
- decision_rng 共有は契約の `with_observation` (契約テスト済み) で充足。代役は `obs_stub` (既定 FirstLegal = jpoke `Player()`)。
- `policy_commands` の判定拡張は不要 (上記 (b) が全一致。相手 mask が自席合法手に効くのは現行データでは trap/command 系の未公開特性・道具のみ)。

### 共有ファイルの変更 (S5-PY 所有)
- `fj-py/src/diff.rs`: `run(scenario, obs_log)` に観測フック引数を追加し、`run_observe_scenario` / `observe_record` を追加。
- `fj-py/src/lib.rs`: `run_observe_scenario` の登録 1 行。

### 発見事項 (jpoke の挙動、再現のみ)
- jpoke 観測は既定 `copy_logs=True` (ログ履歴を引き継ぐ)、fj は空ログ。エンジンは emit 前後のログ件数差しか見ないため進行は一致
  (継続 step の比較でも確認)。方策が観測のログ履歴を読む用途では差になる。
- `_mask_command` は active 無しの非 selection フェーズで `OBSERVED_MOVE_INDEXES[None]` の KeyError (fj は技コマンドを全て捨てる)。実戦では到達しない。
- `SwitchPolicy::FallbackCopy` は decision_rng を複製して引く (探索 sim = 観測由来盤面の観測は複製なので正しい)。本物の盤面の方策として
  使うと jpoke `TreeSearchPlayer.fallback` (観測 = 共有 decision_random を進める) とずれる → 本物の盤面では External + `with_observation` を使うこと。
## S4-POL (bot 方策・並列 sim_eval)

### 実施内容
- `fj-search/src/policy.rs`: `BotPolicy::choose` (Bot = BotPolicyPlayer `sim_eval.py:482-503` / PlainMinimax = `_best_command` トップ経路)、
  `into_switch_policy` (External closure。統計・トレース・エラーは `PolicySink`、エラー後は合法手の先頭)、`fallback_shared`、
  `fill_from_belief`、`switch_risks` (`query_calc_damages` = jpoke `Battle.calc_damages`)、`penalize`、`best` (Python タプル比較の再現)、
  `tiebreak`、`move_value`、`BotParams::default` (bot d5589d2 の定数)。観測は `with_observation`、探索 sim の自席割り込みは FallbackCopy。
- `fj-search/src/sim_eval.rs`: `PreparedTeam::new` (= `Pokemon::new`)、`play` (catch_unwind、status 優先 Panic > InvalidCommand > Unsupported > Ok、
  探索 sim・観測の unsupported は `b.unsupported` に集約)、`play_many` (rayon par_iter、threads 指定時は専用プール、deadline 後は None)。
- `tests/search/ref_bot.py`: bot 方策の縮約コピー (jpoke 上。bot 行番号を明記)。本物の bot `BotPolicyPlayer` と 40 戦で判断列・勝敗一致を確認済み。
- `tests/search/test_bot_parity.py`: 6 体チーム (scenario_gen の supported) / 選出 3 / 信念は本当の型と別型を混在 / 10% minimax。
  毎判断 (turn, seat, scores 順序・ビット一致, cmd) + 勝敗・ターン・top/blind_calls を比較。quick 2 戦 + slow 300 戦。
  fast_jpoke の `sim_eval_many(trace=True)` / `BotParams` / `BotPolicy` (S5-PY) が無い間は skip。

### 結果 (S4-SRCH 未着地のため evaluate_commands の最小実装を一時的に当てて検証。未コミット)
- パリティ: 910 戦 (seed 2026×300, 7×600, 1×10) 全一致、unsupported 0。
- 速度 (release, 1 戦, 6 体・選出 3, depth 1): 1 スレッド中央値 3.3 ms / p90 7.9 ms (中央 13 ターン)。300 戦: 1 スレッド 1.27 s、8 スレッド 0.17 s。
  jpoke ref は約 250 ms/戦。目標 ≤2 ms は未達 (必達 ≤5 ms は達成)。探索本体 (S4-SRCH) 着地後に再計測する。

### 申し送り
- `play_is_deterministic_and_thread_independent` / `choose_without_belief_is_blind_fallback_on_shared_rng` は evaluate_commands 待ちで `#[ignore]`。
- `PolicySink.trace` を `Option<Arc<Mutex<Vec<_>>>>` に変更 (両席で共有し判断順に並べるため。policy.rs 内のみ)。
- `CmdKind::of` は GIGAMAX/ZMOVE を Move にするが、`best` は bot と同じく kinds 外として扱う (`bot_kind`)。
- `BotPolicy.search.max_depth` を max_plies として 1 回の evaluate_commands に使う (反復深化はしない)。
## S4-SRCH (fj-search 探索)

### 実施内容
- `eval.rs`: `py_min` / `total_hp_ratio` / `evaluate` (judge_winner 副作用込み、extras は `v not in (±inf)` 判定) /
  `eval_extras` (active 欠如で None) / `blend` (Python の 2 引数 min/max と組み込み min を再現、逐次加算)。
- `search.rs`: `Searcher` (toplevel_commands・resolve_estimated・score_commands・score_command (minimax/blend)・
  evaluate_node・best_command・node_limit_reached・wire_policies)、`evaluate_commands` (max_nodes は jpoke 同様この呼び出し中無効、
  `obs.policies` は終了後に復元)、`iterative_deepening` (depth 1 は締切なし、締切超過は深さ破棄)、`probe`
  (`resolve_command_at("action")` の前準備 → `with_observation` → 反復深化、panic は `SearchError::Engine`)。
  - Nested: `obs.policies[me] = External(closure)`。closure は `sim.with_observation(me)` で obs2 を作り
    `FallbackCopy` 配線の新 Searcher で `best_command(obs2, max_plies)`。closure は `'static` で `SearchCtl` を借用できないので、
    入れ子の打ち切り・ノード数・unsupported はスレッドローカルに記録し、外側が各 `try_step` 直後に回収する
    (方策は step と同じスレッドで同期的に呼ばれるので並列タスク間でも混ざらない)。
- `fork.rs`: 専用 rayon プール (スレッド数ごとにキャッシュ)、`par_score_commands` = 分岐 (i,j) 単位で並列評価 →
  i ごとに j 昇順で fold。子は `obs.branch_nth(k)`、終了後 `advance_reseed(|my|*|opp|)`。エラーは走査順で最初のもの。
- テスト: 単体 12 件 (py_min/blend 境界、手動 branch+fold との一致、branch_nth 子 = branch 子、並列=逐次
  (minimax/blend × Fallback/Nested × 深さ 1,2 を同じ obs で反復)、Nested の入れ子探索、不正コマンド伝播、締切で深さ破棄、
  反復深化 = 同じ obs で depth 1→2、並列+max_nodes は Config エラー、max_nodes 打ち切り、probe が phase を戻す)。
- パリティ: `tests/search/core_parity_gen.py` (jpoke で `_ProbePlayer` 相当の MinimaxPlayer。champions 6 体・先頭 3 選出・
  open_sheet・k=0..3 ターン進めた局面、minimax/Fallback/blend(w=0.6,wv=1.5)/extras(0.05,0.1) を巡回) →
  `crates/fj-search/tests/core_parity.rs` (`FJ_CORE_PARITY=<json>`、逐次と Rayon(4) の両方で `probe` と比較)。
  固定セット 24 局面を `tests/search/data/core_parity.json` に置き `cargo test` で常時検査。`tests/search/test_core_parity.py` (slow) は生成→cargo。

### 結果
- jpoke と scores ビット一致: **998/998 局面** (depth 1: 899, depth 2: 99。逐次・並列とも)。2 局面は jpoke 側が
  `resolve_move_at` の IndexError で落ちる (seed 1560, 1915。探索 sim 内で技添字が範囲外。除外)。
- 性能 (release, 逐次, `probe` 全体): depth 1 中央値 **215 µs** (p95 338 µs)、depth 2 中央値 7.4 ms (p95 72 ms)。

### 判断・注意
- PHASE4_5 §2.5 の「子 = `obs.branch_nth(base + k)`」は誤り: fj-core の `branch_nth(k)` は親の `reseed_count` からの相対なので
  `branch_nth(k)` が正しい (base を足すと depth 2 以降 = reseed_count≠0 の obs で並列だけずれる。修正済み、テストで検出)。
- `SearchCtl::nodes` は入れ子探索のノードも含む (診断用)。
- 未検証: belief あり (`fill_from_belief`, S4-POL) の toplevel 経路、Nested の入れ子内で起きる不正コマンド (外側 sim の不正は検証済み)。
## S5-PY: fj-py PyO3 面 (完了、fj-search 結合は S4 マージ待ち)

### 実施内容
- `errors.rs`: `FastJpokeError` / `UnknownNameError(+ValueError)` / `InvalidCommandError(+ValueError)` / `EngineError(+RuntimeError)`。
  `create_exception!` は単一継承のため `type(name, bases, dict)` で生成し `PyOnceLock` に保持 (`__module__="fast_jpoke"`)。
  `catch_engine` が panic を `EngineError("<msg> (seed=, turn=)")` に変換 (PanicException を外に出さない)。
- `convert.rs`: 名前→ID (`""`=None, 性格 `""`=まじめ)、TeamSpec (`to_kwargs` 形。未知キーは ValueError、evs/ivs は dict 部分上書き|6 要素、
  能力値キーは hp/atk/.. と H/A/B/C/D/S・acc/eva)、belief (`by`, 挿入順)、`j_to_py`。diff.rs の MonSpec 解析を `mon_from_json`/`option_from_json` として移動。
- `data.rs` (`_native.data` サブモジュール、`sys.modules` 登録): `resolve_species`/`species`/`move`/`item`/`ability`/`nature`/
  `type_effectiveness`/`type_chart`/`all_names`/`is_known`/`mega_stones`/`get_mega_base`/`get_mega_forms(loose=)`。dict は jpoke 順。
  mega API は top-level にも。loose: 括弧なし名で未登録なら `strip_form(s)==name` の全フォルムを POKEDEX 順に dict.update (同ストーン後勝ち)。
- `battle.rs`: `check_team` (名前・技数・未移植効果。持ち物でメガシンカする場合はメガ形態の特性も検査)、`PreparedTeam`
  (PreparedTeam を直接構築: S4-POL の `PreparedTeam::new` に依存しない)、`Battle` 全メソッド。`step`/`play_out`/`probe` は `py.detach`。
  `play_out(policies=)` の方策は呼び出し中だけ差し替えて復元、BotPolicy のエラーは `PolicySink` から送出。
- `search.rs`/`sim.rs`: `SearchConfig` (検証: max_depth 1..8, threads≥1, 並列+max_nodes 不可, time_limit≥0)、`ProbeResult`、`BotParams`、
  `BotPolicy`、`sim_eval_many` (deadline は perf_counter 秒 → Instant 換算、空ジョブは即 [])、`SimOutcome`。

### 判断・注意
- (Phase 4/5 統合で変更: 検査は fj-core `try_step` に移し、選出外の交代先は許可。下記統合節参照)
  **jpoke より厳格な点**: `Battle.step` は存在しない技スロット・選出外の交代先を `InvalidCommandError` にする (jpoke は型しか検証せず
  IndexError、fj-core では panic で盤面が壊れる)。イベントを起こさない構造検査のみなので合法手の判定は jpoke と同じ。
- `available_commands` はターン間 (phase="") では行動コマンド (`available_action_commands`)。
- 控えの個体を**攻撃側**にした `calc_damages` は fj-core `foe()` が panic → EngineError (統合で ValueError に変更) (防御側が控えは可。bot `_switch_risks` の用途)。
- `Vec<u8>` は PyO3 で bytes になるため `selected` は u32 で返す。
- テスト `tests/py/` (40 passed / 7 xfail)。xfail = fj-search の todo!() (probe/switch_risks/BotPolicy play_out/sim_eval_many と、その GIL テスト)。
  S4 マージ後に xfail が消えることを確認すること (`call_or_xfail` は "not yet implemented" のみ xfail)。
  GIL テストは別スレッドの時刻記録が呼び出し区間内にあるかで判定 (ハピナス 6 体の無限戦で play_out を ≥50ms 回す)。
- bot venv (MS Store CPython 3.11.9, uv venv): `maturin build` の `fast_jpoke-0.1.0-cp311-abi3-win_amd64.whl` を展開して import・対戦・mega API 動作確認
  (python3.dll は MS Store 版にも同梱。インストールは未実施)。

## Phase 4/5 統合 (完了)

### テスト・パリティ
- `scripts/check.sh` 緑 (fmt / clippy -D warnings / cargo test / `gen_compat.py --check` を追加 / pytest)。
  fj-search の `#[ignore]` 2 件を解除。tests/py の xfail は全て通常テストに (`call_or_xfail` 削除)。
  - test_probe は `open_sheet=True` に (False だと観測マスクで相手の未公開技が消え scores が空。jpoke も同じ)。
  - GIL の probe テストは depth 2 (depth 3 だと 13 s かかる)。
  - `data.is_known("item"|"ability"|"type", "")` = True、`type_effectiveness("", t)` = 1.0 (jpoke の表に "" がある)。
- slow テスト (最適化後に再実行):
  - `pytest tests/search tests/compat -m "slow or not slow"`: 39 passed。内訳は bot parity 300 戦の判断列・勝敗一致、
    core parity 1000 局面 (jpoke 側例外の 2 局面を除く 998 一致)、compat (native)。
  - tests/diff `FJ_FUZZ_N=300 -k "fuzz or fixed"`: 2330 passed。
- 検証の追加:
  - **belief 経路**: bot parity の信念 (本当の型と別型が混在) で検証済み。
  - **Nested の入れ子内の不正コマンド**: jpoke の行動フェーズ probe では発生しない
    (depth 1: 0/6000 seed、depth 2: 0/3000 seed)。交代フェーズの観測 (相手の required=Move) からのみ起きる。
    単体テスト `nested_inner_invalid_command` (Nested・逐次・Rayon で `Abort::Invalid{seat:1, Switch(1)}`、Fallback は Ok) と
    jpoke 参照 `tests/search/test_nested_invalid_ref.py` (`Invalid command type for op: SWITCH_1.`) で一致を確認。
- PHASE4_5 §2.5 の `branch_nth(base+k)` を `branch_nth(k)` (相対添字) に修正。

### 頑健性 (Python から届く fj-core の panic)
- `Battle::try_step` が `command_in_range` を変更前に検査し、範囲外なら `InvalidCommand` を返す (盤面は不変)。
  - 範囲外の例: 存在しない技スロット、team 外の交代先。
  - 選出外の交代先は通す: jpoke の from_observation 補完が使うため。S5-PY の check_structure より緩く、jpoke 互換。
  - fj-py の `check_structure` は削除 (core 側で検査)。
- `try_query_calc_damages`: 攻撃側が控えなら Err → Python では `ValueError`。
  - jpoke も 479 技中 478 で ValueError を出す。例外はなげつけるの持ち物なしで、jpoke は [0] を返す (既知の差)。
- Python API fuzz 3000 seed で EngineError 0。

### S5-BENCH (`bench/`, `crates/fj-search/examples/bench_search.rs`)
- データ:
  - `python -m bench.make_data` → `bench/data/teams.json`。中身は bot の team2 (現行)、相手 100 (pdb_single 上位 60 種の最頻型)、
    候補 180 (1 枠を 30 種プールで差し替え)。
  - `python -m bench.common` → `sim_jobs.json` (400 件、gitignore)。
  - `python -m bench.make_positions` → `positions.json` (200 局面、jpoke 所要時間付き)。
- 実行:
  - `cargo run --release -p fj-search --example bench_search -- sim|probe|clone|prof|sample`。prof は `--features prof`。
    sample は Windows 用の RIP サンプラで、COFF シンボルと DLL の呼び出し元を推定する。
  - `python -m bench.sim_eval_bench --full --jpoke 20`。
- 結果 (release, 8 スレッド機。sim_eval は policy=bot・depth 1・6 体見せ合い・3 体選出):

| 項目 | 最適化前 | 最適化後 | jpoke |
|---|---|---|---|
| sim_eval 1 戦 中央値 / p90 (1 スレッド) | 5.0 ms / 8.6 ms | **1.5 ms / 2.7 ms** | 290 ms (同ジョブ 20 戦、判断トレース 20/20 一致) |
| 8 スレッド スループット | 1.18k 戦/s | 3.0〜3.6k 戦/s | — |
| 18,200 戦 wall (8 スレッド) | 16 s | **5.4 s** (+ Python でのジョブ構築 1.8 s) | 約 1.5 h (1 スレッド換算 290 ms × 18,200) |
| decision probe depth 1 中央値 (200 局面) | 215 µs (S4-SRCH 計測) | **91 µs** (p95 221 µs)、scores 200/200 一致 | 16 ms |
| depth 2 完走 ≤1.5 s | — | 100% (逐次 中央値 8.9 ms / max 261 ms、8 並列 中央値 2.5 ms) | 中央値 1.59 s / max 29.6 s (40 局面) |
| time_limit 1.5 s で depth 3 到達 | — | 逐次 30% / 8 並列 50% | — |
| clone / branch | 1000 / 1170 ns | 320 / 261 ns | — |
| 探索 1 分岐 (branch+step+評価) | 7.7 µs | 2.35 µs | — |

### 最適化 (全てパリティ維持)
1. **rng**: 遅延 twist (必要な語だけ 16 語単位)、`init_by_array` の定数表化・レジスタ化。MT の seed と 1 回の draw は 3.4 → 2.0 µs。
2. **branch**: `clone_without_log` で rng と decision_rng を複製しない (子は reseed で置き換えるため)。Box 2 個と 5 KB のコピーが減る。
3. **子の MT を並列初期化**: `Random::new_many::<L>` で独立な L 本を交互に進め、命令レベル並列にする (1 本あたり 2.0 → 0.63 µs)。
   探索 (`score_command` の minimax/blend) は `child_rngs` で 4 本ずつ事前に初期化して子に渡す。
   `Random::new(seed)` は seed の純関数なので結果は変わらない。`LazyRandom::get` の初期化は `#[cold]`。
4. **状態の Clone をビット複製に**:
   - `state/pod.rs` で Pokemon / PlayerState / SwitchMem / BatonData を `ptr::read` で複製する。
     ArrayVec の要素ごと複製と細かい memcpy が探索時間の 2 割強を占めていた。
   - 健全性は全フィールドを `..` なしで分解し `Copy`/`Pod` を要求する検査関数で保証する。フィールドを追加すると、非 Copy ならコンパイルエラーになる。
   - 構成要素の小さな状態型は `Copy` に。
- 残りのホットスポット (sample): step_inner 本体 (インライン展開込み) 約 4 割、execute_hit 1 割、resolve_commands_at 6%。
  MT 初期化は 1 分岐あたり 0.6 µs がまだ残る。

### 残課題
- jpoke との既知の差: 控えのなげつける (持ち物なし) の calc_damages。jpoke は [0]、fj は ValueError。
- depth 3 到達率は締切 1.5 s で 30〜50%。根の手数が多い局面 (交代 + テラ/メガ) で depth 2 が重い。
- `bench_search sample` は Windows 専用。backtrace クレートは windows-gnu では dlltool が無くビルドできないため、object の COFF シンボル表で代替している。

## S5-BOT: 利用側アプリ 用バックエンドと A/B (2026-12-22 に利用側リポジトリへ移設。以下は当時の記録で、パスは移設前のもの)

### 実施内容
- `利用側アダプタ` (`fast_jpoke` 本体の import では読み込まない。bot の import は各関数の呼び出し時):
  - `decision.py`: `probe` = bot `decision._probe` の差し替え (同じ引数・戻り値。キーは bot の jpoke `Command`)。前処理
    (`_opponent_lineup`/kwargs/同期) は bot と同じ規則を fj データで実装 (bot 行番号を doc に)、探索は `fj.Battle.probe`。
    TUNABLE は呼び出しごとに bot `decision` の現在値。`probe_result` (深さ・秒)、`choose_action`/`choose_switch` (後処理は bot)。
  - `sim_eval.py`: `FastSimulator` (`JpokeSimulator` 互換。policy bot/minimax)、`play_batch` (並列)、`prefetch_into`
    (pipeline `CachedSim.prefetch` の置き換え)、`belief_index`、`bot_params`。
  - `mega.py`: `MEGA_STONES` (遅延 Mapping)、`mega_name`/`can_mega`/`is_mega`、`mega_base_of`/`mega_forms`/`build_mega_index` (team_preview 同値)。
  - `_bot.py`: bot の読み取り専用 import (利用側アプリの src を sys.path に足す)。`engine_from_config`。
- `利用側 ab_engine`: bot の jpoke 経路と fj 経路を同じ入力で比較 (decision: 記録局面 408 + 生成局面、深さ固定・締切なし、
  scores ビット一致・リスク・Action、fj は逐次/並列。sim_eval: 結果・判断回数・play_batch。mega。`--reach`)。bot の
  `decision._probe` / fj `probe` は実行時だけ包んで scores を取る (ファイルは変更しない、`sys.dont_write_bytecode`)。
- `利用側アプリの統合メモ`: 切替手順 (wheel、bot に当てる diff、config `"engine"`、A/B、既知の差)。
- テスト `利用側テスト/` (10 件 0.8 s。bot が無ければ 3 件 skip)。

### 結果 (詳細は 利用側統合メモ.md §3)
- **不一致 0**: decision depth 1 記録 408 / 生成 200、depth 2 記録 20 / 生成 20 (逐次・並列とも)、sim_eval 500 戦 (+ play_batch = 逐次)、
  mega 1294 名 + team_preview 380 スプライト (bot venv = MS Store 3.11.9 + abi3 wheel の .pyd で実行)。
- 速度 (choose_action 中央値): depth 1 16 ms → 0.3 ms (x56)、depth 2 0.5〜1.1 s → 3〜5 ms (x160〜200、並列 8 で 1.7 ms)。
  sim_eval 1 戦 253 ms → 2.5 ms (Python 込み)、play_batch 976 戦/s。depth 3 到達率 (1.5 s, growth=100) 逐次 38% / 並列 8 65%。

### 判断・注意
- bot の型 (PokemonBuild/BattleState/Command/SimError) は bot を import して使う。bot の private 関数のうち前処理は fj 側に複製
  (jpoke データに依存させないため)、後処理 (`_best` 等) は bot のものを呼ぶ (二重実装を避ける)。
- `FastSimulator` は check_team の未移植効果・対戦中の unsupported/panic を SimError にする (jpoke より厳格)。seed は u32 のみ。
- depth 3 で `resolve_move_at` の技スロット範囲外 (jpoke と同種の IndexError) が並列計測で 9/181 局面 → EngineError。
  jpoke の depth 3 とは未突合。Rust の panic メッセージが stderr に出る。
- `team_preview.mega_forms("シャリタツ")` は bot の現挙動で [] (loose=True で改善可。bot 側判断)。
## Phase 6 lethal (致死率計算)

jpoke `core/lethal.py` (計算エンジン) と `handlers/lethal.py` の LethalFn 93 個を移植した。**93/93 移植済み** (`tools/port_status.py --stream P6`)。

### 構成
- `fj-core/src/lethal/`
  - `freq.rs`: 頻度 `Freq`。普段は u128、溢れたら多倍長に昇格する。頻度は 16^ヒット数で増え、20 ヒットで u64 を超える。
    `Freq::ratio` は Python の `int / int` と同じく正しく丸めた f64 を返す。
  - `dist.rs`: `LState{value, ability_enabled, item_enabled}` → 頻度 のソート済み分布。`add_dist` / `subtract_dist` は畳み込み・フラグ AND・クリップ。
  - `mod.rs`: エンジン本体と公開 API。
    - jpoke の `_lethal_loop` / `_run_move` / `_calc_damage_dist` / `_apply_damage(_by_branch)` / `_get_handlers` と同じ順序・同じ分岐で書いている。
      全 HP 分岐の `full_hp_damage_modifier`、`damage_from_hp` (半減・一撃・がむしゃら・みねうち・おやこあい合成) も同様。
    - `call_lethal` は `LethalFn` 全 93 個の網羅 match。gen_core は変更していない。jpoke に新しい LethalFn が増えるとコンパイルエラーになる。
  - `Battle::calc_lethal(seat, moves, critical, move_secondary, max_attack, resume_from)` / `calc_lethal_monitor` (jpoke の `monitor=` 相当)。
    計算は `self.clone()` 上で行い、元の Battle は変更しない。
  - `LethalHitResult` は jpoke と同じ構成。hp_counter / damage_counter / min・max_damage / lethal_probability / `add` (`__add__`) を持つ。
- `fj-core/src/handlers/lethal.rs`: LethalFn 93 個。半減実・ランク変化技はマクロで定義するが、呼び出しを `pub fn 名前(...)` 形式にして移植済み判定に掛かるようにした。
- `fj-py/src/lethal.rs`:
  - `fast_jpoke._native.calc_lethal(battle, seat, moves, *, critical, move_secondary, max_attack, resume_from, monitor)`。GIL を解放する。
  - `LethalHitResult` クラス。分布は `{(hp, ab, it): int}`、頻度は Python int。
  - 差分用の `run_lethal_scenario`。

### 検証
- 単体テスト (`lethal/tests.rs`): `tools/gen_lethal_golden.py` が jpoke から 109 ケースを生成する。
  - 群は基本 / 特性 / 道具 / 固定ダメージ / 技 / ターン終了。各群で全ヒットの分布と計算後の状態 (monitor) が一致する。
  - ほかに resume_from、加算、多倍長頻度、damage_from_hp。各テストは 0.01 s。
- 差分 (`tests/diff/lethal_diff.py`、pytest は `test_lethal_diff.py`):
  - シナリオを 0〜8 ターン進めた局面で、各技・連続技・技の列・急所・追加効果・resume_from を問い合わせ、結果列 (フラグ込み分布) と monitor を比べる。
  - シナリオは 3 種類。
    - champions 実型 (bench/data/teams.json)
    - champions 合法ランダム
    - 致死率ハンドラ持ちを多めに混ぜた全種族ランダム
  - **3,000 シナリオ・41,636 クエリで不一致 0**。93 ハンドラ全てに到達することを計測で確認した。
- Python API: `tests/py/test_lethal_api.py`。

### 性能 (`bench/bench_lethal.py`、champions 型の初期局面、各攻撃技 max_attack=3)
| | 1 クエリ |
|---|---|
| jpoke | 0.82 ms |
| fast_jpoke (PyO3 呼び出し込み) | 0.015 ms (**約 53 倍**) |

### 共有ファイルの変更
- `fj-core/src/lib.rs` と `handlers/mod.rs`: `pub mod lethal;` を追加。
- `fj-py/src/lib.rs`: `mod lethal;` と `lethal::register(m)?;` を追加。
- `fj-py/src/diff.rs`: `run` を `run_battle(scenario, obs_log, snaps_on)` に分けて Battle を返すようにした。挙動は変えていない。
- `tools/port_status.py`: LethalFn (キーなし) は `handlers/lethal.rs` の `pub fn` 名で移植済みと判定する。

### jpoke の癖 (そのまま再現)
- メテオビームの lethal ハンドラは `boosts["spa"] += 1` でランクを ±6 にクランプしない。
- 状態異常・揮発状態の付与はレジストリを通さない直接代入で、登録イベントは発火しない。
- 攻撃側が倒れた分岐 (いのちがけ) があると、そのラウンドの残りを打ち切る。

## 最終統合 (master 22fd38c 以降)

### depth 3 の「技スロット範囲外」(S5-BOT 申し送り)
- 再現: `利用側 ab_engine` の到達率と同じ 200 局面 (記録 100 + 生成 100、瀕死除外 193) で max_depth=3・締切なし → 23 局面が
  `EngineError: index out of bounds: the len is 4 but the index is 4|5` (逐次・並列とも決定的)。backtrace は
  `run_interrupt_switch → 方策 (Nested の入れ子探索) → try_step → resolve_action_order → resolve_move_at`。
- 原因 (jpoke も同じ): 割り込み交代待ちの盤面から入れ子 sim が `step` すると、交代フェーズは `is_new_turn()==false` で予約済みの
  `Switch(i)` を消費せず、同じ step 内で割り込みが解消した後の行動順決定が `Switch(i)` を技スロット i として解決する。
  i ≥ 技数で範囲外、i < 技数では無言でスロット i の技になる (両エンジン同じ。評価は誤るが一致はしている)。
- jpoke 突合: 4 局面 (rec T4 / rec T2 / gen:7:2 / gen:7:28) を bot の jpoke `decision._probe` depth 3 で実行し、全て
  `IndexError: list index out of range` (`command_manager.resolve_move_at` ← `speed_calculator.resolve_action_order`)。jpoke 側のバグ。
- 対応 (意味論を jpoke に合わせる): `Battle::resolve_move_at` は範囲外で `panic_any(MoveSlotOutOfRange)` (型付きペイロード)。
  fj-search `probe` は `SearchError::MoveSlot`、fj-py は新例外 `fast_jpoke.MoveIndexError(EngineError, IndexError)` に変換
  (`except IndexError` も `except EngineError` も捕まる)。`fj_core::panic_message` に共通化 (sim_eval の Panic メッセージも同じ)。
- stderr: fj-py の import 時に panic フックを入れ、fj-* クレート内の panic (全て catch_unwind で例外 / SimStatus になる) の
  既定メッセージ出力を抑止。`FAST_JPOKE_PANIC_TRACE=1` で従来どおり表示。他ライブラリの panic は元のフックに委ねる。
  slow テスト `test_depth3_move_slot_error_is_index_error_without_panic_spam` (gen:7:2、逐次と 4 並列、stderr に "panicked" が無い)。
- `interrupt="fallback"` では入れ子探索が無く、該当 23 局面とも正常終了する。

### 差分で見つかった fj のバグ (修正済み)
- **へんしん後のうらみ** (champions fuzz seed 10997): jpoke `Pokemon.find_move` は現在の技に無ければ `pre_transform_moves` を探す
  (2026-12-06 の jpoke 修正) が、fj は `get_move` 相当だった。メタモンが へんしん (PP 消費) → うらみ で fj だけ MOVE_FAILED。
  `Pokemon::find_move_slot` / `move_slot(_mut)` を追加し、jpoke の `find_move(pp_consumed_move_name)` 6 箇所 (うらみ ×2、さいはい ×2、
  ぶきみなじゅもん、ヒメリのみ選択) を置換。`ActiveMove::from_slot` はへんしん前のスロットでも `active_slot` が元のスロットへ解決する。
  固定シナリオ `scenarios/transform_spite.json` (修正前のビルドで不一致を確認)。

### テスト結果 (全て不一致 0・xfail 0)
- `bash scripts/check.sh`: 緑 (cargo test 458、pytest 233)。`pytest -m slow`: 1,405 passed。
- `FJ_FUZZ_START=10000..25000 (3,000 刻み) FJ_FUZZ_N=3000 -k "test_fuzz or fixed or p2d"`: 6 × 9,029 passed (fuzz 54,000)。
  修正前に回した seed 10000〜15999 × 3 種 (18,000) で上記 1 件の不一致を検出。
- `FJ_FUZZ_START=30000/32000 FJ_FUZZ_N=2000` lethal + observe: 2 × 12,016 passed。lethal 単独 seed 20000〜21999: 2 × 3,000 passed。

### その他
- `calc_lethal` / `LethalHitResult` を `fast_jpoke` 直下に公開 (`_native.pyi` に型)。
- release wheel (`maturin build --release` → `target/wheels/fast_jpoke-0.1.0-cp311-abi3-win_amd64.whl`、1.1 MB) をクリーンな
  uv venv (CPython 3.11.15 / 3.13.11) に入れ、README の使用例が全て動くことを確認。
- README を全面改訂 (概要・ビルド・使用例・速度・一致保証)。冒頭にサマリ節を追加。


## jpoke 追従 2026-12-21 (ブランチ sync/jpoke-2026-12-21、jpoke 230614bef..b81c35672)

`../jpoke/.internal/api_feedback/fast_jpoke_sync.md` の 5 件。codegen (`gen.py` / `gen_core.py` / `gen_compat.py --check`) は差分なし。

### 対応
1. **`calc_damages` の控え攻撃側**: fj は元から常に ValueError。文言を jpoke に合わせた (`… は場に出ていないため、ダメージを計算できません。`)。
   「控えのなげつける」の API 差は解消。
2. **`get_mega_forms` の接尾辞なし名**: `fj_data::mega::mega_forms_by_name` (完全一致優先 → `MEGA_STONES` 走査順で base を初出順、
   同じストーンは先勝ち = jpoke `_MEGA_FORMS_BY_SPECIES`)。`get_mega_forms(name, loose=)` の `loose` は互換のため受けるだけ (無効)。
   compat の Python 版も同じ規則。全種族 + 接尾辞なし名で jpoke と一致。`利用側アダプタの mega.mega_forms("シャリタツ", idx)` は
   `["メガシャリタツ"]` になる (bot の team_preview も jpoke 経由で同じ結果)。
3. **再開 step (`_filter_resume_commands`)**: `Battle::try_step` は `!is_new_turn()` なら `filter_resume_commands` で席ごとに
   `Option<Command>` に絞り、捨てた席は検証も予約もしない (`step_inner` は `[Option<Command>; 2]`)。
4. **turn_controller**: `run_switch_phase` 末尾で未消費の予約済み交代を実行、`run_move_phase` は観測由来盤面で予約の無い枠を
   (割り込み解決も含め) 飛ばす、`step_inner` 末尾で `is_new_turn()` なら残り予約を全破棄。
   - jpoke 参照局面 `tests/search/test_nested_invalid_ref.py` は InvalidCommand → スコアに変わり、fj も同値 (bit 一致、Rust
     `nested_inner_invalid_command` を更新)。固定 core parity (`tests/search/data/core_parity.json`) を新 jpoke で再生成
     (`extras-d2-23` の SWITCH_1 だけ変化、fj と一致)。
   - **depth 3 の MoveIndexError**: 以前の再現 (記録 100 + 生成 100、瀕死除外 193 局面、max_depth=3・締切なし、並列 8) で
     例外 23 → **0**。slow テストを `test_depth3_resume_step_has_no_move_slot_error` (逐次 = 並列、depth 3 完走) に置換。
     `MoveIndexError` 型は残す (想定外の内部エラー用)。
5. **観測の推定値**: fj-core `ObservationEstimate` / `EstimateEvs` (state/battle.rs)、`Battle::set_observation_estimates(observer, &[(idx, est)])`
   (範囲外は Err)、`Battle.obs_estimates: [Option<Arc<[Option<ObservationEstimate>; 6]>>; 2]` (複製で共有)。`mask_seat` /
   `mask_pokemon` / `mask_ability` / `mask_item` / `mask_moves` / `mask_command` を jpoke と同じ埋め方に (dict 努力値は jpoke と同じく
   set_evs 2 回 = keep_ratio の丸め 2 回、補った技は revealed=false・計 4 つまで、選出は添字順に n_selected まで、候補手は
   本来の合法手に MOVE_x / SWITCH があるときだけ)。
   - fj 独自: 観測由来の盤面 (`build_observation` の結果) には推定値を持たせない (再マスクしないので不要。探索 sim の複製で
     Arc の参照カウントを触らない)。推定値の登録がある席は `policy_commands` の近道を使わず観測を作る。
   - PyO3: `fj.Battle.set_observation_estimates(observer, {idx: est} | None)`。est は `fast_jpoke.ObservationEstimate`
     (python/fast_jpoke/observation.py、jpoke と同じ frozen dataclass)・jpoke の `ObservationEstimate`・同じキーの dict のどれでも可。
   - `利用側アダプタ.decision`: `tunables()` に `OBS_FULL_LINEUP` / `OBS_KEEP_STATS` (既定 0)、`register_obs_estimates`
     (bot `_register_obs_estimates` 5f6f94b と同じ規則)、`build_battle/probe/probe_result(..., estimates=None)` (None = bot の OBS_* に従う)。

### 差分テスト
- シナリオに `obs_estimates` (席ごと `{添字: {nature, evs, item, ability, moves, selected}}`) を追加し、jpoke / fj の両ランナー
  (通常・観測) で登録。固定シナリオ `scenarios/obs_estimates.json` (推定値の全種 + とんぼがえりの再開 step)。
- 観測差分の継続 step (`_cont`) は jpoke 側も再開時は `_filter_resume_commands` 後に検証 (Battle.step と同じ)。
- bot A/B (jpoke `_probe` vs fj `probe`, OBS_* 3 通り、深さ固定・締切なし): depth 1 75 局面 × 3、depth 2 9 局面 × 3 とも
  ビット一致。pytest `test_probe_obs_estimates_match_bot` (3 通り)。

### テスト結果
- `bash scripts/check.sh` 緑 (cargo test fj-core 426 / fj-data 6 / fj-search 27 + core_parity 1、pytest 240)。
- `pytest -m slow` 1,405 passed (core parity 1,000 局面は新 jpoke で生成して全一致)。
- `FJ_FUZZ_START=40000 FJ_FUZZ_N=1500 pytest tests/diff -k fuzz`: 9,000 passed (diff 3 種 + observe 3 種、不一致 0)。

### 性能 (同じ機械で master と交互に計測。負荷のゆらぎ ±10% 程度)
| 項目 | master | 本ブランチ |
|---|---|---|
| play_out champ (µs/step) | 4.09〜4.34 | 4.04〜4.32 |
| Battle clone / branch (ns) | 667〜746 / 430〜562 | 624〜762 / 647〜787 |
| probe depth 1 中央値 (200 局面) | 155 µs | 166 µs |
| probe depth 2 完走 逐次 中央値 / p95 | 16.6 / 186 ms | 19.0 / 256 ms |
- step はほぼ同等。branch は 1 回あたり +150〜200 ns 程度遅く見える (Battle が 16 B 増。原因未特定)。depth 2 の増分は
  再開 step で以前は打ち切られていた入れ子探索が最後まで進む分 (InvalidCommand/MoveIndexError が無くなった) を含む。
- depth 3 (193 局面、締切なし、並列 8): 中央値 258 ms / p90 3.6 s / max 26 s、例外 0。

## T7: 状態ベースの将来価値 Φ の移植 (2026-12-21, feature/future-value)

bot `future_value.py` / `decision._ProbePlayer` (ffaa10f) の Φ を fast-jpoke の探索に移植。設計は bot
`docs/reports/status-move-eval-design-2026-12-21.md` §3.2・§3.4・T7。

### 実装
- `fj_search::future_value`: `FvParams` (FV_* 12 個)、`RootTables::build` (簡易式のダメージ割合・素早さ・技の有無・設置の相性。
  calc_damages は使わない)、`future_value` (Φ自分 − Φ相手)、`FvCtx`。Python の 2 引数 min/max (第 1 引数優先)・加算順まで同じ。
- `SearchConfig.fv_w` / `fv`。`iterative_deepening` が観測 (根) で `FvCtx` を 1 回作り `SearchCtl.fv` で配る。葉の評価
  (`Searcher::leaf_eval`、入れ子探索・合法手なしの評価も) に有限なら `fv_w * Φ`。fv_w = 0 なら何もしない (従来とビット一致)。
- depth 1 の根の手ごとに葉の `Φ − Φ根` を積む (スレッドローカル `FV_ACC`、入れ子の葉も評価順に入る = bot `_fv_acc`)。
  並列は分岐 (i, j) ごとに集めて j 昇順で連結 → 逐次と同じ平均。`ProbeResult.fv_delta`。
- fj-py: `SearchConfig(fv_w=, fv_params=)`、`ProbeResult.fv_delta`、`Battle.future_value(seat, params, root)`、`Battle.set_volatile`。
- 利用側アダプタ: `DEFAULTS` に FV_W + FV_* (13 個)、`SUPPORTED` (bot `_fast_unsupported` が読む)、`probe(fv_out=)`、
  `choose_action` で bot の `fv_tiebreak` を使う。

### パリティ (差 < 1e-9 が DoD、実測はすべてビット一致)
- Φ 単体: `tests/search/fv_parity_gen.py` が bot `future_value.py` (jpoke 上) で計算した固定データ 61 局面 (手作り 16 + 乱数 45、
  根・葉で 122 値、各項・パラメタ変種を含む) → `tests/search/test_future_value.py` 全一致。
- probe: `利用側テスト/fv_probe_gen.py` が bot の jpoke 経路 (`decision._probe`、ENGINE=jpoke) で作った固定データ 15 実行
  (4 局面 × {既定, blend+H2, OBS_*+EVAL+ALIVE} の depth 1 と depth 2 ×3、入れ子の割り込み交代あり) → scores 90 + fv_out 86 値が
  逐次・並列 (3) ともビット一致、交代リスク一致、`choose_action` (fv_tiebreak 込み) の手・スコア一致。
- FV_W = 0: 既存の core_parity / bot parity / 利用側テスト緑、`利用側 ab_engine --quick` 不一致 0。

### 判断時間 (`利用側 fv_timing`、記録 200 + 生成 100 局面 (293 判断)、choose_action、time_limit 1.5 s、growth 100、逐次)
| depth | 設定 | 平均 s | p50 | p95 | 最大 | 5 s 超 | 到達 (2/3) | 補助技を選んだ数 |
|---|---|---|---|---|---|---|---|---|
| 2 | base (FV_W=0) | 0.026 | 0.012 | 0.117 | 0.265 | 0 | 293/0 | 8 |
| 2 | obs (OBS_* のみ) | 0.091 | 0.066 | 0.290 | 0.775 | 0 | 293/0 | 15 |
| 2 | c-fv1 (OBS_* + FV_W=1) | 0.093 | 0.068 | 0.290 | 0.748 | 0 | 293/0 | 63 |
| 3 | base | 0.383 | 0.050 | 1.500 | 1.500 | 0 | 179/114 | 11 |
| 3 | c-fv1 | 0.204 | 0.091 | 1.500 | 1.501 | 0 | 251/42 | 63 |
- Φ 自体の増分は約 2% (obs → c-fv1)。増分の大半は OBS_FULL_LINEUP (相手の控えの分岐)。§3.4 (平均 1 s 以下・5 s 超 0) を満たす。
- depth 3 は c-fv1 だと depth 2 が重く到達率が下がる (growth=100 の見積もり)。T8 で growth の較正が要る。

## 根の利得行列・混合均衡・枝刈り (branch root-matrix、2026-12-21)
- `SearchConfig.collect_matrix` → `ProbeResult.matrix`: 根の 自分の手×相手の手 の評価値。scores は不変。
- `solve_matrix_game` (RM+、相手の型が複数の世界なら世界ごとに別戦略) と `inner_nash_k` (内部ノードの値を混合均衡に)。既定オフ。
- `SearchConfig.prune`: 内部ノードの αβ。子の乱数は (i, j) の番号で決まるので、根の scores・行列・Φ の増分・reseed 系列は枝刈りなしとビット一致。
  bot の実ログ 477 判断で手・評価値が一致、約 4 倍速い。統合側は `SUPPORTED` の "PRUNE" / "ROOT_MATRIX" で対応を知らせる。

## jpoke 追従: スターアサルト・たこがため、ミラーアーマーの例外 (branch sync/unsupported、2026-12-22)
- jpoke `feature/bot-feedback-unsupported` に追従。codegen を再生成し、技 2 つと揮発状態たこがためを移植。固定シナリオ 3 件
  (`octolock_*`・`meteor_assault`) と fuzz の対象 (`supported/integration.json`) に追加。
- ミラーアーマー: 発生源の無い低下 (`Battle.modify_stats` は常に source=None) で panic していた。jpoke も同じ盤面で
  AttributeError になる誤りだったので、jpoke から直した。発生源の無い低下と、たこがためによる低下はそのまま受ける。
- `MOVES` に 2 技増えたので、ゆびをふるの抽選候補 (= 同じ seed での結果) は以前と変わる。
- 発生源の無い低下は、しろいきりで消え、まけんき・かちきを発動させる (両者で一致)。盤面の同期には下の `set_boosts` を使う。

## 学習した価値関数 (branch value-net、2026-12-22)

- `crates/fj-search/src/value_net.rs`: 陣営ごと 86 特徴量 → `logit = f(自分,相手) - f(相手,自分)` (隠れ層なし / ReLU)。重みはテキストファイル。
  `SearchConfig(vf_w, vf_path)`、葉 = `(1-vf_w)*従来 + vf_w*logit/k`。既定 `vf_w=0` で無効 (従来どおり)。
- `Battle.vf_samples` (学習データ用の特徴量)、`SearchConfig.vf_value` (検査用)。学習・評価の手順は bot `scripts/value_net/`。
- bot 統合: `VF_W` / `VF_MODEL` (重みは bot `decision.VF_DIR/vf<番号>.txt`)。観測は `OBS_FULL_LINEUP`・`OBS_KEEP_STATS` = 1 が前提。
- 特徴量の定義や順番を変えるときは新しい版を足す (「価値関数の特徴量の版」の節)。

## 盤面同期: 画面で確定した値をそのまま入れる (branch sync/set-boosts、2026-12-22)
- jpoke `feature/bot-feedback-set-boosts` に追従: `Battle.set_boosts` (全能力を絶対値で設定、無い能力は 0)、
  `set_ailment(force=True)` (タイプ・特性の判定、ラムのみ等なし)、`set_weather` / `set_terrain` の `overwrite=True`
  (同じ天候・地形が既に有効なら残りターンだけ合わせる)。いずれもイベント・ログなし。既定の挙動は不変。
- 統合 `decision.py`: 同期の順を HP → 状態異常 → PP → 場 → ランクに変え、上の API を使う。ランクは最後に全能力を設定するので、
  `start()` の登場時特性 (いかく等) や場の効果 (シード・かぜのり等) で動いた分が残らない。bot の `_sync_boosts` と同じ規則。
- bot 側の同じ修正が入っていないと jpoke 経路と一致しない。固定データ `利用側テスト/data/fv_probe.json` は修正後の bot で再生成した。
- `利用側 ab_engine`: bot の既定エンジンが fast_jpoke になってから fj 同士の比較になっていたので、jpoke 経路に固定した。
  生成局面のランクに命中・回避を追加。
- 残り: 天候・地形が観測に無いとき (bot は追跡していない) は、登場時特性による天候・地形が残る。登場時に消費された持ち物も戻さない。

- 2026-12-22 jpoke megaevol 追従: get_mega_forms を括弧付きフォーム (シャリタツ全/フラエッテ(えいえん)) 可・リージョン/キョダイ/テラスタル不可・無印フラエッテ不可に。mega.rs `mega_forms_by_name` と compat/mega.py を同規則に、メガフラエッテの base は フラエッテ(えいえん)。

## タイプの変化・登場時 1 回の特性の設定 (branch sync/types、2026-12-24)
- jpoke `feature/bot-feedback-types` に追従: `Battle.set_type_override` / `get_type_override` / `set_ability_activated` /
  `get_ability_activated` (`(seat, idx)` 指定、イベント・ログなし、場の個体のみ)。交代・フォルム変化・メガシンカで戻り、
  copy・観測・探索で保たれる。ログや技効果から盤面を組み直すときは `start()` と `set_volatile` の後に呼ぶ。
- へんげんじざい・リベロの発動を使用条件の判定の後 (ON_TRY_MOVE_1 の 60) へ。溜め技だけ ON_MOVE_CHARGE でも判定する。
  まもる系・みちづれの連続使用、かえんのまもり、しめりけ、姿を隠した相手の判定の優先度も jpoke と同じに変更。
- タイプの変化は後から起きたものが有効 (`SwitchMem::clear_type_changes`)。
- テクスチャー２: 観測で未公開の技が落ちると `LastMove.slot` の添字がずれ、panic するか別の技のタイプを見ていた。技のデータ値を読むよう修正。
- 差分テスト: 状態の比較に `types` と `ability_activated` を追加。シナリオの `setup` で開始直後に両 API を適用できる。
  `random_scenario_types` (タイプ変化に絞ったファジング) と固定シナリオ 5 件を追加。
- 同じ seed でも、上の優先度が関わる対戦の結果は以前と変わる。

### 続き: まもる系・ソウルビート・ポルターガイスト・のろい (branch sync/types、2026-12-25)
- まもる系は、相手の行動が残っていなければ失敗する (`Battle::has_pending_action`。相手が行動済み・交代済み・行動できない)。連続使用の判定より先に見る。
- ソウルビートの HP 不足・ポルターガイストの持ち物なしの判定を ON_TRY_MOVE_1 の 30 へ (失敗したら へんげんじざい は発動しない)。
- ゴーストタイプでない へんげんじざい・リベロの のろい は、対象が自分に決まってからゴーストタイプになる (自分を呪う)。
- 固定シナリオ `curse_protean`・`protect_last_action` を追加し、`random_scenario_types` の技にも加えた。

## 途中の盤面の設定: 経過ターン・直前の技・遅れて働く効果 (branch sync/state、2026-12-25)
- jpoke `feature/bot-feedback-state` に追従 (省略時の挙動と乱数の消費は不変):
  `set_ailment(count=, elapsed_turns=)` (もうどく: 受けたダメージの回数、ねむり: 減ったカウント。ねむりで `count` を省くと、その経過で
  まだ眠っていることを条件に抽選。`force=True` は値を渡せば同じ状態異常も入れ直す)、`set_volatile(bind_damage_ratio=, source=)`、
  `activate_side_field(amount=)` (ねがいごとの回復量、みらいよち・はめつのねがいのダメージ)、`set_last_move` / `get_last_move`。
- 差分テスト: 状態の比較に、状態異常の経過・最後の技・失敗したかを追加。`setup` で上の API を適用できる。
  `random_scenario_state` (ファジング) と固定シナリオ `resume_midgame` を追加。
- 将来価値: 重み `FV_SLEEP_HP` を追加 (既定 0 = 従来とビット一致)。1 なら ねむり・こおり・ねむけ の損を、どく等と同じく
  「倒されるまでのターン数」でも頭打ちにする。残り HP がわずかな相手を、倒すより眠らせておく方が高く評価されていた。

## 探索中の急所・追加効果の固定 (branch feature/chance-expect、2026-12-25)
- `SearchConfig(critical_mode="guaranteed_only")` (`CriticalMode::GuaranteedOnly`、探索専用で jpoke に無い): 急所率 1 のときだけ急所。
  急所の判定は従来どおり乱数を 1 回引く (他の乱数の並びは変わらない)。
- `SearchConfig(effect_chance_threshold=x)`: 既存の `BattleOption::effect_chance_threshold` を探索 sim に入れる。1.0 なら確実な追加効果だけ残る。
- どちらも既定 None = 盤面の設定のまま (従来とビット一致)。
- 固定されず 1 標本のまま残る乱数: 同速の行動順、連続技の回数、行動の可否 (まひ・こんらん・メロメロ・こおり)、状態の続くターン数、
  `resolve_secondary_chance` を通らない特性・持ち物の確率 (せいでんき等の接触反応、のろわれボディ、クイックドロウ、せんせいのツメ、
  きあいのハチマキ、だっぴ、しゅうかく)、ランダムな選択 (ふきとばし等の交代先、ムラっけ、スターのみ、ねごと、ゆびをふる、
  つぼをつく、テクスチャー2)、きまぐレーザー。

## 命中・撃破乱数の期待値 (branch feature/chance-expect、2026-12-25)
- `SearchConfig(chance_k=k, chance_center=c)` (`SearchConfig::chance`、探索専用で jpoke に無い。既定 None = 従来とビット一致):
  1 回の step の中の命中と撃破乱数を分け、勝率 `1/(1+exp(-k(v-c)))` の期待値を評価値に戻す。決着は 1 / 0。分かれ目の無い step は従来と同じ値。
- 仕組み: `Battle::chance` (`state/chance.rs`) が Some の間だけ分かれ目を記録する。同じ盤面・同じ乱数から結果を 1 つずつ変えて step をやり直す
  (`Searcher::step_and_expect`)。同じ道筋の途中の交代先は読み直さない。`nodes` にはやり直しも数える。
- 枝刈り: 子の窓は「残りの確率が全部勝ち / 全部負けでも外れる」値 (`Expect::child_window`)。枝刈りなしとビット一致。
- 近似: 撃破乱数は倒せる目と倒せない目の 2 つで、それぞれ平均ダメージ。判定はその一撃のダメージと残り HP だけで見る。連続技とみがわりへの攻撃は
  撃破乱数を分けず平均、命中は 1 発目だけ分ける (2 発目以降は `accuracy_fix_threshold` のまま)。1 step で最大 6 か所、超えた分は従来どおり。
  急所・追加効果・行動の可否・同速などは分けず、全部の道筋で 1 標本のまま。

## 特性・持ち物による技の無効の問い合わせ (branch fix/fv-immunity、2026-12-25)
- `engine/immunity.rs`: `move_nullified(att, dfn, mv)` と `floats(mon)`。2 体だけの作業用の盤面で既存のハンドラを動かすので、控えどうしでも調べられ、
  無効にする特性の表を持たない。かたやぶり系・かがくへんかガス・とくせいガード・特性を無視する技を含む。Python は `Battle.move_nullified`。
- 将来価値の簡易ダメージと接地の判定をこれに替えた (どしょく・こんがりボディ・うなぎのぼり・ぼうおん・ぼうだん・かぜのり・ふうせん・くろいてっきゅう 等)。
  価値関数の入力も同じ表を使うので、該当する個体がいる局面では値が変わる。
- 攻撃側は今の残り HP のまま調べる (はやてのつばさ の優先度の上昇が、じょおうのいげん 等に防がれるかが変わる)。

## 技の途中で作った盤面の複製 (branch fix/foe-inactive、2026-12-25)
- 探索が `foe(): … は場に居ない` で落ちる不具合の修正。jpoke `fix/copy-mid-move` と同じ変更 (jpoke も同じ手順で `ValueError`)。
- 原因: 強制交代 (ドラゴンテール・レッドカード等) で出た個体の ききかいひ・だっしゅつパック の交代先は、`run_move` の途中で方策に問い合わせる。
  その盤面の複製では `run_move` の残りが実行されず、主体の照合をしない技ハンドラが残る。以後どの技が当たっても強制交代が起き、
  場を離れた相手に バインド が付いて `バインド_damage` の `foe()` で panic していた。panic しなくても先の読みが誤っていた。
- 修正: 実行中の技を `MoveExecMon::running` に積み、`copy` / `branch_nth` の複製先で `finish_suspended_moves` (run_move の finally と同じ後始末)。
  勝敗ログの抑制区間も複製先では閉じる。技の途中でない複製の結果は変わらない。
- 差分テスト: 固定シナリオ `copy_mid_move` (jpoke 側の修正が入っていないと不一致になる)。

## タイプ相性表の修正 (branch fix/type-chart-fighting、2026-12-25)
- jpoke の同名ブランチに追従: かくとう → どく・むし を 1.0 → 0.5。codegen の再生成だけ。

## 探索の共通乱数と、起こりやすい結果への固定 (branch fix/common-rng、2026-12-25)
- 背景: 探索は (自分の手 × 相手の手) の各マスを別の乱数の 1 標本で読み、応手の最小を取るので、たまたま悪い標本の応手が選ばれていた
  (例: こおり の相手が溶けた列だけが最悪値になる)。
- `state/event_rng.rs`: 固定されずに残っていた抽選 (行動判定、確率で発動する特性・持ち物、持続ターン、連続技の回数、同速、ランダムな選択) を
  `Battle::event_*` に集めた。既定は従来と同じ順・同じ数の `rng` を引く (jpoke とビット一致)。
- `SearchConfig(common_rng=True)`: 同じ局面の子を全部同じ乱数で読む (`Battle::branch_common`)。乱数の列を揃えるだけでは、途中で引く数が手ごとに
  違うとずれるので、出来事は (seed, 種類, 個体, 何回目か) の鍵で決める。1 回の探索は 1 標本なので、確率は seed の違う盤面を複数読んで平均して表す。
- `SearchConfig(likely_events=True)`: 上の出来事を最も起こりやすい結果にする (確率は p > 0.5 のときだけ起きる、持続ターンは中央 (ねむりは 3)、
  2〜5 回の連続技は 3 回)。同速とランダムな選択は起こりやすさに差が無いので抽選のまま。
- どちらも既定オフ・互いに独立。枝刈り・並列の有無で結果は変わらない。

## 持ち物を失うと解ける こだわり (branch fix/choice-lock-item-lost、2026-12-26)
- jpoke の同名ブランチに追従。`Battle::change_item`: 新しい持ち物がこだわり系 (`ItemState::is_choice`) でなければ、揮発状態 こだわり を外す
  (持ち物の増減のログの直後、登録と ON_ITEM_GAINED の前)。別のこだわり系に替わったときは残る。
- `こだわり_restrict_commands`: 持ち物が無効 (マジックルーム・ぶきよう) の間は制限しない。
- 持ち物なしのまま直接付与した固定は残り、制限も働く (観測盤面の持ち物の差し替えは `change_item` を通らない)。
- 差分テスト: 固定シナリオ `choice_lock_*` 5 件。

## 価値関数の特徴量の版 (branch feature/value-features-v3、2026-12-26)
- 背景: 版 1 (86 個) は「何が付いているか」だけで残りターンを持たず、ほろびのうた・天候・トリックルームの残りや まもる の連続使用が変わっても
  値が動かなかった。
- `value_net::Version`: 版 2 (117 個) は、版 1 を先頭にそのまま残し、後ろに `value_ext::EXT_FEATURES` の 31 個を足す。重みファイルは先頭の
  `<版> <特徴量数>` で見分ける。版 1 の重みでは足した分を計算しない (値・葉の時間とも以前と同じ。葉 1 回 約 2.5us、版 2 は 3.0us、天候・フィールドが
  あるときだけダメージ表を計算し直すので 約 4.5us)。
- 足したもの: ほろびの残り、まもる系が選べるか・次は失敗するか、アンコール・かなしばり・かいふくふうじ・じごくづき・バインドの残り、選べる技の割合と
  封じで失っているダメージ、ねむり・こおり の経過、次のターン終了時の HP の増減、ねがいごと・みらいよち の予約、天候・フィールド・トリックルームの
  残りと「それが有ることでの対面表の差 x 残り」・HP の増減。
- 入れないもの: ちょうはつの残り (phi_taunt にある)、壁・おいかぜの残り (版 1 にある)、もうどく の段階 (a_tox にある。HP の増減には反映)、こんらんの残り
  (実戦では見えない)。未対応: ウェザーボール・ソーラービーム・朝の日差し系の天候による変化、サイコフィールドの先制技の無効。
- Python: `vf_samples` / `leaf_samples` の `version` (既定 1)、`value_feature_names(version)`。

## ほろびのうたのカウント (branch fix/perish-count、2026-12-26)
- jpoke の同名ブランチに追従。`ほろびのうた_apply` / `ほろびのボディ_apply_perish_song_on_contact` の付与を count=3 → 4 (使ったターンの終了時に残り3、4回目のターン終了でひんし)。外から入れる count の意味は不変。
- 差分テスト: 固定シナリオ `perish_song` / `perish_body`。

## 根で読む自分の手の指定 (branch feature/root-subset、2026-12-26)
- `SearchConfig(root_commands=[...])`: 根の自分の手を指定したものだけ読む (既定 None = 全部、選べない手は無視)。浅く読んだ上位の手だけを
  深く読み直すため。子の乱数は全部の手の中での番号で決めるので、読んだ手の score・行列の行・Φ の増分は、全部読んだときとビット一致
  (テスト `root_commands_rows_match_full`。枝刈り・並列・共通乱数の有無によらない)。

## 共通乱数の探索の高速化 (branch feature/search-speed、2026-12-26)
- 値・手・Φ の増分は変えない (変わるのは `nodes` と時間だけ)。対象は `prune` + `common_rng` + minimax + `chance` なし。それ以外の探索は従来の経路。
- `Battle::common_key`: 盤面の状態を全部入れた 128 bit の鍵。フィールドを足すと自動で入るか、コンパイルエラーになる。設定・推定値・外部方策の中身は
  入れないので、使い回しは 1 回の反復深化 (`SearchCtl::run`) の中に限る。
- `fj-search/src/ordered.rs`: 同じ盤面の値の使い回し、前の深さと最近効いた手による並べ替え、幅の無い窓での確認、入れ子探索の回避
  (自分のターン途中の交代先をどれにしても値が窓の同じ側に出るなら、`max_plies` 手の入れ子探索をしない)。
- 入れ子探索を省いた分岐では、そこで起きるはずだった不正コマンドのエラーも出ない (αβ で切った分岐と同じ扱い)。
- `LazyRandom`: 同じ seed の MT の初期化を使い回す。`value_net::Layer::apply`: AVX で 8 出力ずつ (足す順番は同じ)。
- 試して入れなかったもの: 手がかりの無い局面を先に 1 手浅く読む (1.4 倍遅くなった)。
- 決着の `±0.0` の符号だけは、読む順番で変わりうる (大小は同じ)。
## 特性のカウントとひんしの延べ回数の設定 (branch feature/ability-count、2026-12-26)
- jpoke `feature/bot-feedback-ability-count` に追従: `Battle.set_ability_count` / `get_ability_count` / `set_fainted_count` / `get_fainted_count`
  (スロースタート の経過、そうだいしょう の補正率、これから登場する そうだいしょう)。観測でも未公開の特性のカウントを引き継ぐ。
- 差分テスト: 正規化した状態に `ability_count` を追加。固定シナリオ `setup_ability_count_*` と、途中盤面のファジングに 2 特性を追加。

## 攻撃を受けた回数 (branch feature/times-hit、2026-12-26)
- jpoke `feature/times-hit` に追従: `mem_switch.times_hit` (この登場で攻撃技を受けた回数。退場で 0、へんしん で写る) と `Battle.set_times_hit` / `get_times_hit`。
  ふんどのこぶし はこの回数で威力を決める (ON_MODIFY_BASE_POWER)。おはかまいり は `total_fainted_count` (下限はいまひんしの控えの数、最大 100)。
- 差分テスト: 正規化した状態に `times_hit` を追加。固定シナリオ `times_hit_rage_fist` `setup_times_hit_transform` `setup_last_respects_total` と、途中盤面のファジングに 2 技を追加。

## たくわえる で変わった分だけ戻す (branch fix/stockpile-revert、2026-12-26)
- jpoke の同名ブランチに追従: `VolatileState.missed_boosts` (使ったのにランクが変わらなかった回数) を追加し、はきだす・のみこむ・リーサル計算の はきだす は残りの分だけ戻す。
- 差分テスト: 固定シナリオ `stockpile_*`。
