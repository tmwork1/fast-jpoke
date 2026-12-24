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
from tests.diff.scenario_gen import random_scenario, random_scenario_champ, random_scenario_ext, random_scenario_state, random_scenario_types
from tests.diff.scenarios_p2d import SCENARIOS as P2D_SCENARIOS
from tests.diff.scenarios_p2d import scenario as p2d_scenario

# FJ_FUZZ_START (既定 0) から FJ_FUZZ_N 件。
_S = int(os.environ.get("FJ_FUZZ_START", "0"))
_FUZZ_RANGE = range(_S, _S + int(os.environ.get("FJ_FUZZ_N", "5")))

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


@pytest.mark.parametrize("name", list(P2D_SCENARIOS))
def test_p2d_scenario(name):
    _check({"name": name, **p2d_scenario(name)})


@pytest.mark.parametrize("seed", _FUZZ_RANGE)
def test_fuzz(seed):
    _check(random_scenario(seed, max_turns=10))


@pytest.mark.slow
@pytest.mark.parametrize("seed", range(1000, 1200))
def test_fuzz_many(seed):
    _check(random_scenario(seed))


@pytest.mark.parametrize("seed", _FUZZ_RANGE)
def test_fuzz_ext(seed):
    _check(random_scenario_ext(seed, max_turns=15))


@pytest.mark.slow
@pytest.mark.parametrize("seed", range(1000, 1200))
def test_fuzz_ext_many(seed):
    _check(random_scenario_ext(seed))


@pytest.mark.parametrize("seed", _FUZZ_RANGE)
def test_fuzz_types(seed):
    """タイプの変化・登場時 1 回の特性に絞った組み合わせ (開始直後の盤面設定 `setup` を含む)。"""
    _check(random_scenario_types(seed))


@pytest.mark.parametrize("seed", _FUZZ_RANGE)
def test_fuzz_state(seed):
    """途中の盤面の再現 (状態異常の経過・直前の技・遅れて働く効果・拘束の `setup`) に絞った組み合わせ。"""
    _check(random_scenario_state(seed))


@pytest.mark.parametrize("seed", _FUZZ_RANGE)
def test_fuzz_champ(seed):
    """champions 合法チーム (6 体見せ合い 3 体選出、メガ・テラ指示あり)。"""
    _check(random_scenario_champ(seed, max_turns=20))
