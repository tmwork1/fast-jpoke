"""`fast_jpoke._native.calc_lethal` / `LethalHitResult` (Phase 6) の API。数値の一致は tests/diff/test_lethal_diff.py。"""
import pytest

from tests.py.conftest import n

if not hasattr(n, "calc_lethal"):
    pytest.skip("calc_lethal が無い (古いネイティブ)", allow_module_level=True)

GAB = dict(name="ガブリアス", moves=["じしん"])
DRA = dict(name="カイリュー", moves=["はねる"])


@pytest.fixture
def b():
    x = n.Battle([GAB], [DRA], seed=1, n_selected=1)
    x.start(([0], [0]))
    return x


def test_basic_and_counters(b):
    rs = n.calc_lethal(b, 0, "ドラゴンテール")
    assert [(r.attack_count, r.hit_count) for r in rs] == [(1, 1), (2, 1)]
    assert (rs[0].min_damage, rs[0].max_damage) == (90, 108)
    assert sum(rs[0].hp_counter.values()) == 16
    assert rs[0].lethal_probability == 0.0 and rs[1].lethal_probability == 1.0
    assert rs[0].move == "ドラゴンテール" and rs[0].initial_hp == 166
    assert (166, True, True) not in rs[0].hp_dist


def test_multi_hit_monitor_resume_add(b):
    rs, mon = n.calc_lethal(b, 0, [("スケイルショット", 4)], monitor=True)
    assert len(rs) == 4 and 0 < rs[-1].lethal_probability < 1
    assert set(mon) == {"attacker", "defender"} and mon["defender"]["name"] == "カイリュー"
    one = n.calc_lethal(b, 0, "たいあたり", max_attack=1)
    two = n.calc_lethal(b, 0, "たいあたり", max_attack=1, resume_from=one[0])
    assert two[0].attack_count == 2
    s = one[0] + one[0]
    assert (s.min_damage, s.max_damage) == (40, 48)
    assert one[0].__add__(1) is NotImplemented


def test_big_frequencies_are_python_ints():
    x = n.Battle([dict(name="ピチュー", moves=["はねる"])],
                 [dict(name="ハピナス", moves=["はねる"], evs={"hp": 32, "def": 32})], seed=1, n_selected=1)
    x.start(([0], [0]))
    rs = n.calc_lethal(x, 0, [("たいあたり", 5)], max_attack=6)
    total = sum(rs[-1].hp_counter.values())
    assert total == 16 ** len(rs) > 2 ** 64  # 20 ヒット全分岐生存: 16^20 (u64 超)
    assert 0 < rs[-1].lethal_probability < 1e-5


def test_errors(b):
    with pytest.raises(n.UnknownNameError):
        n.calc_lethal(b, 0, "そんなわざ")
    with pytest.raises(IndexError):
        n.calc_lethal(b, 2, "じしん")
    with pytest.raises(TypeError):
        n.calc_lethal(b, 0, 3)
