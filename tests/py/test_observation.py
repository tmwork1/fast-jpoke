"""`Battle.set_observation_estimates` (jpoke `ObservationEstimate` 互換の観測の推定値)。"""
from __future__ import annotations

import pytest

import fast_jpoke as fj

from .conftest import n

OWN = [dict(name="ガブリアス", moves=["じしん", "ドラゴンクロー"]), dict(name="カイリュー", moves=["しんそく"]),
       dict(name="メタグロス", moves=["コメットパンチ"])]
OPP = [dict(name="ウインディ", moves=["フレアドライブ", "しんそく"], nature="いじっぱり", evs={"atk": 32}),
       dict(name="サーフゴー", moves=["ゴールドラッシュ"]), dict(name="カビゴン", moves=["のしかかり"])]


def _probe(estimates) -> dict:
    b = n.Battle(OWN, OPP, seed=0, n_selected=3, terastal=False, mega_evolution=True, open_sheet=True)
    b.start(([0, 1, 2], [0, 1, 2]))
    if estimates != "skip":
        b.set_observation_estimates(0, estimates)
    return b.probe(0, n.SearchConfig(max_depth=1, time_limit=None)).scores


def test_estimate_types_are_equivalent():
    base = _probe("skip")
    kw = {0: dict(nature="いじっぱり", evs={"atk": 32}), 1: dict(selected=True), 2: dict(selected=True)}
    fj_est = {i: fj.ObservationEstimate(**v) for i, v in kw.items()}
    got = _probe(fj_est)
    assert got != base                       # 推定型の性格・努力値と控えが探索に効く
    assert _probe(kw) == got                 # dict でも同じ
    jpoke = pytest.importorskip("jpoke")
    assert _probe({i: jpoke.ObservationEstimate(**v) for i, v in kw.items()}) == got
    assert _probe(None) == base and _probe({}) == base


def test_out_of_range_and_bad_names():
    b = n.Battle(OWN, OPP, seed=0, n_selected=3)
    b.start(([0, 1, 2], [0, 1, 2]))
    with pytest.raises(ValueError, match="範囲外"):
        b.set_observation_estimates(0, {3: fj.ObservationEstimate(selected=True)})
    with pytest.raises(fj.UnknownNameError):
        b.set_observation_estimates(0, {0: fj.ObservationEstimate(item="ないどうぐ")})
    with pytest.raises(IndexError):
        b.set_observation_estimates(2, None)
