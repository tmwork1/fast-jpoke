"""T7: fast_jpoke の Φ (`Battle.future_value` = fj_search::future_value) が bot `future_value.py` と一致する。

参照値は `fv_parity_gen.py` が bot (jpoke 上) で計算した固定データ `data/fv_parity.json`。同じ setup を
fast_jpoke の盤面に当て、盤面の指紋 (HP・状態異常・ランク) が jpoke と同じことを確かめてから Φ を比べる
(根の表は根の盤面で作る = bot `RootTables.build(根)`)。bot も jpoke も実行時には要らない。
"""
from __future__ import annotations

import json
from pathlib import Path

import pytest

fj = pytest.importorskip("fast_jpoke")
if not hasattr(fj.Battle, "future_value"):
    pytest.skip("fast_jpoke._native が古い (future_value なし)", allow_module_level=True)

DATA = Path(__file__).resolve().parent / "data" / "fv_parity.json"
CASES = json.loads(DATA.read_text(encoding="utf-8"))
STATS5 = ("atk", "def", "spa", "spd", "spe")
TOL = 1e-9


def fj_battle(case):
    b = fj.Battle(case["teams"][0], case["teams"][1], seed=case["seed"], terastal=False, mega_evolution=True,
                  open_sheet=True, n_selected=3)
    b.start((case["sel"][0], case["sel"][1]))
    return b


def fj_apply(b, ops):
    for op in ops:
        kind = op[0]
        if kind == "step":
            b.step(op[1], op[2])
        elif kind == "side":
            b.activate_side_field(op[1], op[2], op[3])
        elif kind == "hp":
            mx = b.team(op[1])[op[2]]["max_hp"]
            b.set_hp(op[1], op[2], max(0, min(mx, op[3])))
        elif kind == "ailment":
            b.set_ailment(op[1], op[2], op[3])
        elif kind == "boosts":
            b.modify_stats(op[1], op[2], op[3])
        elif kind == "volatile":
            b.set_volatile(op[1], op[2], op[3], op[4])
        else:
            raise ValueError(op)


def fingerprint(b):
    out = []
    for seat in (0, 1):
        for m in b.team(seat):
            out.append([m["hp"], m["ailment"], [int(m["boosts"].get(k, 0)) for k in STATS5]])
    return out


@pytest.mark.parametrize("case", CASES, ids=[c["id"] for c in CASES])
def test_future_value_matches_bot(case):
    me, params = case["me"], case["params"]
    root = fj_battle(case)
    fj_apply(root, case["setup_a"])
    assert fingerprint(root) == case["fp_a"]
    leaf = fj_battle(case)
    fj_apply(leaf, case["setup_a"])
    fj_apply(leaf, case["setup_b"])
    assert fingerprint(leaf) == case["fp_b"]
    phi_root = root.future_value(me, params)
    phi_leaf = leaf.future_value(me, params, root=root)
    assert abs(phi_root - float(case["phi_root"])) < TOL, (phi_root, case["phi_root"])
    assert abs(phi_leaf - float(case["phi_leaf"])) < TOL, (phi_leaf, case["phi_leaf"])


def test_fixture_covers_terms():
    """固定データが Φ の各項を通る (0 でない葉が大半)。"""
    assert len(CASES) >= 60
    assert sum(1 for c in CASES if float(c["phi_leaf"]) != 0.0) >= 0.9 * len(CASES)


def test_unknown_param_rejected():
    b = fj_battle(CASES[0])
    with pytest.raises(ValueError):
        b.future_value(0, {"FV_NOPE": 1.0})
    with pytest.raises(ValueError):
        fj.SearchConfig(fv_w=1.0, fv_params={"FV_W": 1.0})
