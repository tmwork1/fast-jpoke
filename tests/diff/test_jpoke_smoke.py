"""jpoke 側ランナーの最小スモークテスト (fast_jpoke 側は後続フェーズで接続)。"""
import json

from tests.diff.jpoke_runner import run_jpoke
from tests.diff.normalize import first_divergence

SCENARIO = {
    "seed": 1,
    "teams": [
        [{"name": "ピカチュウ", "moves": ["でんきショック"]}],
        [{"name": "コイキング", "moves": ["はねる"]}],
    ],
    "commands": [["MOVE_0"] * 5, ["MOVE_0"] * 5],
    "max_turns": 5,
}


def test_run_jpoke_1v1():
    snaps = run_jpoke(SCENARIO)
    json.dumps(snaps, ensure_ascii=False)  # JSON 化可能
    assert snaps[0]["turn"] == 0
    assert snaps[0]["sides"][0]["active"] == 0
    assert snaps[-1]["winner"] == 0  # コイキングは倒される
    assert snaps[-1]["sides"][1]["team"][0]["hp"] == 0
    assert any("MOVE" in line or "HP" in line for s in snaps[1:] for line in s["logs"])


def test_deterministic_and_first_divergence():
    a = run_jpoke(SCENARIO)
    b = run_jpoke(SCENARIO)
    assert first_divergence(a, b) is None
    b[1]["sides"][1]["team"][0]["hp"] += 1
    d = first_divergence(a, b)
    assert d is not None and d.startswith("snap[1] turn=1: .sides[1].team[0].hp")
    assert "長さ" in first_divergence(a, a[:-1]) or "数が異なる" in first_divergence(a, a[:-1])
