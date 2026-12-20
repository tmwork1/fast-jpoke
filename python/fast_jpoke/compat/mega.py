"""mega API (jpoke `get_mega_base` / `get_mega_forms` 互換)。

ネイティブ (`fast_jpoke._native`) にあればそれを使い、無ければ `compat.data.MEGA_STONES` からの
Python 実装 (`py_get_mega_base` / `py_get_mega_forms`) で代用する。両者は jpoke と全種族一致をテストで確認。
"""
from __future__ import annotations

import functools
import re

from fast_jpoke import _native

__all__ = ["get_mega_base", "get_mega_forms", "py_get_mega_base", "py_get_mega_forms", "strip_form"]

_FORM_RE = re.compile(r"\(.*\)$")


def strip_form(name: str) -> str:
    """末尾の括弧フォルム表記を除く (bot `integrity.strip_form` と同規則)。"""
    return _FORM_RE.sub("", name or "")


@functools.cache
def _indexes() -> tuple[dict[str, tuple[str, str]], dict[str, dict[str, str]]]:
    # jpoke `_MEGA_BASE` / `_MEGA_FORMS` と同じ構築 (重複は後勝ち)
    from fast_jpoke.compat.data import MEGA_STONES
    base_of: dict[str, tuple[str, str]] = {}
    forms_of: dict[str, dict[str, str]] = {}
    for stone, forms in MEGA_STONES.items():
        for base, mega in forms.items():
            base_of[mega] = (base, stone)
            forms_of.setdefault(base, {})[stone] = mega
    return base_of, forms_of


def py_get_mega_base(mega_name: str) -> tuple[str, str] | None:
    """メガ形態名 → (メガシンカ前の種族名, メガストーン名)。メガ形態でなければ None。"""
    return _indexes()[0].get(mega_name)


def py_get_mega_forms(name: str, *, loose: bool = False) -> dict[str, str]:
    """種族名 → {メガストーン名: メガ形態名} (新しい dict)。jpoke `get_mega_forms` と同じ規則:
    完全一致を優先し、無ければフォルム違い種族を接尾辞なしの名前 (例 "シャリタツ") で解決する
    (同じストーンで複数フォルムが該当すれば先に現れる側)。``loose`` は互換のため受けるだけ。
    """
    del loose
    forms_of = _indexes()[1]
    forms = forms_of.get(name)
    if forms:
        return dict(forms)
    out: dict[str, str] = {}
    for base, fs in forms_of.items():
        if "(" in base and base.split("(", 1)[0] == name:
            for stone, mega in fs.items():
                out.setdefault(stone, mega)
    return out


get_mega_base = getattr(_native, "get_mega_base", py_get_mega_base)
get_mega_forms = getattr(_native, "get_mega_forms", py_get_mega_forms)
