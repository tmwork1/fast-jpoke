"""`fast_jpoke.data`: ネイティブのデータ問い合わせ (`fast_jpoke._native.data`) の再輸出 (PHASE4_5 §3.2)。

jpoke.data 互換の Mapping (`MOVES`, `POKEDEX`, ...) は `fast_jpoke.compat.data`。
"""
from __future__ import annotations

from collections.abc import Sequence
from typing import Any, Literal

from fast_jpoke import _native

__all__ = [
    "resolve_species", "species", "move", "type_effectiveness", "is_known", "mega_stones",
    "get_mega_base", "get_mega_forms",
]

Kind = Literal["species", "move", "item", "ability", "nature"]


def _native_fn(name: str, owner: Any = None) -> Any:
    owner = getattr(_native, "data", None) if owner is None else owner
    fn = getattr(owner, name, None)
    if fn is None:
        raise NotImplementedError(f"fast_jpoke._native に {name} がありません (古いビルド?)")
    return fn


def resolve_species(name: str) -> str:
    """bot `resolve_species` と同規則 (完全一致 → 括弧除去 → base+"(" 前方一致の最初 → そのまま)。"""
    return _native_fn("resolve_species")(name)


def species(name: str) -> dict[str, Any]:
    """`{"types": [...], "base": [6], "abilities": [...], "weight": float}`。不明なら UnknownNameError。"""
    return _native_fn("species")(name)


def move(name: str) -> dict[str, Any]:
    """`{"type", "category", "power", "accuracy" (None 可), "pp", "priority"}`。不明なら UnknownNameError。"""
    return _native_fn("move")(name)


def type_effectiveness(atk: str, defs: Sequence[str]) -> float:
    """jpoke `get_type_effectiveness` と同値。"""
    return _native_fn("type_effectiveness")(atk, list(defs))


def is_known(kind: Kind, name: str) -> bool:
    return _native_fn("is_known")(kind, name)


def mega_stones() -> dict[str, dict[str, str]]:
    """jpoke `MEGA_STONES` 互換 `{stone: {base: mega}}`。"""
    return _native_fn("mega_stones")()


def get_mega_base(mega_name: str) -> tuple[str, str] | None:
    """jpoke `get_mega_base` と同値。"""
    return _native_fn("get_mega_base", _native)(mega_name)


def get_mega_forms(name: str, *, loose: bool = False) -> dict[str, str]:
    """jpoke `get_mega_forms` と同値 (接尾辞なし名 "シャリタツ" でも引ける)。``loose`` は互換のため受けるだけ。"""
    return _native_fn("get_mega_forms", _native)(name, loose=loose)
