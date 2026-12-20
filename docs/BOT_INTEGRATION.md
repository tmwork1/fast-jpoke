# poke-champ-bot を fast_jpoke に切り替える手順

fast-jpoke 側に bot 用のバックエンド `fast_jpoke.integrations.poke_champ_bot` と A/B スクリプト `scripts/ab_engine.py` がある。
bot リポジトリは fast-jpoke からは変更しない (PHASE4_5「指揮者の決定」4)。以下の差分はユーザーが bot に当てる。

| bot 側 | 差し替え先 | 差 |
|---|---|---|
| `decision._probe` | `integrations.poke_champ_bot.decision.probe` | 同じ引数・戻り値。scores はビット一致 (下記 A/B) |
| `party.sim_eval.JpokeSimulator` | `integrations.poke_champ_bot.FastSimulator` | policy `bot` / `minimax` のみ。結果・判断回数が一致 |
| `pipeline.CachedSim.prefetch` (ProcessPool) | `FastSimulator.prefetch_into` (rayon) | 同じキャッシュキー・同じ結果 |
| `team_preview` の `get_mega_base` / `get_mega_forms` | `fast_jpoke.get_mega_base` / `get_mega_forms` | 全スプライト (380) で `mega_base_of` / `mega_forms` が一致 |
| `jpoke.data.megaevol.MEGA_STONES` | `integrations.poke_champ_bot.MEGA_STONES` | 同じ内容 (任意。データ参照は速度に効かない) |

`choose_action` / `choose_switch` の後処理 (`penalize_risky_switches` / `_best` / `_move_values`)、選出、推定型、
`avoid_stalled_move` は bot の Python のまま。jpoke はデータ参照 (POKEDEX, MOVES …) と bot-full / bot-shadow 方策・
offline_eval の DecisionPlayer で引き続き使うので、bot の依存から外さない。

## 1. wheel を作って bot の venv に入れる

fast-jpoke 側 (uv 管理の Python 3.11 の `.venv` がある環境。MS Store 版 Python ではビルドできない):

```bash
cd fast-jpoke
.venv/Scripts/maturin.exe build --release        # → target/wheels/fast_jpoke-0.1.0-cp311-abi3-win_amd64.whl
```

bot 側 (bot の `.venv` は MS Store 版 CPython 3.11.9):

```bash
cd poke-champ-bot
uv pip install --python .venv/Scripts/python.exe ../fast-jpoke/target/wheels/fast_jpoke-0.1.0-cp311-abi3-win_amd64.whl
.venv/Scripts/python.exe -c "import fast_jpoke as fj; print(fj.__version__, fj.get_mega_base('メガルカリオ'))"
```

- wheel は abi3 (cp311 以上で共通)。MS Store 版 Python にも `python3.dll` が同梱されているので import できる (確認済み)。
- `uv sync` は lock に無いパッケージを消す。常用するなら bot の `pyproject.toml` に
  `fast-jpoke = { path = "../fast-jpoke" }` を `[tool.uv.sources]` に足して依存に入れる (この場合 uv が maturin でビルドする。
  MS Store 版 Python ではビルドできないので、wheel を `uv pip install` する運用の方が確実)。
- fast-jpoke を更新したら wheel を作り直して入れ直す。

## 2. bot に当てる差分

### 2.1 エンジンの切り替えフラグ (`src/poke_champ_bot/decision.py`)

`config/algorithm.json` に `"engine": "fast_jpoke"` を足すと切り替わる (無ければ jpoke)。環境変数 `POKE_CHAMP_ENGINE`
が優先。`config/algorithm*.json` は bot の指紋に入るので、書き換えると次の対戦前に再起動して反映される。
`load_algorithm_config` は `"params"` しか読まないので `"engine"` を足しても既存の処理は変わらない。

```diff
 ALGORITHM_CONFIG = Path(__file__).resolve().parents[2] / "config" / "algorithm.json"
+# 探索エンジン ("jpoke" | "fast_jpoke")。config/algorithm.json の "engine"、環境変数 POKE_CHAMP_ENGINE が優先。
+FJ_THREADS: int | None = None   # fast_jpoke の根の並列数 (None = 逐次。結果は同じ。OCR と競合するなら cores-2 など)
+
+
+def _engine() -> str:
+    try:
+        from fast_jpoke.integrations.poke_champ_bot import engine_from_config
+    except ImportError:
+        return "jpoke"
+    return engine_from_config(ALGORITHM_CONFIG)
+
+
+ENGINE = _engine()
```

