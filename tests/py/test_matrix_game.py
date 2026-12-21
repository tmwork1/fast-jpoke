"""根の利得行列 (collect_matrix) と混合均衡 (solve_matrix_game / inner_nash_k)。手作りの最小データ。"""
import pytest

import fast_jpoke as fj


def _battle():
    a = [dict(name="ガブリアス", moves=["じしん", "げきりん"]), dict(name="ハッサム", moves=["バレットパンチ"])]
    b = [dict(name="カイリュー", moves=["しんそく", "じしん"]), dict(name="ミミッキュ", moves=["じゃれつく"])]
    x = fj.Battle(a, b, seed=1, open_sheet=True, n_selected=2)
    x.start(([0, 1], [0, 1]))
    return x


def _cfg(**kw):
    return fj.SearchConfig(max_depth=2, time_limit=None, **kw)


def test_matrix_matches_minimax_scores():
    base = _battle().probe(0, _cfg())
    r = _battle().probe(0, _cfg(collect_matrix=True))
    assert base.matrix is None and r.scores == base.scores
    my, opp, rows = r.matrix
    assert my == list(r.scores) and all(len(x) == len(opp) for x in rows)
    assert [min(x) for x in rows] == list(r.scores.values())


def test_inner_nash_worst_only_is_minimax():
    base = _battle().probe(0, _cfg()).scores
    assert _battle().probe(0, _cfg(inner_nash_k=1.5, inner_worst_w=1.0)).scores == base
    with pytest.raises(ValueError):
        _cfg(inner_nash_k=0.0)


def test_solver():
    p, q, rows, lo, hi = fj.solve_matrix_game([[[1.0, 0.0], [0.0, 1.0]]])
    assert p == pytest.approx([0.5, 0.5], abs=0.02) and lo <= 0.5 + 1e-9 and hi >= 0.5 - 1e-9
    assert max(rows) == pytest.approx(hi)
    with pytest.raises(ValueError):
        fj.solve_matrix_game([[[1.0, float("inf")]]])
    with pytest.raises(ValueError):
        fj.solve_matrix_game([[[1.0], [0.5]], [[1.0]]])
