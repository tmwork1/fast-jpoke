"""価値関数の特徴量の版: 省略時は版 1 のまま、版 2 は後ろに足すだけ。"""
import pytest

import fast_jpoke as fj

N1, N2 = 86, 117
GOLDEN_VALUE = 0.024595225229859352
GOLDEN_SCORES = {"MOVE_0": 0.036197319626808167, "MOVE_1": 0.040374383330345154, "MOVE_2": 0.044529080390930176,
                 "SWITCH_1": 0.038824375718832016}
TEAMS = (
    [{"name": "カビゴン", "moves": ["のしかかり", "まもる", "はねる"], "item": "たべのこし"},
     {"name": "カイリュー", "moves": ["しんそく", "りゅうのまい"]}],
    [{"name": "ハッサム", "moves": ["バレットパンチ", "つるぎのまい"]},
     {"name": "ミミッキュ", "moves": ["かげうち", "じゃれつく"]}],
)


def battle(sand=3):
    b = fj.Battle(*TEAMS, seed=1, n_selected=2, open_sheet=True)
    b.start(([0, 1], [0, 1]))
    b.set_weather("すなあらし", sand)
    return b


def weights(path, version, n):
    """隠れ 4 の決まった重み。"""
    v = [((c * 7919 % 1009) - 454) / 4000 for c in range(2 * n * 4 + 4 + 4 + 1)]
    path.write_text(f"fjvf {version} {n} 2.0 2 4 1\n" + " ".join(["1"] * n) + "\n" + " ".join(map(str, v)))
    return fj.SearchConfig(max_depth=2, time_limit=None, fv_w=0.5, vf_w=1.0, vf_path=str(path), prune=True)


def test_version_1_is_the_default_and_the_prefix_of_version_2():
    b, cfg, cmds = battle(), fj.SearchConfig(max_depth=1), ("MOVE_1", "MOVE_0")
    old, new = b.vf_samples(0, cfg, cmds), b.vf_samples(0, cfg, cmds, version=2)
    assert old == b.vf_samples(0, cfg, cmds, version=1)
    for x, y in zip(old, new):
        for p, q in zip(x, y):
            assert (len(p), len(q), q[:N1]) == (N1, N2, p)
    names = fj.value_feature_names(2)
    assert (len(names), names[:N1]) == (N2, fj.value_feature_names())
    spent = names.index("a_protect_spent")       # まもる を打った子では、次の まもる が失敗する
    assert (new[0][0][spent], new[1][0][spent]) == (0.0, 1.0)
    with pytest.raises(ValueError):
        b.vf_samples(0, cfg, version=3)


def test_leaf_samples_versions_share_the_same_leaves():
    b, cfg = battle(), fj.SearchConfig(max_depth=1)
    old, new = b.leaf_samples(0, cfg, 4, 1, 7), b.leaf_samples(0, cfg, 4, 1, 7, version=2)
    assert old and len(old) == len(new)
    for p, q in zip(old, new):
        assert (len(p[1]), len(q[1])) == (N1, N2)
        assert (q[0], q[1][:N1], q[2][:N1], *q[3:]) == p


def test_version_1_weights_keep_their_values(tmp_path):
    """版 2 を足す前のビルド (d6aae90) で記録した値。"""
    cfg = weights(tmp_path / "v1.txt", 1, N1)
    b = battle()
    (me, op), _ = b.vf_samples(0, cfg)
    assert cfg.vf_value(me, op) == GOLDEN_VALUE
    assert b.probe(0, cfg).scores == GOLDEN_SCORES


def test_version_2_weights_see_the_remaining_turns(tmp_path):
    c1, c2 = weights(tmp_path / "v1.txt", 1, N1), weights(tmp_path / "v2.txt", 2, N2)
    a, b = battle(5), battle(3)

    def value(cfg, x, version):
        return cfg.vf_value(*x.vf_samples(0, cfg, version=version)[0])
    assert value(c1, a, 1) == value(c1, b, 1)
    assert value(c2, a, 2) != value(c2, b, 2)
    me, op = a.vf_samples(0, c2, version=2)[0]
    assert c2.vf_value(me, op) == -c2.vf_value(op, me)
    assert a.probe(0, c2).scores != a.probe(0, c1).scores
    with pytest.raises(ValueError):
        c2.vf_value(me[:N1], op[:N1])