### 2.2 探索 (`decision._probe`)

```diff
 def _probe(state: BattleState, own_team: Sequence[PokemonBuild], builds: Mapping[str, PokemonBuild],
            *, lead: int | None, max_depth: int, time_limit: float, growth: float | None,
            risks_out: dict[int, float] | None = None) -> dict[Command, float]:
     """盤面を再構築して合法手ごとの評価値を返す。``lead`` は場に出す手持ち添字 (None なら state.own.active)。
     ``risks_out`` を渡すと控えの被ダメージ割合 (``_switch_risks``) を入れる。"""
+    if ENGINE == "fast_jpoke":
+        from fast_jpoke.integrations.poke_champ_bot.decision import probe
+        return probe(state, own_team, builds, lead=lead, max_depth=max_depth, time_limit=time_limit,
+                     growth=growth, risks_out=risks_out, threads=FJ_THREADS)
     own = state.own
```

- 戻り値のキーは bot が import している jpoke の `Command` (bot の後処理・`_to_action` がそのまま使える)。
- TUNABLE (DEFAULT_GROWTH, OPP_WORST_WEIGHT, WIN_VALUE, EVAL_BOOST_W, EVAL_STATUS_W) は呼び出しごとに bot の
  `decision` の現在値を読む (`algo_registry.apply_params` / shadow も効く)。
- `probe` は GIL を解放するので、agent の `_think` (別スレッド) と画面処理が並行して動く。

### 2.3 sim_eval のシミュレータ (`scripts/party_update.py`, `scripts/sim_eval.py`)

```diff
-        sim = sim_eval.JpokeSimulator(meta)
+        from poke_champ_bot import decision
+        if decision.ENGINE == "fast_jpoke":
+            from fast_jpoke.integrations.poke_champ_bot import FastSimulator
+            sim = FastSimulator(meta)
+        else:
+            sim = sim_eval.JpokeSimulator(meta)
```

`scripts/sim_eval.py` も同様 (`policy=a.policy` を渡す。`bot-full` / `bot-shadow` は FastSimulator では ValueError なので
その場合は JpokeSimulator のまま)。

### 2.4 pipeline の先読み (`src/poke_champ_bot/party/pipeline.py`)

`make_pool` は JpokeSimulator 以外では None を返すので変更不要。`CachedSim.prefetch` の先頭に 2 行足す:

```diff
     def prefetch(self, teams: Sequence[Sequence], opps: Sequence, seed: int, block: str = "alt") -> None:
         """teams x opps の未計算分をプールで先に打つ (プールが無ければ何もしない)。期限で BudgetExceeded。"""
+        if hasattr(self.sim, "prefetch_into"):     # FastSimulator: rayon で並列 (結果・キャッシュキーは同じ)
+            return self.sim.prefetch_into(self, teams, opps, seed, block)
         if self.pool is None:
             return
```

`sim_tag` はシミュレータのクラス名を含むので、jpoke の結果キャッシュとは混ざらない。並列数は `FastSimulator(meta, threads=N)`
(既定 None = rayon の既定 = 論理コア数)。

### 2.5 メガ形態 (`src/poke_champ_bot/team_preview.py`)、MEGA_STONES (任意)

```diff
-from jpoke import get_mega_base, get_mega_forms
+from fast_jpoke import get_mega_base, get_mega_forms
```

`mega_base_of` / `mega_forms` 自体を置き換える場合は `integrations.poke_champ_bot.mega.mega_base_of(name)` と
`mega_forms(name, _mega_index())` (bot の `_mega_index()` を渡す。結果は同じ)。`MEGA_STONES` は
`from fast_jpoke.integrations.poke_champ_bot import MEGA_STONES` で置き換えられる (decision / candidates / legality / pipeline)。

## 3. A/B で確認する

```bash
cd fast-jpoke
# fast-jpoke の .venv (cv2 が無いので team_preview の比較は skip)
.venv/Scripts/python.exe scripts/ab_engine.py --sim 500 --d2-n 40 --reach --out ab.json
# bot の venv (team_preview も比較。wheel 未インストールなら PYTHONPATH で fast-jpoke の python/ を指す)
PYTHONPATH=$(pwd)/python ../poke-champ-bot/.venv/Scripts/python.exe scripts/ab_engine.py --quick
```

