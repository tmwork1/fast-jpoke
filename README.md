# fast-jpoke

[jpoke](https://github.com/tmwork1/jpoke) (ポケモンチャンピオンズのシングルバトルを再現する Python ライブラリ) を Rust + PyO3 に移植したもの。
jpoke をオラクルにした差分テストで挙動 (状態・イベントログ・乱数消費順) を完全一致させたまま、探索・構築評価を 50〜200 倍速くする。

- jpoke の全ハンドラ 1,586 + 致死率ハンドラ 93 を移植済み (champions の技 512 / 特性 213 / 道具 173 は 100%)。
- Python API (`import fast_jpoke`): 対戦 `Battle`、ダメージ `calc_damages`、致死率 `calc_lethal`、探索 `Battle.probe`、
  並列構築評価 `sim_eval_many`、メガ API、データ参照 `fast_jpoke.data`、jpoke 互換層 `fast_jpoke.compat`。
- poke-champ-bot 用バックエンド `fast_jpoke.integrations.poke_champ_bot` (切替手順は [docs/BOT_INTEGRATION.md](docs/BOT_INTEGRATION.md))。

## インストール / ビルド

Rust (stable) と uv 管理の Python 3.11 以上が要る。wheel は abi3 (cp311 以上共通)。

```bash
uv venv --python 3.11 --managed-python .venv
uv pip install --python .venv/Scripts/python.exe maturin pytest -e ../jpoke   # jpoke は差分テスト用 (任意)
export PATH="$HOME/.cargo/bin:$PATH"

# 開発用 (.venv に editable で入る。必ずリポジトリ直下で実行)
.venv/Scripts/maturin.exe develop --release

# 配布用 wheel → target/wheels/fast_jpoke-0.1.0-cp311-abi3-win_amd64.whl
.venv/Scripts/maturin.exe build --release
uv pip install --python <他の venv>/Scripts/python.exe target/wheels/fast_jpoke-0.1.0-cp311-abi3-win_amd64.whl
```

Windows (`stable-x86_64-pc-windows-gnu`、MSVC 無し) の注意:
- `.cargo/config.toml` で `PYO3_USE_RAW_DYLIB=0` と `PYO3_PYTHON=.venv/Scripts/python.exe` を設定している
  (windows-gnu の raw-dylib は `as` が無く失敗するため)。`crates/fj-py/build.rs` が `python3.lib` の検索パスを足す。
- Microsoft Store 版 Python ではビルドできない (`libs/` が見えない)。ビルドは uv 管理 Python で行う。
  できた wheel は MS Store 版 Python 3.11 にも入る (`python3.dll` 同梱。確認済み)。
- release wheel をクリーンな venv (uv 管理 CPython 3.11.15 / 3.13.11) に入れ、下の使用例が全て動くことを確認済み。

## 使い方

```python
import fast_jpoke as fj

A = [dict(name="ガブリアス", item="こだわりスカーフ", ability="さめはだ", moves=["じしん", "げきりん", "がんせきふうじ"]),
     dict(name="カイリュー", item="いのちのたま", moves=["しんそく", "げきりん"]),
     dict(name="サーフゴー", item="こだわりメガネ", moves=["ゴールドラッシュ", "シャドーボール"])]
B = [dict(name="ハッサム", item="オボンのみ", moves=["バレットパンチ", "とんぼがえり"]),
     dict(name="ミミッキュ", item="きあいのタスキ", moves=["じゃれつく", "かげうち"]),
     dict(name="ルカリオ", item="ルカリオナイト", moves=["はどうだん", "インファイト"])]

# 対戦 (チームは jpoke add_pokemon の kwargs 形。コマンドは jpoke Command 名)
b = fj.Battle(A, B, seed=1)
b.start(([0, 1, 2], [0, 1, 2]))
b.available_commands(0)          # ['MOVE_0', 'MOVE_1', 'MOVE_2', 'SWITCH_1', 'SWITCH_2']
b.step("MOVE_0", "MOVE_1")
b.play_out(100)                  # 残りを方策 (既定 "first") で最後まで
b.winner

# ダメージ (jpoke Battle.calc_damages。mon = (seat, team_index))
b = fj.Battle(A, B, seed=1)
b.start(([0, 1, 2], [0, 1, 2]))
b.calc_damages((0, 0), (1, 0), "じしん")          # 乱数 16 通り

# 致死率 (jpoke calc_lethal。技名 or (技名, 回数) の列)
rs = fj.calc_lethal(b, 0, [("げきりん", 1), "じしん"], max_attack=3)
[(r.move, r.lethal_probability) for r in rs]

# 探索 (bot decision._probe 相当の minimax 反復深化。GIL を解放、threads で根を並列)
b = fj.Battle(A, B, seed=1, open_sheet=True)
b.start(([0, 1, 2], [0, 1, 2]))
r = b.probe(0, fj.SearchConfig(max_depth=2, time_limit=1.5, threads=8))
r.depth, r.scores                # {'MOVE_0': ..., 'SWITCH_1': ...}

# 構築評価 (bot 方策同士の対戦を rayon で並列実行)
pa, pb = fj.PreparedTeam(A), fj.PreparedTeam(B)
params = fj.BotParams(switch_ohko_penalty=0.5, mega_bonus=0.1, ability_immune={"ふゆう": "じめん"})
pol_a, pol_b = fj.BotPolicy(pa, None, params), fj.BotPolicy(pb, None, params)
jobs = [(pa, pb, [0, 1, 2], [0, 1, 2], pol_a, pol_b, seed) for seed in range(100)]
out = fj.sim_eval_many(jobs, max_turns=100)       # [SimOutcome(status, winner, turns, ...)]

# メガシンカ
fj.get_mega_base("メガルカリオ")   # ('ルカリオ', 'ルカリオナイト')
fj.get_mega_forms("リザードン")    # {'リザードナイトX': 'メガリザードンX', 'リザードナイトY': 'メガリザードンY'}
```

例外: `UnknownNameError` / `InvalidCommandError` (ValueError)、`EngineError` (RuntimeError。Rust 内部エラー)、
`MoveIndexError` (EngineError かつ IndexError。jpoke `resolve_move_at` の IndexError 相当)。型は `python/fast_jpoke/_native.pyi`。

## 速度 (release、8 スレッド機)

| 項目 | jpoke | fast-jpoke | 倍率 |
|---|---|---|---|
| 1 ステップ (champions 3v3、方策ランダム) | 約 930 µs | 2.1 µs | 約 450 |
| bot `choose_action` depth 1 (記録局面 408、中央値) | 16 ms | 0.29 ms | 56 |
| bot `choose_action` depth 2 (中央値) | 0.5〜1.1 s | 3〜5 ms (8 並列 1.7 ms) | 160〜200 |
| sim_eval 1 戦 (bot 方策、Python 込み) | 253 ms | 2.5 ms | 100 |
| sim_eval スループット (fj は 8 スレッド・Rust 内、jpoke は 1 プロセス) | 約 3.4 戦/s | 3.0〜3.6k 戦/s | — |
| calc_lethal 1 クエリ | 0.82 ms | 0.015 ms | 53 |

詳細は [docs/PROGRESS.md](docs/PROGRESS.md) のサマリ、bot での A/B は [docs/BOT_INTEGRATION.md](docs/BOT_INTEGRATION.md) §3。

## jpoke との一致保証

- **差分テスト** (`tests/diff`): 同じシナリオを jpoke と fast-jpoke で走らせ、毎ターンの状態・イベントログ・RNG 指紋を比較する。
  固定シナリオ + seed 固定のランダム対戦 (基本 / 拡張 / champions 合法チーム) を数万件、致死率は 3 種のシナリオでクエリ単位、
  観測 (build_observation) は方策呼び出し単位で比較。jpoke のバグらしき挙動も再現する (一覧は PROGRESS のサマリ)。
- **探索**: jpoke の MinimaxPlayer と scores をビット一致で比較 (core parity 1,000 局面、bot 方策 300 戦の判断列)。
- **bot A/B** (`scripts/ab_engine.py`): bot の jpoke 経路と同じ入力で decision / sim_eval / mega を比較し不一致 0。
- 実行: `bash scripts/check.sh` (codegen --check / fmt / clippy / cargo test / pytest)。重いものは `pytest -m slow`、
  件数は `FJ_FUZZ_N=<件数> FJ_FUZZ_START=<seed>`。jpoke を更新したら `tools/codegen/*.py` を再実行し差分テストで確認する。

## ドキュメント

- [docs/PROGRESS.md](docs/PROGRESS.md): 進捗・判断・jpoke の疑わしい挙動の一覧 (先頭がサマリ)
- [docs/BOT_INTEGRATION.md](docs/BOT_INTEGRATION.md): poke-champ-bot の切り替え手順・A/B 結果・既知の差
- [docs/PLAN.md](docs/PLAN.md) / [docs/DESIGN.md](docs/DESIGN.md): 計画と設計
