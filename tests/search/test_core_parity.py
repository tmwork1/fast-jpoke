"""S4-SRCH: fj-search の探索 (probe = 反復深化 + minimax/blend + Nested/Fallback) が jpoke の
MinimaxPlayer (decision `_ProbePlayer` 相当) と scores ビット一致することの確認。

jpoke で局面と期待 scores を生成 (`core_parity_gen.py`) し、Rust 側
`crates/fj-search/tests/core_parity.rs` (`FJ_CORE_PARITY=<json>`) が同じ局面を再構築して比較する
(逐次と Rayon(4) の両方)。fj-py の探索バインディング (S5-PY) を待たずに検証するため cargo を呼ぶ。

cargo の release ビルドを伴い 1 秒を超えるので全て slow。通常実行での回帰検知は
`cargo test -p fj-search` (固定セット `tests/search/data/core_parity.json`) が担う。
- small: `FJ_CORE_PARITY_N` (既定 8) 局面 depth 1 + 2 局面 depth 2。
- 1000: depth 1 900 局面 + depth 2 100 局面。
"""
from __future__ import annotations

import os
import shutil
import subprocess
from pathlib import Path

import pytest

from tests.search.core_parity_gen import dump, generate

ROOT = Path(__file__).resolve().parents[2]


def _cargo() -> str | None:
    c = shutil.which("cargo")
    if c:
        return c
    home = Path.home() / ".cargo" / "bin" / "cargo.exe"
    return str(home) if home.exists() else None


pytestmark = pytest.mark.skipif(_cargo() is None, reason="cargo が無い")


def _run(tmp_path: Path, n1: int, n2: int, start: int) -> None:
    cases = generate(range(start, start + n1), 1) + generate(range(start + n1, start + n1 + n2), 2)
    assert cases
    path = tmp_path / "core_parity.json"
    dump(cases, path)
    env = dict(os.environ, FJ_CORE_PARITY=str(path))
    r = subprocess.run(
        [_cargo(), "test", "--release", "-p", "fj-search", "--test", "core_parity", "--", "--nocapture"],
        cwd=ROOT, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace",
    )
    summary = "\n".join(line for line in r.stderr.splitlines() if "core_parity" in line or "jpoke:" in line
                        or "fj:" in line)
    assert r.returncode == 0, summary or r.stderr[-3000:]


@pytest.mark.slow
def test_core_parity_small(tmp_path):
    _run(tmp_path, int(os.environ.get("FJ_CORE_PARITY_N", "8")), 2, 5000)


@pytest.mark.slow
def test_core_parity_1000(tmp_path):
    _run(tmp_path, 900, 100, 1000)
