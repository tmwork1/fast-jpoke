"""探索中の確率の扱い (急所・追加効果の固定)。手作りの最小データ。"""
import math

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


# --------------------------------------------------------------------------- 命中・撃破乱数の期待値 (chance_k)

K = 1.5
EXP = dict(chance_k=K, **FIX)


def _win(v, center=0.0):
    return 1.0 if v == math.inf else 0.0 if v == -math.inf else 1 / (1 + math.exp(-K * (v - center)))


def _duel(moves, foe_moves, *, own_hp=None, foe_hp=None, own="ガブリアス", foe="カビゴン", bench=()):
    a = [dict(name=own, moves=list(moves), evs={"atk": 32})]
    b = [dict(name=foe, moves=list(foe_moves))] + [dict(name=n, moves=["はねる"]) for n in bench]
    x = fj.Battle(a, b, seed=0, open_sheet=True, n_selected=len(b))
    x.start(([0], list(range(len(b)))))
    if own_hp:
        x.set_hp(0, 0, own_hp)
    if foe_hp:
        x.set_hp(1, 0, foe_hp)
    return x


def _probe(b, depth=1, **kw):
    return b.probe(0, fj.SearchConfig(max_depth=depth, time_limit=None, **kw)).scores


def test_accuracy_90_win_is_0_9():
    # 先に動いて当たれば勝ち、外れたら相手の のしかかり で負け
    b = _duel(["アクアテール", "ドラゴンクロー"], ["のしかかり"], own_hp=1, foe_hp=1)
    assert fj.data.move("アクアテール")["accuracy"] == 90
    off, on = _probe(b, **FIX), _probe(b, **EXP)
    assert off == {"MOVE_0": math.inf, "MOVE_1": math.inf}
    assert _win(on["MOVE_0"]) == pytest.approx(0.9) and on["MOVE_1"] == math.inf
    # 深さ 2 でも同じ (決着は読み進めない)、中心をずらすと評価値も同じだけずれる
    assert _probe(b, 2, **EXP) == on
    assert _probe(b, chance_center=2.0, **EXP)["MOVE_0"] == pytest.approx(on["MOVE_0"] + 2.0)


def test_both_sides_branch():
    # 自分 (命中 90) が外したら相手 (命中 80 の ストーンエッジ) が攻撃: 0.9 + 0.1 * (0.2 * 互角のまま)
    b = _duel(["アクアテール"], ["ストーンエッジ"], own_hp=1, foe_hp=1)
    stay = _win(_probe(_duel(["はねる"], ["はねる"], own_hp=1, foe_hp=1), **EXP)["MOVE_0"])
    assert _win(_probe(b, **EXP)["MOVE_0"]) == pytest.approx(0.9 + 0.1 * 0.2 * stay)


def test_ko_roll_is_split():
    # 相手の HP を乱数の真ん中に置く: 倒せる目の割合がそのまま勝率 (倒せなければ負ける)
    b = _duel(["ドラゴンクロー"], ["のしかかり"], own_hp=1)
    rolls = b.calc_damages((0, 0), (1, 0), "ドラゴンクロー")
    for hp in (rolls[3], rolls[10]):
        b.set_hp(1, 0, hp)
        assert _win(_probe(b, **EXP)["MOVE_0"]) == pytest.approx(sum(d >= hp for d in rolls) / 16)
    b.set_hp(1, 0, min(rolls))
    assert _probe(b, **EXP)["MOVE_0"] == math.inf


def test_miss_keeps_damage_average():
    # 倒せない攻撃: 当たり (平均ダメージ) と外れの勝率の平均
    hit = _probe(_duel(["ドラゴンクロー"], ["はねる"]), **EXP)["MOVE_0"]
    assert hit == _probe(_duel(["ドラゴンクロー"], ["はねる"]), **FIX)["MOVE_0"]
    b = _duel(["アクアテール"], ["はねる"])
    h, on = _probe(b, **FIX)["MOVE_0"], _probe(b, **EXP)["MOVE_0"]
    assert _win(on) == pytest.approx(0.9 * _win(h) + 0.1 * _win(0.0))


def test_no_branch_is_identical():
    b = _duel(["はたく", "ひっかく"], ["たいあたり", "はたく"], bench=["ガブリアス"])
    for depth in (1, 2):
        assert _probe(b, depth, **EXP) == _probe(b, depth, **FIX)


def test_multi_hit_checks_first_accuracy_only():
    # 連続技は撃破乱数を分けず、毎回判定する技も 1 発目の命中だけ分ける (トリプルアクセル = 90)
    b = _duel(["トリプルアクセル"], ["はねる"], foe_hp=200)
    h, on = _probe(b, **FIX)["MOVE_0"], _probe(b, **EXP)["MOVE_0"]
    v0 = _probe(_duel(["はねる"], ["はねる"], foe_hp=200), **FIX)["MOVE_0"]
    assert _win(on) == pytest.approx(0.9 * _win(h) + 0.1 * _win(v0))


def test_bad_k():
    with pytest.raises(ValueError):
        fj.SearchConfig(chance_k=0.0)
