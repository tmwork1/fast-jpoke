"""fj-py (PyO3 面) のテスト共通部。

`fast_jpoke._native` が Phase 5 の API (Battle 等) 付きでビルドされていなければ skip。
"""
from __future__ import annotations

import pytest

n = pytest.importorskip("fast_jpoke._native")
if not hasattr(n, "Battle"):
    pytest.skip("fast_jpoke._native が古い (Phase 5 API なし)", allow_module_level=True)



PIKA = dict(name="ピカチュウ", moves=["10まんボルト", "でんこうせっか"], evs={"spe": 32})
SNORLAX = dict(name="カビゴン", moves=["のしかかり"], nature="いじっぱり")
GARCHOMP = dict(name="ガブリアス", moves=["じしん", "げきりん"], ability="さめはだ")


@pytest.fixture
def team():
    return [PIKA, SNORLAX, GARCHOMP]


@pytest.fixture
def battle(team):
    b = n.Battle(team, team, seed=7, n_selected=3, logging=True)
    b.start(([0, 1, 2], [0, 1, 2]))
    return b
