# fast-jpoke: jpoke の Rust + PyO3 移植計画

## Context
poke-champ-bot から高速化要望 (`jpoke/.internal/api_feedback/poke_champ_bot.md`)。対戦中探索は 1.5〜3 秒で打ち切り、`party/sim_eval` は 1 戦 0.09 秒で 181 案が 300 秒に収まらない。純 Python のため OCR スレッドと GIL を取り合う。
計測 (scripts/perf/bench_tree_search.py): 9.0 ms/step、分岐複製・書き戻しと空振り emit (22.8 万回中 2 万回のみ実ハンドラ) が支配的、ダメージ計算は約 7%。
→ jpoke (src 5.4 万行、Handler 登録 1,893 / ハンドラ関数 1,681) を Rust に移植し、PyO3 で Python から呼ぶ。GIL を解放して並列評価可能にする。

決定済み: **Rust + PyO3 / 新 API + bot 用の薄い互換層 / 段階移植 + Python 版 jpoke をオラクルにした差分テスト**。
目標: step あたり 50〜100 倍 (≤0.1 ms/step)、sim_eval 1 戦 ≤2 ms、探索はネイティブ側で完結し GIL 非保持。

## 体制
私は指揮 (設計判断・タスク分割・レビュー・統合)。実装・テスト・計測はサブエージェント。並列作業は担当ファイルを分け、worktree で衝突を避ける。各区切りで commit。

## リポジトリ構成 (`C:\Users\tmtmh\Documents\pokemon\fast-jpoke`, git init)
```
Cargo.toml (workspace)
crates/
  fj-data/     codegen 生成の静的データ (種族/技/特性/道具/タイプ相性/性格/メガ)
  fj-core/     状態・乱数・イベント・ダメージ・ターン進行・ハンドラ
  fj-search/   minimax / 反復深化 / 並列 sim_eval (rayon)
  fj-py/       PyO3 バインディング (maturin, abi3-py311)
tools/codegen/ Python: jpoke.data を import して Rust ソース (fj-data) を生成
tests/diff/    Python 差分テスト (jpoke vs fast_jpoke)
bench/         Rust criterion + Python ベンチ
python/fast_jpoke/  互換層 (bot が使う API 形)
```

## コア設計方針
- **状態は値型**: `Battle` は `Clone` 可能なフラットな struct (`[PlayerState;2]`, `Pokemon` は固定長配列、ID は u16 enum、文字列なし)。分岐は `clone()` 一発 (目標 <1µs) — BranchCopier/差分書き戻しは不要になる。
- **ハンドラは静的ディスパッチ**: Ability/Item/Move/Volatile ID ごとに `match` で関数を引く。イベントごとに「そのイベントを持つ ID のビットセット」をコード生成し、空振り emit は分岐 1 回で抜ける。優先度ソートは静的優先度+素早さで、候補が 2 件以上のときのみ。
- **データ駆動部分は codegen**: jpoke の `data/*.py` (Handler 宣言・数値・フラグ) をスクリプトで読んで Rust テーブルを生成。ロジック (handlers/*.py) は手で移植。
- **乱数互換**: Python `random.Random` (MT19937, `random()`/`getrandbits`/`randrange`/`choice`/`shuffle` の CPython アルゴリズム) と reseed の `hash((seed, n))` (CPython 3.11 tuple hash) を Rust で完全再現 → 同 seed で同ログを出せるようにし差分テストを成立させる。
- **ログ**: イベントログは差分テスト用に feature flag で有効化、通常時はゼロコスト。

## フェーズ (各フェーズ末に差分テスト・ベンチ・commit)
0. **足場**: workspace、maturin ビルド、CI 相当スクリプト、MT19937 互換 RNG (Python と出力一致を単体テスト)、jpoke 側に差分用の正規化ログ/状態ダンプ出力 (jpoke は別ブランチ、`feature/mega-form-lookup-api` の未コミット変更には触れない)。
1. **データ codegen**: fj-data 生成。タイプ相性・ステータス計算・性格を Python と全件突き合わせ。
2. **コア**: 状態、ターン進行 (turn_controller / move_executor / switch_manager)、イベント機構、ダメージ計算 (`core/damage.py` の 4096 基準整数演算)、命中・急所・状態異常・天候/場。ハンドラなしの「素の技」で差分一致。
3. **ハンドラ移植 (並列)**: チャンピオンズで使用される技/特性/道具 (`data/ps-champ-ja` のlearnset・使用可能リストで絞る) を優先。カテゴリ別にサブエージェントへ分割: 攻撃技 / 変化技 / 特性 / 道具 / volatile・場・lethal。各ハンドラに jpoke の既存テストから移した最小単体テスト + 差分テスト。
4. **探索**: MinimaxPlayer 相当 (反復深化・時間打ち切り・平均ダメージ/命中固定オプション・bot が上書きしている `_score_command`/`_evaluate_node` 相当を設定/コールバックで表現) と `play_out`。rayon で並列 sim_eval。
5. **PyO3 + 互換層**: `Battle.start/step/play_out/calc_damages/available_commands/...`、Player/Pokemon 構築 (`add_pokemon/set_nature/set_evs`)、データ参照、メガ形態 API (要望 2 項目目も同時対応)。全呼び出しで `py.allow_threads`。bot の `decision.py` / `party/sim_eval.py` を差し替えるアダプタ。
6. **残りの技/特性/道具**: 全国図鑑分を順次移植し、jpoke 全テストの差分一致率を 100% へ。

## 差分テスト
- `tests/diff`: 同 seed・同パーティ・同コマンド列で jpoke と fast_jpoke を走らせ、毎ターンの正規化状態 (HP・状態・ランク・場・ログ) を比較。
- ランダムファザー (jpoke の `scripts/fuzz/` を流用) で seed を回し、不一致を最小化して報告。
- jpoke の pytest 6,493 件のうちシナリオ型のものを差分テストへ変換するツールを作る。
- Rust 側単体テストは最小手作りデータで 1 テスト 1 秒未満。重いファズは `--ignored` / slow マーカー。

## 検証
- `cargo test --workspace`、`maturin develop` 後 `pytest tests/diff`。
- `bench/`: jpoke の `bench_tree_search.py` と同条件で ms/step・clone 時間を比較 (目標 ≤0.1 ms/step, clone <1µs)。
- poke-champ-bot で `party/sim_eval` を fast_jpoke に切り替え、181 案が 300 秒以内 (目標数十秒) に収まることと、対戦中判断が同手を返すことを確認。

## 重要参照ファイル (jpoke)
- `src/jpoke/core/battle.py`, `turn_controller.py`, `move_executor.py`, `switch_manager.py`, `damage.py`, `event_manager.py`, `speed_calculator.py`
- `src/jpoke/data/*.py` (codegen 元), `src/jpoke/handlers/*.py` (手移植元)
- `src/jpoke/players/minimax_player.py`, `tree_search_player.py`
- `src/jpoke/utils/math.py` (4096 補正), `src/jpoke/data/megaevol.py`
- poke-champ-bot: `src/poke_champ_bot/decision.py`, `party/sim_eval.py`, `inference/fastcalc.py`

## リスク
- 規模 (ハンドラ 1,700) → チャンピオンズ使用分を先行し、使える状態を早く作る。
- RNG 消費順の不一致 → 差分テストで最初のずれターンを特定するツールを Phase 0 で用意。
- jpoke 本体の今後の変更追従 → codegen で数値は自動追従、ロジック変更は差分テストで検知。
