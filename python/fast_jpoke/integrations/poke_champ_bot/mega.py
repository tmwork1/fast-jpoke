"""メガ形態の検索と `MEGA_STONES` (bot `team_preview.py` / `decision.py` の jpoke 依存の置き換え)。

- `mega_base_of(name)`: bot `team_preview.mega_base_of` (team_preview.py:83-103) と同じ規則。
- `mega_forms(name, mega_index)`: bot `team_preview.mega_forms` (:125-136)。bot はスプライト一覧から作る
  `{メガ形態のスプライト名: ベース}` (`_mega_index`) で絞るので、それを引数で受ける (`build_mega_index(stems)` で作れる)。
  `mega_index=None` なら絞らず、括弧なし名は `get_mega_forms(loose=True)` で補う。
- `MEGA_STONES`: jpoke `jpoke.data.megaevol.MEGA_STONES` と同じ `{ストーン: {ベース: メガ}}` の読み取り Mapping (初回アクセスで構築)。
- `mega_name` / `can_mega` / `is_mega`: bot `decision._mega_name` (:250-251) / `can_mega` (:614-616) / `_is_mega` (:688-689)。
"""
from __future__ import annotations

import re
from collections.abc import Iterable, Iterator, Mapping
from typing import Any

import fast_jpoke as fj

__all__ = ["MEGA_STONES", "mega_name", "can_mega", "is_mega", "mega_base_of", "mega_forms", "build_mega_index",
           "strip_form"]


class _LazyMegaStones(Mapping[str, Mapping[str, str]]):
    """`fj.data.mega_stones()` を初回アクセスで読む Mapping (import 時にネイティブを呼ばない)。"""

    _d: dict[str, dict[str, str]] | None = None

    def _data(self) -> dict[str, dict[str, str]]:
        if self._d is None:
            self._d = fj.data.mega_stones()
        return self._d

    def __getitem__(self, k: str) -> Mapping[str, str]:
        return self._data()[k]

    def __iter__(self) -> Iterator[str]:
        return iter(self._data())

    def __len__(self) -> int:
        return len(self._data())

    def __contains__(self, k: object) -> bool:
        return k in self._data()

    def get(self, k: str, default: Any = None) -> Any:
        return self._data().get(k, default)


MEGA_STONES: Mapping[str, Mapping[str, str]] = _LazyMegaStones()


def mega_name(species: str, item: str) -> str:
    """bot `decision._mega_name`: 持ち物でメガシンカした後の名前 (メガしなければ species)。"""
    return MEGA_STONES.get(item, {}).get(species, species)


def can_mega(build: Any, st: Any) -> bool:
    """bot `decision.can_mega` (build: PokemonBuild, st: OwnMonState)。"""
    return not st.megaevolved and build.species in MEGA_STONES.get(build.item, {})


def is_mega(build: Any) -> bool:
    """bot `decision._is_mega`。"""
    return bool(build.item) and build.item in MEGA_STONES


def strip_form(name: str) -> str:
    return re.sub(r"\(.*\)$", "", name)


def mega_base_of(name: str, stems: Iterable[str] | None = None) -> str | None:
    """bot `team_preview.mega_base_of` と同値 (``stems`` は互換のため受けるが使わない)。"""
    if not name.startswith("メガ"):
        return None
    r = fj.get_mega_base(name)
    if r is None:
        return None
    base = r[0]
    rest = name[2:]
    cand = rest[:-1] if rest[-1:] in ("X", "Y", "Z") else rest
    for c in (rest, cand):
        if base == c:
            return base
        if strip_form(base) == c:
            return c
    return base


def build_mega_index(stems: Iterable[str]) -> dict[str, str]:
    """bot `team_preview._mega_index` と同値: `{メガ形態のスプライト名: ベース種族名}`。"""
    out = {}
    for n in set(stems):
        if n.startswith("メガ"):
            b = mega_base_of(n)
            if b is not None:
                out[n] = b
    return out


def mega_forms(name: str, mega_index: Mapping[str, str] | None = None) -> list[str]:
    """bot `team_preview.mega_forms` と同値 (``mega_index`` = bot の `_mega_index()`)。"""
    forms = fj.get_mega_forms(name)
    if not forms:
        if mega_index is None:
            forms = fj.get_mega_forms(name, loose=True)
        else:
            base = strip_form(name)
            forms = {}
            for _m, b in mega_index.items():
                if strip_form(b) == base:
                    forms.update(fj.get_mega_forms(b))
    if mega_index is None:
        return sorted(set(forms.values()))
    return sorted(m for m in set(forms.values()) if m in mega_index)
