import importlib.util
from pathlib import Path

import pytest

from fast_jpoke.compat import data as D

ROOT = Path(__file__).resolve().parents[2]


def test_lookup_small():
    assert "10まんボルト" in D.MOVES and "ないわざ" not in D.MOVES
    mv = D.MOVES["10まんボルト"]
    assert (mv.type, mv.category, mv.power, mv.pp) == ("でんき", "special", 90, 16)
    p = D.POKEDEX["ルカリオ"]
    assert p.types == ("かくとう", "はがね") and p.base[5] == 90
    assert "あくのはどう" in p.learnset
    assert D.NATURE_MODIFIER["いじっぱり"] == (1.0, 1.1, 1.0, 0.9, 1.0, 1.0)
    assert D.MEGA_STONES.get("ルカリオナイト", {}).get("ルカリオ") == "メガルカリオ"
    assert D.TYPES[0] == "" and "ステラ" in D.TYPES


def test_type_effectiveness_small():
    assert D.get_type_effectiveness("ほのお", ["くさ", "はがね"]) == 4.0
    assert D.get_type_effectiveness("ノーマル", ["ゴースト"]) == 0.0
    assert D.get_type_effectiveness("", ["くさ"]) == 1.0
    assert D.get_type_effectiveness("みず", []) == 1.0


def test_read_only():
    with pytest.raises(TypeError):
        D.MOVES["x"] = None  # type: ignore[index]
    with pytest.raises(AttributeError):
        D.POKEDEX["ルカリオ"].weight = 1  # type: ignore[misc]
    with pytest.raises(AttributeError):
        D.NO_SUCH_TABLE  # noqa: B018


def test_matches_jpoke(jpoke_data):
    J = jpoke_data
    from jpoke.data.learnset import LEARNSETS
    assert list(D.POKEDEX) == list(J.POKEDEX)
    for n, p in J.POKEDEX.items():
        q = D.POKEDEX[n]
        assert (list(q.types), list(q.base), list(q.abilities), q.weight, q.pre_evolution) == \
               (p.types, p.base, p.abilities, p.weight, p.pre_evolution), n
        assert list(q.learnset) == p.learnset, n
    assert list(D.MOVES) == list(J.MOVES)
    for n, m in J.MOVES.items():
        q = D.MOVES[n]
        assert (q.type, q.category, q.pp, q.power, q.accuracy, q.priority, q.crit_ratio, q.target, set(q.flags)) \
            == (m.type, m.category, m.pp, m.power, m.accuracy, m.priority, m.crit_ratio, m.target, m.flags), n
    assert list(D.ITEMS) == list(J.ITEMS) and list(D.ABILITIES) == list(J.ABILITIES)
    assert list(D.NATURES) == J.NATURES
    assert {k: list(v) for k, v in D.NATURE_MODIFIER.items()} == J.NATURE_MODIFIER
    assert list(D.TYPES) == J.TYPES
    assert {a: dict(r) for a, r in D.TYPE_MODIFIER.items()} == J.TYPE_MODIFIER
    assert {s: dict(f) for s, f in D.MEGA_STONES.items()} == J.MEGA_STONES
    assert list(D.MEGA_STONES) == list(J.MEGA_STONES)
    assert D.MEGA_POKEMONS == J.MEGA_POKEMONS
    assert {k: list(v) for k, v in D.LEARNSETS.items()} == LEARNSETS
    for a in J.TYPES:
        for d in J.TYPES:
            assert D.get_type_effectiveness(a, [d, "くさ"]) == J.get_type_effectiveness(a, [d, "くさ"])


def test_generated_up_to_date(jpoke_data):
    spec = importlib.util.spec_from_file_location("gen_compat", ROOT / "tools" / "codegen" / "gen_compat.py")
    gen = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(gen)
    out = ROOT / "python" / "fast_jpoke" / "compat"
    assert (out / "command.py").read_text(encoding="utf-8") == gen.gen_command()
    assert (out / "_data_gen.py").read_text(encoding="utf-8") == gen.gen_data(), \
        "tools/codegen/gen_compat.py を再実行してください"
