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
    for name in ALL + ["ないポケモン", "", "シャリタツ", "ニャオニクス"]:
        got = n.get_mega_forms(name)
        assert list(got.items()) == list(get_mega_forms(name).items()), name
    a = n.get_mega_forms("リザードン")
    a["x"] = "y"
    assert "x" not in n.get_mega_forms("リザードン")  # 毎回新しい dict


def _strip(s: str) -> str:
    return re.sub(r"\(.*\)$", "", s)


def test_get_mega_forms_loose():
    # 接尾辞なし名も jpoke が解決する (2026-12-21)。loose は互換のため受けるだけで結果は同じ
    for name in sorted({_strip(s) for s in ALL}) + ALL:
        assert list(n.get_mega_forms(name, loose=True).items()) == list(get_mega_forms(name).items()), name
    assert n.get_mega_forms("シャリタツ") == {"シャリタツナイト": "メガシャリタツ"}


def test_get_mega_forms_bracket_forms_and_regional():
    assert n.get_mega_forms("シャリタツ(たれた)") == {"シャリタツナイト": "メガシャリタツ"}
    assert n.get_mega_forms("フラエッテ(えいえん)") == {"フラエッテナイト": "メガフラエッテ"}
    assert n.get_mega_forms("フラエッテ") == {}
    assert n.get_mega_base("メガフラエッテ")[0] == "フラエッテ(えいえん)"
    assert n.get_mega_forms("ヤドラン(ガラル)") == {}
    assert n.get_mega_forms("ライチュウ(アローラ)") == {}
