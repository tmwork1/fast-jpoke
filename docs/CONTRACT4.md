# Phase 4/5 契約 (ストリーム別担当)

設計は [PHASE4_5.md](PHASE4_5.md)。本書は契約コミット時点の**所有ファイル・実装対象関数**と、全ストリームが前提にする fj-core 契約の一覧。
所有ファイル以外は編集禁止。共有型 (下記「契約」) の変更が必要なら最小限にして報告する。
スケルトンの本体は `todo!("<ストリーム名>")`、各モジュール先頭の `#![allow(unused_variables, dead_code)]` は実装時に外す。

## fj-core 契約 (指揮者, 実装・テスト済み: `contract_tests.rs` `phase4`)
| API | 場所 | 内容 |
|---|---|---|
| `ExternalPolicy = Arc<dyn Fn(&mut Battle, u8) -> Command + Send + Sync>` | `state/battle.rs` | `&mut` = 本物の盤面。観測構築・共有 decision_rng の消費用。呼び出し中 `state(seat).last_available` は方策が見る合法手 |
| `Battle::try_step(cmds) -> Result<(), InvalidCommand>` | `engine/turn.rs` | 席 0→1 の順に検証、失敗時は盤面不変。`step` は panic 版。`InvalidCommand { seat, cmd }` (`engine/mod.rs`, Display = jpoke の文言) |
| `Battle::branch_nth(&self, k)` / `advance_reseed(n)` | `state/battle.rs` | `branch_nth(k)` == k 回 `branch` 後の `branch` (親不変)。`branch()` 自体が `branch_nth(0)` + `reseed_count += 1` |
| `Battle::replace_item_raw(mon, ItemState, is_active)` / `replace_ability_raw(mon, AbilityState, is_active)` | `engine/observe.rs` | 生代入 + (is_active なら) 旧ハンドラ解除→新ハンドラ登録。ログ・イベントなし。`base_ability` は触らない |
| `Battle::with_observation(seat, \|obs\| ..)` | `engine/observe.rs` | 観測で消費した decision_rng を本体へ書き戻す (jpoke の decision_random 共有)。本体が観測由来なら書き戻さない |
| `Battle::obs_stub: [SwitchPolicy; 2]` | `state/battle.rs` | 席 s の観測で相手席に置く代役 (jpoke `make_opponent_stub`)。既定 `FirstLegal` |
| `build_observation` | `engine/observe.rs` | 観測由来の盤面からは素の `copy(false)` (mask なし、jpoke `battle.py:686`)。旧 assert は撤廃 |
| `event_logs(None)` | `log/mod.rs` | 現在のターン (jpoke 同様)。全件は `b.log.entries()` |
| workspace 依存 `rayon = "1"`, `arrayvec` | `Cargo.toml` | fj-search が使用 |

