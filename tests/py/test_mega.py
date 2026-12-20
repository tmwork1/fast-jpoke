"""mega API (get_mega_base / get_mega_forms / mega_stones) を jpoke と全種族で突合する。"""
from __future__ import annotations

import re

import pytest

from .conftest import n

jdata = pytest.importorskip("jpoke.data")
from jpoke.data.megaevol import MEGA_STONES, get_mega_base, get_mega_forms  # noqa: E402

ALL = list(jdata.POKEDEX)


def test_mega_stones_equal_and_ordered():
    ms = n.data.mega_stones()
    assert ms == MEGA_STONES
    assert list(ms) == list(MEGA_STONES)
    for k in ms:
        assert list(ms[k].items()) == list(MEGA_STONES[k].items())


def test_get_mega_base_all_species():
    for name in ALL + ["ないポケモン", ""]:
        assert n.get_mega_base(name) == get_mega_base(name), name
    assert n.data.get_mega_base("メガリザードンX") == ("リザードン", "リザードナイトX")


def test_get_mega_forms_all_species():
    for name in ALL + ["ないポケモン", ""]:
        got = n.get_mega_forms(name)
        assert list(got.items()) == list(get_mega_forms(name).items()), name
    a = n.get_mega_forms("リザードン")
    a["x"] = "y"
    assert "x" not in n.get_mega_forms("リザードン")  # 毎回新しい dict


def _strip(s: str) -> str:
    return re.sub(r"\(.*\)$", "", s)


def test_get_mega_forms_loose():
    groups: dict[str, list[str]] = {}
    for s in ALL:
        groups.setdefault(_strip(s), []).append(s)
    for name, members in groups.items():
        strict = get_mega_forms(name)
        loose = n.get_mega_forms(name, loose=True)
        if strict:
            assert loose == strict, name
            continue
        exp: dict = {}
        for s in members:
            exp.update(get_mega_forms(s))
        assert loose == exp, name
    # 括弧付きの名前は loose でも厳密
    for s in ALL:
        if "(" in s:
            assert n.get_mega_forms(s, loose=True) == get_mega_forms(s), s
