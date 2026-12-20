"""jpoke vs fast_jpoke の差分テスト。

fast_jpoke が未ビルド (または `run_diff_scenario` が無い) ならスキップ。
fj-core 側が未実装 (`todo!()` パニック) の間は xfail。移植が揃ったら一致を要求する。
ファジング件数は環境変数 `FJ_FUZZ_N` (既定 5、多数回すときは slow マーカーの方を使う)。
"""
import os

import pytest

from tests.diff.fj_runner import is_unimplemented, native, run_fast_jpoke
from tests.diff.jpoke_runner import run_jpoke
from tests.diff.normalize import find_divergence
from tests.diff.scenario import list_scenarios, load_scenario
from tests.diff.scenario_gen import random_scenario

pytestmark = pytest.mark.skipif(native() is None, reason="fast_jpoke._native.run_diff_scenario が無い")


def _check(scenario):
    expected = run_jpoke(scenario)
    try:
        actual = run_fast_jpoke(scenario)
    except BaseException as e:  # PanicException は BaseException 派生
        if is_unimplemented(e):
            pytest.xfail(f"fj-core 未実装: {str(e).splitlines()[0][:200]}")
        raise
    d = find_divergence(expected, actual)
    assert d is None, f"{scenario.get('name', '')}: {d}"


@pytest.mark.parametrize("path", list_scenarios(), ids=lambda p: p.stem)
def test_fixed_scenario(path):
    _check(load_scenario(path))


@pytest.mark.parametrize("seed", range(int(os.environ.get("FJ_FUZZ_N", "5"))))
def test_fuzz(seed):
    _check(random_scenario(seed, max_turns=10))


@pytest.mark.slow
@pytest.mark.parametrize("seed", range(1000, 1200))
def test_fuzz_many(seed):
    _check(random_scenario(seed))