## ストリーム
| ストリーム | 所有ファイル | 実装対象 | 依存 |
|---|---|---|---|
| S4-OBS | `fj-core/src/engine/observe.rs` (上記契約 API の署名は変更禁止)、`tests/diff/test_observe.py` | jpoke `build_observation` との状態ダンプ一致 (相手 mask・`_mask_command`・技添字再マップ・from_observation の copy)、必要なら `policy_commands` の判定拡張。Phase 3 保留 (ありじごく等) の確認 | 契約 |
| S4-SRCH | `fj-search/src/{config,eval,search,fork}.rs`, `tests/search/test_core_parity.py` (+ `tests/search/__init__.py`, conftest) | eval: `total_hp_ratio`/`evaluate`/`eval_extras`/`blend`。search: `Searcher::*`, `evaluate_commands`, `iterative_deepening`, `probe`, `SearchCtl`。fork: `pool`, `par_score_commands`。逐次=jpoke ビット一致、並列=逐次一致、Nested/締切/不正コマンド伝播 | 契約。`fill_from_belief` (S4-POL) を呼ぶ経路のテストは S4-POL 完了まで `#[ignore]` |
| S4-POL | `fj-search/src/{policy,sim_eval}.rs`, `tests/search/{ref_bot.py,test_bot_parity.py}` | policy: `BotPolicy::choose`/`into_switch_policy`, `fallback_shared`, `fill_from_belief`, `switch_risks`, `penalize`, `best`, `tiebreak`, `move_value`。sim_eval: `PreparedTeam::new`, `play`, `play_many` | S4-SRCH の `evaluate_commands` (純関数部分は即着手可) |
| S5-PY | `fj-py/src/{convert,errors,data,battle,search,sim}.rs`, `fj-py/src/lib.rs`, `fj-py/src/diff.rs` (MonSpec 解析の convert への移動のみ)、`tests/py/` | 全 `#[pyfunction]`/`#[pymethods]`、各 `register` を `_native` から呼ぶ、例外の多重継承 (ValueError/RuntimeError)、GIL 解放 | data/convert/errors は即着手可。battle/search/sim は S4-* の実装後に結合テスト |
| S5-COMPAT | `python/fast_jpoke/**`, `tests/compat/` | Command Enum (jpoke 72 名を codegen)、TeamSpec ヘルパ、`compat.data` Mapping、mega API の jpoke 全種族突合 | S5-PY の data |
| S5-BENCH | `bench/**` (Python スクリプト・局面/ジョブ JSON)、`crates/fj-search/examples/` (新規。Rust ベンチ) | PHASE4_5 §5.3 の計測 (sim_eval 1 戦、depth1 probe、depth2 完走、clone/branch) | S4-POL, S5-PY |
| S5-BOT | bot リポジトリ worktree `fast-jpoke-backend` | PHASE4_5 §4.2-4.4 | S5-PY, S4-POL |

## PHASE4_5 からの変更点 (契約時の判断)
- `Belief`/`BeliefBuild`/`BotParams`/`CmdKind(Mask)` は `config.rs` ではなく `policy.rs` (S4-POL 所有)。`switch_risks` も `policy.rs`。
  `search.rs` は `policy::Belief` を import し、推定記入で `policy::fill_from_belief` を呼ぶ。
- `branch_nth`/`advance_reseed` は fj-core に実装済み。`fork.rs` は並列トップ (`par_score_commands`) とプール管理のみ。
- `SearchCtl` に `invalid: Mutex<Option<InvalidCommand>>` と `unsupported: AtomicBool` を追加 (abort=2 の詳細と sim_eval の Unsupported 集約)。
- `Abort` は `enum { Deadline, Invalid(InvalidCommand) }`。`SearchError` に `Config(String)` (並列 + max_nodes 等)。
- `BotPolicy::choose` は `trace: Option<&mut Vec<DecisionTrace>>` を取り、External 経由の統計・トレース・エラーは `PolicySink` に集める。
  `SimJob.trace` / `SimOutcome.trace`、Python `sim_eval_many(trace=False)` を追加 (§4.4 A の判断トレース)。
- 観測の decision_rng 共有は `with_observation` で行う (fj の観測は複製を持ち、終了時に本体へ書き戻す)。

## 全ストリーム共通の注意
- 探索 sim の step は `try_step` を使う (Nested の入れ子交代で InvalidCommand が起こりうる, §1.2.3)。
- トップの方策は `b.with_observation(seat, ..)` で観測を作る。fallback (`decision_rng` choice) を観測上で行えば本体も進む。
- 探索開始時の方策配線: `obs.policies[1-me] = FirstLegal` (または `obs_stub` 由来のまま)、`obs.policies[me] = FallbackCopy | External(nested)`。
- `Battle::unsupported` は探索 sim でも立つ。sim_eval では `SearchCtl::unsupported` 経由で集約。
- fj-py は Rust テストを持たない (pytest)。worktree では `PYO3_PYTHON` に本体 `.venv` の python を絶対パスで。
