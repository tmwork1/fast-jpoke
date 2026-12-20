"""jpoke.data 互換の読み取り専用 Mapping (bot が使う名前)。

`from fast_jpoke.compat.data import MOVES, POKEDEX, ...` で jpoke.data と同じ使い方ができる
(`X in MOVES`, `MOVES.get(n)`, `POKEDEX[n].types`, 反復順 = jpoke の dict 順)。
値は凍結 dataclass (jpoke の `PokemonData`/`MoveData` の静的フィールドのみ。リストは tuple)。
ITEMS/ABILITIES の値は名前だけを持つ (ハンドラは持たない)。

データは生成物 `_data_gen.py` (jpoke から `tools/codegen/gen_compat.py` で生成) を初回アクセス時に展開する。
"""
from __future__ import annotations

import base64
import json
import zlib
from collections.abc import Iterable, Mapping
from dataclasses import dataclass
from types import MappingProxyType
from typing import Any

__all__ = [
    "POKEDEX", "MOVES", "ITEMS", "ABILITIES", "TYPES", "TYPE_MODIFIER", "NATURES", "NATURE_MODIFIER",
    "MEGA_STONES", "MEGA_POKEMONS", "LEARNSETS", "JPOKE_VERSION",
    "SpeciesData", "MoveData", "ItemData", "AbilityData", "get_type_effectiveness",
]


@dataclass(frozen=True, slots=True)
class SpeciesData:
    """jpoke `PokemonData` の静的フィールド。"""
    name: str
    types: tuple[str, ...]
    base: tuple[int, ...]          # H A B C D S
    abilities: tuple[str, ...]     # 特性なしは ("",) (jpoke と同じ)
    weight: float
    pre_evolution: str

    @property
    def learnset(self) -> tuple[str, ...]:
        """jpoke `PokemonData.learnset` (ps-champ-ja の生データ。無ければ空)。"""
        return LEARNSETS.get(self.name, ())


@dataclass(frozen=True, slots=True)
class MoveData:
    """jpoke `MoveData` の静的フィールド。"""
    name: str
    type: str
    category: str                  # "physical" | "special" | "status"
    pp: int
    power: int | None
    accuracy: int | None
    priority: int
    crit_ratio: int
    target: str
    flags: frozenset[str]


@dataclass(frozen=True, slots=True)
class ItemData:
    name: str


@dataclass(frozen=True, slots=True)
class AbilityData:
    name: str


def _load() -> dict[str, Any]:
    from fast_jpoke.compat._data_gen import BLOB
    return json.loads(zlib.decompress(base64.b85decode(BLOB)))


def _build(raw: dict[str, Any]) -> dict[str, Any]:
    table = raw["learnset_table"]
    learnsets = {sp: tuple(table[i] for i in ids) for sp, ids in raw["learnsets"]}
    mega = {s: MappingProxyType(dict(f)) for s, f in raw["mega_stones"]}
    return {
        "POKEDEX": MappingProxyType({
            n: SpeciesData(n, tuple(t), tuple(b), tuple(a), w, pre) for n, t, b, a, w, pre in raw["pokedex"]
        }),
        "MOVES": MappingProxyType({
            m[0]: MoveData(*m[:9], frozenset(m[9])) for m in raw["moves"]
        }),
        "ITEMS": MappingProxyType({n: ItemData(n) for n in raw["items"]}),
        "ABILITIES": MappingProxyType({n: AbilityData(n) for n in raw["abilities"]}),
        "NATURE_MODIFIER": MappingProxyType({n: tuple(v) for n, v in raw["natures"]}),
        "NATURES": tuple(n for n, _ in raw["natures"]),
        "TYPE_MODIFIER": MappingProxyType({a: MappingProxyType(dict(row)) for a, row in raw["type_modifier"]}),
        "TYPES": tuple(a for a, _ in raw["type_modifier"]),
        "MEGA_STONES": MappingProxyType(mega),
        "MEGA_POKEMONS": frozenset(m for f in mega.values() for m in f.values()),
        "LEARNSETS": MappingProxyType(learnsets),
    }


_TABLES: dict[str, Any] | None = None


def _tables() -> dict[str, Any]:
    global _TABLES
    if _TABLES is None:
        _TABLES = _build(_load())
        globals().update(_TABLES)   # 2 回目以降は通常の属性参照
    return _TABLES


def __getattr__(name: str) -> Any:
    if name == "JPOKE_VERSION":
        from fast_jpoke.compat._data_gen import JPOKE_VERSION
        return JPOKE_VERSION
    if name in __all__:
        tables = _tables()
        if name in tables:
            return tables[name]
    raise AttributeError(f"module {__name__!r} has no attribute {name!r}")


def get_type_effectiveness(attack_type: str, defense_types: Iterable[str]) -> float:
    """jpoke `get_type_effectiveness` と同じ (静的な相性表の積。未知のタイプは 1.0)。"""
    modifier = 1.0
    atk_chart: Mapping[str, float] = _tables()["TYPE_MODIFIER"].get(attack_type, {})
    for def_type in defense_types:
        modifier *= atk_chart.get(def_type, 1.0)
    return modifier
