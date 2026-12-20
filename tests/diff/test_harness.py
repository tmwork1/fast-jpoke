"""差分ハーネス自体のテスト (jpoke のみで完結)。"""
import json
import random
import struct
import zlib

import pytest

from tests.diff.jpoke_hooks import RecordingRandom, count_draws, mt_crc32, rng_fingerprint
from tests.diff.jpoke_runner import run_jpoke
from tests.diff.normalize import find_divergence, first_divergence
from tests.diff.scenario import ScenarioError, load_scenario, normalize_scenario, to_json
from tests.diff.scenario_gen import load_supported, random_scenario


def test_recording_random_same_stream_and_word_count():
    plain, rec = random.Random(5), RecordingRandom(5, trace=True)
    for r in (plain, rec):
        r.random()
        r.randint(1, 6)
        r.choice([1, 2, 3])
        xs = list(range(10))
        r.shuffle(xs)
        r.getrandbits(40)
    assert plain.getstate() == rec.getstate()
    assert rec.draws == count_draws(random.Random(5), rec)
    assert [t[0] for t in rec.trace] == ["random", "randint", "choice", "shuffle", "getrandbits"]
    assert rec.trace[0][3] == 0 and rec.trace[1][3] == 2  # draws_before


def test_fingerprint_format():
    r = RecordingRandom(1)
    r.random()
    fp = rng_fingerprint(r)
    st = r.getstate()[1]
    assert fp == {"draws": 2, "index": 2,
                  "crc32": zlib.crc32(struct.pack("<624I", *st[:624]))}
    assert fp["crc32"] == mt_crc32(r)
    # Rust 側 crc32 の単体テストと同じ既知値
    assert zlib.crc32(b"123456789") == 0xCBF43926


SMOKE = {
    "seed": 1,
    "teams": [[{"name": "ピカチュウ", "moves": ["でんきショック"]}],
              [{"name": "コイキング", "moves": ["はねる"]}]],
    "commands": [["MOVE_0"] * 5, ["MOVE_0"] * 5],
    "max_turns": 5,
}


def test_run_jpoke_rng_fingerprint_matches_shadow_count():
    trace = []
    snaps = run_jpoke(SMOKE, rng_trace=trace)
    assert snaps[0]["rng"]["draws"] == 0
    assert all(list(s)[-1] == "rng" for s in snaps)
    draws = [s["rng"]["draws"] for s in snaps]
    assert draws == sorted(draws) and draws[-1] > 0
    # 影 RNG で数えた語数と一致 (Rust 側と同じ方式)
    end = random.Random(SMOKE["seed"])
    for _ in range(draws[-1]):
        end.getrandbits(32)
    assert snaps[-1]["rng"]["crc32"] == mt_crc32(end)
    assert trace and trace[0][0] >= 1  # start (snap 0) では RNG を引かない


def test_find_divergence_reports_rng():
    a = run_jpoke(SMOKE)
    b = json.loads(json.dumps(a))
    assert find_divergence(a, b) is None
    b[1]["rng"]["draws"] += 2
    d = find_divergence(a, b)
    assert d.snap == 1 and d.detail.startswith(".rng.draws") and d.first_rng_snap == 1
    # 状態の不一致は同じスナップショットの rng より先に報告され、RNG の初出も併記される
    b[1]["sides"][1]["team"][0]["hp"] += 1
    s = first_divergence(a, b)
    assert s.startswith("snap[1] turn=1: .sides[1].team[0].hp")
    assert "rng a=(draws=" in s and "snap[1] で最初にずれた" in s
    assert "数が異なる" in first_divergence(a, a[:-1])


def test_scenario_normalize_and_errors():
    s = normalize_scenario({"seed": 3, "teams": [[{"name": "ピカチュウ"}], [{"name": "コイキング"}]],
                            "battle_kwargs": {"n_selected": 1}})
    assert s["commands"] == [[], []] and s["max_turns"] == 50 and s["strict"] is True
    assert s["options"] == {"n_selected": 1}
    assert json.loads(to_json(s))["seed"] == 3
    with pytest.raises(ScenarioError):
        normalize_scenario({"seed": -1, "teams": [[], []]})
    with pytest.raises(ScenarioError):
        normalize_scenario({"seed": 1, "teams": [[{"name": "ピカチュウ", "hp": 3}], [{"name": "a"}]]})
    with pytest.raises(ScenarioError):
        normalize_scenario({**SMOKE, "options": {"bogus": 1}})
    assert load_scenario("smoke_1v1.json")["name"] == "smoke_1v1"


def test_random_scenario_deterministic_and_supported():
    sup = load_supported()
    a, b = random_scenario(7, sup), random_scenario(7, sup)
    assert a == b and a != random_scenario(8, sup)
    moves = set(sup["moves"])
    for team in a["teams"]:
        for m in team:
            assert set(m["moves"]) <= moves
            assert m["ability"] in sup["abilities"] and m["item"] in sup["items"]
    normalize_scenario(a)


def test_random_scenario_runs_on_jpoke():
    snaps = run_jpoke(random_scenario(1, max_turns=5))
    assert snaps[0]["turn"] == 0 and len(snaps) >= 2
