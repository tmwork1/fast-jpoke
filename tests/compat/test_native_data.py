"""fast_jpoke.data (ネイティブ再輸出) が compat.data / jpoke と同値か。"""
import re

import pytest

import fast_jpoke as fj
from fast_jpoke.compat import data as D

from .conftest import needs_native


def test_wrappers_exist():
    for n in fj.data.__all__:
        assert callable(getattr(fj.data, n))


@needs_native("data.species", "data.move")
def test_species_move_match_compat():
    for n, p in D.POKEDEX.items():
        s = fj.data.species(n)
        assert (list(s["types"]), list(s["base"]), list(s["abilities"]), s["weight"]) == \
               (list(p.types), list(p.base), list(p.abilities), p.weight), n
    for n, m in D.MOVES.items():
        d = fj.data.move(n)
        assert (d["type"], d["category"], d["power"], d["accuracy"], d["pp"], d["priority"]) == \
               (m.type, m.category, m.power, m.accuracy, m.pp, m.priority), n


@needs_native("data.species", "UnknownNameError")
def test_unknown_name():
    with pytest.raises(fj.UnknownNameError):
        fj.data.species("そんなポケモン")
    with pytest.raises(ValueError):
        fj.data.move("そんなわざ")


@needs_native("data.is_known")
def test_is_known_matches_compat():
    tables = {"species": D.POKEDEX, "move": D.MOVES, "ability": D.ABILITIES, "nature": D.NATURE_MODIFIER}
    for kind, table in tables.items():
        for n in list(table)[:50]:
            assert fj.data.is_known(kind, n), (kind, n)
        assert not fj.data.is_known(kind, "存在しない名前")
    assert fj.data.is_known("item", "たべのこし")


@needs_native("data.type_effectiveness")
def test_type_effectiveness_matches_compat():
    for a in D.TYPES:
        for d in D.TYPES:
            assert fj.data.type_effectiveness(a, [d]) == D.get_type_effectiveness(a, [d]), (a, d)
    assert fj.data.type_effectiveness("ほのお", ("くさ", "はがね")) == 4.0


def _bot_resolve(name):  # bot battle_state.resolve_species の規則
    if name in D.POKEDEX:
        return name
    base = re.sub(r"\(.*\)$", "", name)
    if base in D.POKEDEX:
        return base
    return next((k for k in D.POKEDEX if k.startswith(base + "(")), name)


@needs_native("data.resolve_species")
def test_resolve_species_matches_bot_rule():
    names = ["ルカリオ", "ルカリオ(ほげ)", "ストリンダー", "シャリタツ", "存在しない", ""]
    names += [re.sub(r"\(.*\)$", "", n) for n in list(D.POKEDEX)[::7]]
    for n in names:
        assert fj.data.resolve_species(n) == _bot_resolve(n), n
