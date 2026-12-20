"""致死率計算 (Phase 6) の jpoke vs fast_jpoke 差分 (`lethal_diff.py`)。

`fast_jpoke._native.run_lethal_scenario` が無ければ skip。通常は各種 FJ_FUZZ_N 件 (既定 5)、
多数回すのは slow マーカー (`pytest -m slow tests/diff/test_lethal_diff.py`) か
`python -m tests.diff.lethal_diff N`。
"""
import os

import pytest

from tests.diff import lethal_diff as D

_S = int(os.environ.get("FJ_FUZZ_START", "0"))
_RANGE = range(_S, _S + int(os.environ.get("FJ_FUZZ_N", "5")))


def _native():
    try:
        from fast_jpoke import _native
    except ImportError:
        return None
    return _native if hasattr(_native, "run_lethal_scenario") else None


pytestmark = pytest.mark.skipif(_native() is None, reason="fast_jpoke._native.run_lethal_scenario が無い")

GENS = {"champ_set": D.champ_set_scenario, "champ_random": D.random_champ_scenario, "wide": D.wide_scenario}


def _check(gen: str, seed: int) -> None:
    try:
        _n, msgs, _a, _b = D.compare(GENS[gen](seed), seed)
    except NotImplementedError as e:
        pytest.xfail(f"未移植ハンドラ: {e}")
    assert not msgs, "\n".join(m[:2000] for m in msgs[:3])


@pytest.mark.parametrize("gen", list(GENS))
@pytest.mark.parametrize("seed", _RANGE)
def test_lethal_diff(gen, seed):
    _check(gen, seed)


@pytest.mark.slow
@pytest.mark.parametrize("gen", list(GENS))
@pytest.mark.parametrize("seed", range(1000, 1300))
def test_lethal_diff_many(gen, seed):
    _check(gen, seed)
