import pytest

import fast_jpoke as fj
from fast_jpoke import _native
from fast_jpoke.compat import data as D
from fast_jpoke.compat.mega import py_get_mega_base, py_get_mega_forms, strip_form

from .conftest import needs_native


def test_py_small():
    assert py_get_mega_base("メガルカリオ") == ("ルカリオ", "ルカリオナイト")
    assert py_get_mega_base("ルカリオ") is None
    forms = py_get_mega_forms("リザードン")
    assert forms == {"リザードナイトX": "メガリザードンX", "リザードナイトY": "メガリザードンY"}
    forms["x"] = "y"  # 呼び出しごとに新しい dict
    assert "x" not in py_get_mega_forms("リザードン")
    assert py_get_mega_forms("ピカチュウ") == {}


def test_loose():
    # シャリタツは (そった) だけ登録。括弧なし名・他フォームでも引ける。リージョン/キョダイは不可。loose は無効
    assert py_get_mega_forms("シャリタツ") == {"シャリタツナイト": "メガシャリタツ"}
    assert py_get_mega_forms("シャリタツ", loose=True) == {"シャリタツナイト": "メガシャリタツ"}
    assert py_get_mega_forms("シャリタツ(たれた)", loose=True) == {"シャリタツナイト": "メガシャリタツ"}
    assert py_get_mega_forms("フラエッテ") == {} and py_get_mega_forms("フラエッテ(えいえん)")
    assert py_get_mega_forms("ヤドラン(ガラル)") == {} and py_get_mega_forms("リザードン(キョダイ)") == {}
    assert py_get_mega_forms("リザードン", loose=True) == py_get_mega_forms("リザードン")
    assert strip_form("ストリンダー(ハイ)") == "ストリンダー" and strip_form("") == ""


def _all_names():
    return list(D.POKEDEX) + ["", "存在しない", "シャリタツ"]


def test_py_matches_jpoke_all_species(jpoke_data):
    J = jpoke_data
    for n in _all_names():
        assert py_get_mega_base(n) == J.get_mega_base(n), n
        assert py_get_mega_forms(n) == J.get_mega_forms(n), n


@needs_native("get_mega_base", "get_mega_forms")
def test_native_matches_jpoke_all_species(jpoke_data):
    J = jpoke_data
    assert fj.get_mega_base is _native.get_mega_base
    for n in _all_names():
        assert _native.get_mega_base(n) == J.get_mega_base(n), n
        assert _native.get_mega_forms(n) == J.get_mega_forms(n), n


@needs_native("get_mega_forms")
def test_native_loose_matches_py():
    for n in _all_names() + [strip_form(n) for n in D.POKEDEX]:
        assert _native.get_mega_forms(n, loose=True) == py_get_mega_forms(n, loose=True), n


@needs_native("data.mega_stones")
def test_native_mega_stones_matches_jpoke(jpoke_data):
    assert fj.data.mega_stones() == jpoke_data.MEGA_STONES
