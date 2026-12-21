"""T7: FV_W > 0 の `integrations.poke_champ_bot.decision.probe` が bot の jpoke 経路 (`decision._probe`) と一致する。

参照値は `fv_probe_gen.py` が bot で作った固定データ `data/fv_probe.json` (scores・`fv_out`・交代リスク)。
局面は `fv_states` の写しの型で組み立て、TUNABLE は `params=` で明示的に渡す (bot のモジュール状態に依らない)。
bot がある環境では `choose_action` (同点の決め手 `fv_tiebreak` 込み) の手も比べる。
"""
from __future__ import annotations

import json
import math
from pathlib import Path

import pytest

import fast_jpoke as fj
from fast_jpoke.integrations.poke_champ_bot import decision as fd
from tests.integrations import fv_states
from tests.integrations.fv_states import BASE_PARAMS, STATES, build

if not hasattr(fj.SearchConfig(), "fv_w"):
    pytest.skip("fast_jpoke._native が古い (fv_w なし)", allow_module_level=True)

DATA = Path(__file__).resolve().parent / "data" / "fv_probe.json"
CASES = json.loads(DATA.read_text(encoding="utf-8"))
TOL = 1e-9
INF = float("inf")


def _close(a: float, b: float) -> bool:
    if math.isinf(a) or math.isinf(b):
        return a == b
    return abs(a - b) < TOL


def _probe(case, threads=None):
    st, team, builds = build(STATES[case["state"]], fv_states)
    risks: dict[int, float] = {}
    fv: dict[str, float] = {}
    scores = fd.probe(st, team, builds, lead=None, max_depth=case["depth"], time_limit=INF, growth=None,
                      risks_out=risks, params=case["params"], threads=threads, fv_out=fv)
    return scores, fv, risks


@pytest.mark.parametrize("threads", [None, 3])
@pytest.mark.parametrize("case", CASES, ids=[c["id"] for c in CASES])
def test_probe_fv_matches_bot_jpoke(case, threads):
    scores, fv, risks = _probe(case, threads)
    got = [(k.name, v) for k, v in scores.items()]
    exp = [(k, float(v)) for k, v in case["scores"]]
    assert [k for k, _ in got] == [k for k, _ in exp]
    for (k, a), (_, b) in zip(got, exp):
        assert _close(a, b), (k, a, b)
    assert set(fv) == set(case["fv_delta"])
    for k, v in case["fv_delta"].items():
        assert _close(fv[k], float(v)), (k, fv[k], v)
    assert {str(k): v for k, v in risks.items()} == {k: float(v) for k, v in case["risks"].items()}


def test_fv_w_zero_matches_plain_search():
    """FV_W = 0 なら Φ を計算しない: fv_out は空、scores は FV の他の重みに依らない。"""
    case = dict(CASES[0], params={**BASE_PARAMS, "FV_W": 0.0})
    s0, fv0, _ = _probe(case)
    case2 = dict(case, params={**case["params"], "FV_HORIZON": 1.0, "FV_BOOST_W": 5.0})
    s1, _, _ = _probe(case2)
    assert fv0 == {}
    assert [(k.name, v) for k, v in s0.items()] == [(k.name, v) for k, v in s1.items()]
    # FV_W > 0 とは変わる (Φ が効いている)
    s2, fv2, _ = _probe(CASES[0])
    assert fv2 and [v for v in s0.values()] != [v for v in s2.values()]


def test_supported_lists_fv_keys():
    """bot `decision._fast_unsupported` が見る DEFAULTS / SUPPORTED に FV_* が全部ある。"""
    keys = {"FV_W", *fd.FV_KEYS}
    assert len(keys) == 13
    assert keys <= set(fd.DEFAULTS) and keys <= set(fd.SUPPORTED)
    assert fd.DEFAULTS["FV_W"] == 0.0


def test_choose_action_fv_matches_bot(bot, monkeypatch):
    """bot がある時: choose_action (fv_tiebreak 込み) の手が固定データと同じ。"""
    dec = bot["decision"]
    if not hasattr(dec, "fv_tiebreak"):
        pytest.skip("bot が古い (fv_tiebreak なし)")
    for case in CASES:
        for k, v in case["params"].items():
            monkeypatch.setattr(dec, k, v)
        st, team, builds = build(STATES[case["state"]], fv_states)
        act = fd.choose_action(st, team, builds, max_depth=case["depth"], time_limit=INF)
        kind, index, mega, score = case["action"]
        assert (act.kind, act.index, bool(act.mega)) == (kind, index, mega), case["id"]
        assert _close(act.score, float(score)), case["id"]
