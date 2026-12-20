"""fj-search 経由の入口 (probe / switch_risks / BotPolicy の play_out / sim_eval_many) の配線。

数値の jpoke/bot 一致は tests/search/ (S4) が担う。
"""
from __future__ import annotations

import time

import pytest

from .conftest import n

TEAM = [
    dict(name="ガブリアス", moves=["じしん", "げきりん"], ability="さめはだ"),
    dict(name="ピカチュウ", moves=["10まんボルト", "でんこうせっか"]),
    dict(name="カビゴン", moves=["のしかかり"]),
]
PARAMS = dict(switch_ohko_penalty=0.5, mega_bonus=0.1, ability_immune={"ふゆう": "じめん"})


def _battle():
    b = n.Battle(TEAM, TEAM, seed=3)
    b.start(([0, 1, 2], [0, 1, 2]))
    return b


def test_probe():
    # decision `_probe` と同じく open_sheet (非公開だと観測マスクで相手の技が消え scores は空 = jpoke 同様)
    b = n.Battle(TEAM, TEAM, seed=3, open_sheet=True)
    b.start(([0, 1, 2], [0, 1, 2]))
    r = b.probe(0, n.SearchConfig(max_depth=1, time_limit=None))
    assert r.depth == 1 and r.nodes > 0 and r.aborted_depth is None
    assert list(r.scores) == b.available_commands(0)
    assert len(r.depth_seconds) == 1


def test_switch_risks():
    b = _battle()
    r = b.switch_risks(0, [0, 1, 2])
    assert set(r) <= {1, 2} and all(v >= 0 for v in r.values())


def test_play_out_with_bot_policy():
    pt = n.PreparedTeam(TEAM)
    pol = n.BotPolicy(pt, None, n.BotParams(**PARAMS))
    b = _battle()
    b.play_out(100, policies=(pol, "first"))
    assert b.finished


def test_sim_eval_many():
    pt = n.PreparedTeam(TEAM)
    pol = n.BotPolicy(pt, {"ガブリアス": {"moves": ["じしん"], "item": "", "ability": "さめはだ"}},
                      n.BotParams(**PARAMS))
    jobs = [(pt, TEAM, [0, 1, 2], [2, 1, 0], pol, pol, s) for s in range(4)]
    out = n.sim_eval_many(jobs, max_turns=50, threads=2, trace=True)
    assert len(out) == 4 and all(o is not None for o in out)
    assert all(o.status == "ok" and o.message is None for o in out)
    assert isinstance(out[0].trace, list) and out[0].seconds >= 0
    again = n.sim_eval_many(jobs, max_turns=50, threads=1)
    assert [(o.winner, o.turns) for o in again] == [(o.winner, o.turns) for o in out]


def test_sim_eval_many_deadline():
    pt = n.PreparedTeam(TEAM)
    pol = n.BotPolicy(pt, None, n.BotParams(**PARAMS))
    jobs = [(pt, pt, [0, 1, 2], [0, 1, 2], pol, pol, 0)]
    out = n.sim_eval_many(jobs, deadline=time.perf_counter() - 1.0)
    assert out == [None]


def test_sim_job_validation():
    pt = n.PreparedTeam(TEAM)
    pol = n.BotPolicy(pt, None, n.BotParams(**PARAMS))
    with pytest.raises(ValueError):
        n.sim_eval_many([(pt, pt, [0, 1, 2], [0, 1, 2], pol, pol)])  # 6 要素
    with pytest.raises(ValueError):
        n.sim_eval_many([(pt, pt, [0, 9], [0, 1, 2], pol, pol, 0)])
    with pytest.raises(TypeError):
        n.sim_eval_many([(pt, pt, [0], [0], "first", pol, 0)])
    with pytest.raises(ValueError):
        n.sim_eval_many([], threads=0)
    assert n.sim_eval_many([]) == []