- 入力: 記録局面 = bot の対戦ログ (`logs/records/battles/**`) の各ターン (`offline_eval.turn_inputs`、推定型は
  scripts/offline_eval.py の `builds_for` と同じ)、生成局面 = `bench/data/teams.json` のチームで HP・状態異常・ランク・PP・
  判明した技/持ち物/特性・メガ・天候/フィールド/サイド/全体の場をランダムに作ったもの、sim_eval = team2 と bench の候補 ×
  bench の相手 (型あり / 種族名だけ = 推定型の経路を交互)、seed は `block_plan`。
- 判定: decision は `choose_action` (深さ固定・締切なし) の `_probe` の scores (順序・ビット一致)・交代リスク・Action
  (kind/index/mega/score/cands)。fast_jpoke は逐次と並列の両方。sim_eval は結果と top/blind_calls、`play_batch` (並列) = 逐次。
- bot のファイル・DB には書き込まない (`sys.dont_write_bytecode`、ログは読むだけ)。終了コードは不一致 0 で 0。
- `--quick` は数秒。既定 (記録全部 + 生成 200、depth 2 は 30 局面、sim 200 戦) は数分 (jpoke の depth 2 が支配的)。

### 結果 (2026-12-21, 8 スレッド機)

`scripts/ab_engine.py --sim 500 --d2-n 40 --reach` (fast-jpoke の .venv、release ビルド) — **不一致 0**。
時間は `choose_action` 1 回 (Python の前処理・後処理込み) の 中央値 / p95 / 最大 ms。

| 局面 | depth | n | 一致 | うち両方例外 | 不一致 | jpoke | fj 逐次 | fj 並列 8 | 倍率 (中央値) |
|---|---|---|---|---|---|---|---|---|---|
| 記録 | 1 | 408 | 408 | 0 | 0 | 16.0 / 42.8 / 91.4 | 0.29 / 0.48 / 16.3 | 0.38 / 0.49 / 0.8 | x56 |
| 生成 | 1 | 200 | 200 | 2 | 0 | 16.9 / 42.2 / 76.3 | 0.30 / 0.50 / 0.8 | 0.39 / 0.52 / 0.7 | x55 |
| 記録 | 2 | 20 | 20 | 0 | 0 | 497 / 23,405 / 23,405 | 3.0 / 94 / 94 | 1.7 / 17 / 17 | x164 |
| 生成 | 2 | 20 | 20 | 1 | 0 | 1,107 / 45,798 / 45,798 | 5.4 / 233 / 233 | 1.8 / 44 / 44 | x207 |

- 両方例外は生成局面の「場の個体が瀕死で交代先がいない」(`ValueError: 交代できる個体がいない`、両者同じ)。
- sim_eval 500 戦: 結果・top/blind_calls とも 500/500 一致、`play_batch` (並列 8) = 逐次 500/500、fj status 全て ok、
  評価不能判定の食い違い 0。1 戦 中央値 jpoke 253 ms → fj `play` 2.5 ms (x100。うち Python の選出・ジョブ構築が約 1 ms)、
  `play_batch` 976 戦/s (1 戦ずつの Python 構築が律速。Rust 内だけなら 3k 戦/s 超: PROGRESS S5-BENCH)。
- mega: jpoke POKEDEX 1294 名で `get_mega_base` / `get_mega_forms` 一致、`MEGA_STONES` 一致。bot の venv での `--quick` で
  `team_preview.mega_base_of` / `mega_forms` / `_mega_index` が全スプライト 380 件で一致。
- depth 3 到達率 (fast_jpoke のみ、max_depth=3, time_limit=1.5 s, growth=100、記録 100 + 生成 100 局面): 逐次 38% (68/181)、
  並列 8 で 65% (112/172)。depth 2 は 100%。

## 4. 既知の差・注意

