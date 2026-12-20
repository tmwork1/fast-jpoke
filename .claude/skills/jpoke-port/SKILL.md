---
name: jpoke-port
description: jpoke (Python) を fast-jpoke (Rust + PyO3) へ移植する作業の進め方。指揮者がサブエージェントに実装を振り、worktree で並列実装→マージ→jpoke との差分テストで一致を確認する。移植の新フェーズ開始、ハンドラ移植ストリームの起動・統合、jpoke 更新への追従、差分不一致の調査をするときに使う。
---

# jpoke → fast-jpoke 移植ワークフロー

前提資料 (必ず先に読む / サブエージェントにも読ませる):
- `CLAUDE.md` (環境・規約) / `docs/PLAN.md` (フェーズ計画) / `docs/DESIGN.md` (設計契約) / `docs/CONTRACT.md` (ストリーム別担当ファイル) / `docs/PROGRESS.md` (経緯・未解決事項)
- ハンドラ移植: `docs/PHASE3.md` (規約・担当) / `docs/PORT_STATUS.md` (`tools/port_status.py` が生成)

## 役割
- **指揮者 (メインセッション)**: 設計判断・タスク分割・ブリーフ作成・マージ・統合判断のみ。実装・調査・テストはサブエージェントに振る。
- **サブエージェント**: 担当ファイルだけを実装し、ブランチに commit。master へはマージしない。報告は 200 語程度 (ブランチ名・完了内容・共有型の変更・未解決)。

## 不変条件
- jpoke (`../jpoke`) は読み取り専用。オラクルは `.venv/Scripts/python.exe` (jpoke editable 入り)。
- 挙動は jpoke と**完全一致** (状態・イベントログ・RNG 消費順)。jpoke のバグらしき挙動も再現し、PROGRESS に記録する。
- 生成物 (`crates/fj-data/src/generated/*`, `crates/fj-core/src/event/gen_*.rs`) は手編集禁止。`tools/codegen/gen.py` / `gen_core.py` を再実行して更新。
- テストは最小手作りデータで 1 件 1 秒未満。重いものは `#[ignore]` / pytest slow。
- 区切りごとに commit (末尾 `Co-Authored-By: ...`)。進捗・判断は `docs/PROGRESS.md` に追記。

## フェーズの回し方
1. **契約を先に固める**: 並列化する前に、型定義・関数署名 (本体 `todo!()`)・担当ファイル表を 1 体のエージェントに作らせて commit。以降の並列作業はこれだけに依存させる。
2. **並列ストリーム起動**: `Agent` を `isolation: "worktree"`, `run_in_background: true` で同時に起動。ブリーフに必ず含める:
   - 読むべき資料、担当ファイル (それ以外は編集禁止)、共有型の変更は最小限にして報告
   - worktree には `.venv` が無い → Python は `C:/Users/tmtmh/Documents/pokemon/fast-jpoke/.venv/Scripts/python.exe`、fj-py をビルドするなら `PYO3_PYTHON` にその絶対パス
   - Rust は `export PATH="$HOME/.cargo/bin:$PATH"`、生出力は `rtk proxy cargo ...`
   - 他ストリーム未実装で動かないテストは理由付き `#[ignore]` (統合時に外す)
   - DoD: build / `clippy -D warnings` / `cargo test` 緑、PROGRESS に自ストリーム節を追記
3. **マージ (完了通知ごと)**:
   ```bash
   git merge --no-edit worktree-agent-<id>
   # docs/PROGRESS.md の競合は両側を残す
   sed -i '/^<<<<<<< /d;/^=======$/d;/^>>>>>>> /d' docs/PROGRESS.md && git add docs/PROGRESS.md
   # 生成物が競合したら gen.py / gen_core.py を再実行して add
   git commit -m "Merge <stream>"
   rtk proxy cargo test --workspace   # -q だと rtk が要約してエラーを隠すことがある
   ```
   共有型の追加フィールドで他ストリームの初期化子が壊れることが多い (例: `Battle::new` へのフィールド追加)。小さな修正は指揮者が直してよい。
4. **統合エージェント**: 全ストリームのマージ後に 1 体起動し、コンパイル修正 → ストリーム間の課題解消 (PROGRESS の未解決) → `#[ignore]` 解除 → 差分テスト全一致 → `bash scripts/check.sh` 緑 → 性能測定を任せる。
5. **後始末**: `git worktree remove --force <path>` と `git branch -D worktree-agent-*`。

## 差分テスト (jpoke をオラクルに)
- 準備: **リポジトリ直下で** `maturin develop --release` (crates/fj-py から実行すると古い `_native` が残る。未ビルドなら差分テストは skip)。
- 固定シナリオ: `tests/diff/scenarios*/` の JSON。単発実行 `python -m tests.diff.fj_runner X.json [--trace]`。
- ファジング: `tests/diff/scenario_gen.py` が `supported` リスト内の技・特性・道具だけで seed 固定のランダム対戦を生成。移植したものは `tests/diff/supported/<stream>.json` に追記する。**依存ハンドラ (例: かえんほうしゃ→やけど) が全部揃ってから**追記する。
- 不一致時: `find_divergence` が最初のずれたターン・フィールド・両側の RNG 指紋 `{draws, index, crc32}` を出す。RNG が先にずれていれば消費順の問題、状態だけなら計算の問題。`--trace` で RNG 呼び出し列を比較。
- 未移植ハンドラに到達したシナリオは xfail (`unported` が `b.unsupported` を立てる)。
- jpoke は PYTHONHASHSEED に依存せず決定的 (確認済み)。frozenset 等を扱う生成側は sort する。

## ハンドラ移植ストリーム (Phase 3 以降)
- 自分の todo: `.venv/Scripts/python.exe tools/port_status.py --stream H-xx` (チャンピオンズ到達可能分が先頭)。`--scenario X.json` で jpoke 実行時に到達した未移植ハンドラを列挙。
- `pub fn` は移植済み判定に使われる → ハンドラ以外に pub を付けない。テスト用ビルダは `handlers::test_util`、見本は いかく・たべのこし・アイアンテール・かえんほうしゃ。
- 1 関数ずつ: jpoke の `handlers/*.py` を読む → 担当 Rust ファイルに同名関数 (`<名前>` または `<名前>__<EVENT>`) を追加 → `gen_core.py` 再実行で dispatch に自動登録 → jpoke `tests/` の該当テストを最小単体テストへ移植 → supported/<stream>.json に追記して差分ファジング。`docs/PORT_STATUS.md` は commit しない。
- 共有ヘルパは `handlers/common.rs` (指揮者所有)。必要なら自ファイル内に非公開で書き、報告に「共通化候補」として挙げる。
- 生成物 `gen_dispatch.rs` はマージ時に競合するので、指揮者がマージ後に `gen_core.py` を再実行する。

## jpoke 更新への追従
1. `gen.py --check` / `gen_core.py --check` で数値データ・Handler 宣言の差分を検出 → 再生成。
2. jpoke の git log で handlers/core の変更を確認し、該当 Rust 関数を修正。
3. 差分テスト (固定 + ファジング) で一致を確認。

## 性能確認
- `cargo run --release -p fj-core --example bench_playout` (µs/step, clone/branch ns)。
- jpoke 側: `../jpoke/scripts/perf/bench_tree_search.py`。数値は PROGRESS に記録。
