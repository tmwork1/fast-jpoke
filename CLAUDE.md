# fast-jpoke

jpoke (Python, `../jpoke`) の Rust + PyO3 移植。計画は [docs/PLAN.md](docs/PLAN.md)。

## 環境
- Rust: `~/.cargo/bin` (stable-x86_64-pc-windows-gnu。MSVC 無し)。Bash では `export PATH="$HOME/.cargo/bin:$PATH"`。
- オラクル: `../jpoke/.venv/Scripts/python.exe` (jpoke を import 可)。jpoke リポジトリは読み取り専用扱い。変更が必要なら差分用フックは fast-jpoke 側 (tests/diff) に置く。
- jpoke の作業中ブランチ・未コミット変更には触れない。
- 主要ユーザー例: `../poke-champ-bot` (対戦ボット)。API 設計・ベンチ・A/B 検証のユースケースはここを参考にする (決定 `decision.py`、構築評価 `party/sim_eval.py` など。詳細は docs/PHASE4_5.md)。**fast-jpoke 以外のリポジトリ (jpoke, poke-champ-bot 等) は一切変更しない** (読み取りのみ。worktree・ブランチ作成も不可)。

## ルール
- 対話・ドキュメントは日本語、簡潔。
- テストは最小の手作りデータで対象ロジックのみ検証 (1 テスト 1 秒未満)。重いものは `#[ignore]` / pytest slow マーカー。
- 作業の区切りごとに git commit (末尾に `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`)。
- 進捗・判断は docs/PROGRESS.md に追記。