- **F1〜F3 (bot の現挙動) はそのまま再現している** (A/B 一致を優先。PHASE4_5 §1.6):
  - F1: 探索 sim 内で自分の割り込み交代 (とんぼがえり等) が要ると入れ子の完全探索 (`interrupt="nested"`)。コスト増・稀に
    InvalidCommandError (jpoke と同じ例外を同じ局面で出す)。`probe(..., interrupt="fallback")` にすると jpoke 既定の
    fallback になり速く安定するが、判断は変わる。
  - F2: decision の探索は観測マスクで相手の性格/努力値が まじめ/0 になる (推定型の性格・努力値は `_switch_risks` にしか効かない)。
  - F3: 観測は相手の未登場個体を選出から外すので、公開済みの相手が全員倒れると TOD 勝ち (+inf) と評価される。
  - 修正するかは bot 側で判断 (修正すると jpoke との A/B は一致しなくなる)。
- **時間依存パラメータ (growth) は再調整していない**: `DEFAULT_GROWTH = 100` は jpoke の「次の深さは直前の約 100 倍」の実測値。
  fast_jpoke は depth 1 が 0.1〜0.3 ms、depth 2 が中央値 9 ms 程度なので、同じ time_limit でも深く読める。
  `ACTION_MAX_DEPTH` を 3 に上げる場合は `probe_result(...).depth_seconds` で深さごとの所要を記録し、
  depth 3 / depth 2 の比の p90 程度を growth にする (growth が大きすぎると depth 3 を試さず、小さすぎると締切で depth 3 を捨てる
  = 時間の無駄)。判断は変わるので、切替・A/B 確認の後に別途評価 (offline_eval の自己対戦) すること。
- **depth 3 到達率** (max_depth=3, time_limit=1.5 s, growth=100): 逐次 38%、並列 8 で 65% (上の結果)。根の手数が多い局面
  (交代 + メガ) で depth 2 が重く、growth=100 の見積もりで depth 3 を諦める局面が多い。並列 (`FJ_THREADS`) で上がる。
- **depth 3 で探索 sim 内の技スロット範囲外** (`fast_jpoke.MoveIndexError` = `EngineError` かつ `IndexError`): jpoke のバグを
  そのまま再現したもの。F1 の入れ子探索で割り込み交代待ちの盤面から sim が step すると、予約済みの `SWITCH_i` が交代フェーズで
  消費されず、行動順決定で技スロット i として解決される (i ≥ 技数で例外、i < 技数は無言でスロット i の技)。
  max_depth=3・締切なしで 193 局面中 23 局面 (記録 10 / 生成 13) が該当し、うち 4 局面を jpoke の depth 3 で突合して同じく
  `IndexError` (`resolve_move_at`) を確認。例外は `choose_action` から出て agent の `_think` が軽量判断に落とす (jpoke と同じ)。
  `except IndexError` でも `except fast_jpoke.EngineError` でも捕まる。Rust の panic メッセージは stderr に出さない
  (fj-py の panic フック。調査時は `FAST_JPOKE_PANIC_TRACE=1`)。`interrupt="fallback"` (F1 の修正) では入れ子探索が無く、該当 23 局面とも正常終了する。
- **控えのなげつける**: `fj.Battle.calc_damages` で攻撃側が控えのとき、jpoke は持ち物なしのなげつけるで `[0]` を返すが
  fast_jpoke は ValueError (他の技は jpoke も ValueError)。bot の `_switch_risks` は攻撃側 = 相手の場の個体なので影響しない。
- **sim_eval**:
  - `FastSimulator.unevaluable` は `fj.check_team` も見る: fast_jpoke に未移植の効果を持つチームは評価不能になる (jpoke では評価できる)。
  - 対戦中に未移植の効果に到達した戦 (`status="unsupported"`) と内部エラー (`panic`) は `SimError` (jpoke は最後まで対戦する)。
    内訳は `FastSimulator.status_counts` / `stats()`。
  - seed は `0 <= seed < 2**32` (jpoke は任意の整数)。`block_plan` の `seed * 1_000_003 + j` は seed < 4294 なら収まる。範囲外は ValueError。
  - bot-full / bot-shadow 方策は非対応 (bot 本体の decision を Python で呼ぶ方策なので JpokeSimulator を使う)。
- `mega_forms("シャリタツ")` は bot の現挙動どおり `[]` (index の base がスプライト粒度の「シャリタツ」で `get_mega_forms` が空)。
  `fast_jpoke.get_mega_forms(name, loose=True)` を使うと全フォルムのメガを返せる (bot 側で採用するかは任意)。
- Python 3.12 以上に上げる場合: `sum` の補償加算で blend の最終ビットが変わり得る (F5)。A/B の比較は `abs <= 1e-12` に緩める。
