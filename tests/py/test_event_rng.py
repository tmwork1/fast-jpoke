"""探索中の行動判定・特性・回数の扱い (common_rng / likely_events)。手作りの最小データ。"""
import pytest

import fast_jpoke as fj

FIX = dict(max_depth=1, time_limit=None, critical_mode="guaranteed_only", effect_chance_threshold=1.0, collect_matrix=True)


def _row(move, seed, *, foe=("のしかかり", "のしかかり"), ability="", ailment=None, **kw):
    """自分の技 1 つに対する、相手の応手ごとの評価値。"""
    b = fj.Battle([dict(name="ガブリアス", moves=[move])], [dict(name="カビゴン", moves=list(foe), ability=ability)],
                  seed=seed, open_sheet=True, n_selected=1)
    b.start(([0], [0]))
    if ailment:
        b.set_ailment(1, 0, ailment, force=True)
    return b.probe(0, fj.SearchConfig(**FIX, **kw)).matrix[2][0]


CASES = [
    dict(move="はねる", ailment="こおり"),
    dict(move="はねる", ailment="まひ"),
    dict(move="ドラゴンクロー", ability="ほのおのからだ", foe=("はねる", "はねる")),
    dict(move="スケイルショット", foe=("はねる", "はねる")),
]


@pytest.mark.parametrize("case", CASES, ids=["こおり", "まひ", "ほのおのからだ", "連続技"])
def test_events(case):
    seeds = range(24)
    off = [_row(seed=s, **case) for s in seeds]
    common = [_row(seed=s, common_rng=True, **case) for s in seeds]
    assert any(a != b for a, b in off), "既定は応手ごとに別の標本"
    assert all(a == b for a, b in common), "共通乱数は同じ出来事が揃う"
    assert len({a for a, _ in common}) > 1, "seed が違えば結果も違う"
    for kw in ({}, {"common_rng": True}):
        assert len({v for s in seeds for v in _row(seed=s, likely_events=True, **kw, **case)}) == 1, "固定なら seed によらない"


def test_likely_outcomes():
    # こおりは溶けない (溶ければ のしかかり で HP が減る)、3 回当たる
    frozen = _row("はねる", 0, ailment="こおり", likely_events=True)[0]
    assert frozen == max(v for s in range(24) for v in _row("はねる", s, ailment="こおり"))
    hits = sorted({v for s in range(40) for v in _row("スケイルショット", s, foe=("はねる",), common_rng=True)})
    assert len(hits) == 4 and _row("スケイルショット", 0, foe=("はねる",), likely_events=True) == [hits[1]]
