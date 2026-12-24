"""探索中の確率の扱い (急所・追加効果の固定)。手作りの最小データ。"""
import pytest

import fast_jpoke as fj

FIX = dict(critical_mode="guaranteed_only", effect_chance_threshold=1.0)


def _battle(move, seed=0, foe_moves=("はねる",)):
    a = [dict(name="ガブリアス", moves=[move])]
    b = [dict(name="カビゴン", moves=list(foe_moves), evs={"hp": 32})]
    x = fj.Battle(a, b, seed=seed, open_sheet=True, n_selected=1)
    x.start(([0], [0]))
    return x


def _score(move, seed=0, depth=1, **kw):
    return _battle(move, seed).probe(0, fj.SearchConfig(max_depth=depth, time_limit=None, **kw)).scores["MOVE_0"]


def test_crit_and_effects_are_fixed():
    # つじぎり = 急所率 1/8、かえんほうしゃ = やけど 10% (ターン終了時に HP が減る)
    for move in ("つじぎり", "かえんほうしゃ"):
        assert len({_score(move, s) for s in range(40)}) > 1
        assert len({_score(move, s, **FIX) for s in range(40)}) == 1


def test_sure_effects_remain():
    # ニトロチャージ = 100% で素早さが上がる / トリックフラワー = 確定急所
    b = _battle("ニトロチャージ")
    v = b.probe(0, fj.SearchConfig(max_depth=1, time_limit=None, eval_boost_w=1.0, **FIX)).scores["MOVE_0"]
    assert v > 1.0
    assert _score("トリックフラワー", **FIX) == _score("トリックフラワー", critical_mode="always")


def test_bad_mode():
    with pytest.raises(ValueError):
        fj.SearchConfig(critical_mode="x")
