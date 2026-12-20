# 進捗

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
