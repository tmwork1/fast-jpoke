"""jpoke 側の差分テスト用フック (jpoke リポジトリは変更しない)。

- `RecordingRandom`: `random.Random` のサブクラス。消費した 32bit 語数 (`draws`) を数え、
  任意で呼び出しトレース `(method, args, result, draws_before)` を記録する。
  `install_recording_random(battle)` で `battle.random` を同じ状態のまま差し替える
  (jpoke は乱数を常に `battle.random` 属性経由で引くため差し替えが効く)。
- `rng_fingerprint`: `{"draws", "index", "crc32"}`。Rust 側 `fj_core::log::dump::RngFingerprint` と同じ。
  `index` は `getstate()` の位置、`crc32` は `zlib.crc32(struct.pack("<624I", *mt))`。
- `count_draws`: 状態 a から b まで何語進んだかを影 RNG で数える (Rust 側と同じ方式、検証用)。

語数の規則 (CPython 3.11): `random()` = 2 語、`getrandbits(k)` = ceil(k/32) 語 (k=0 は 0)。
`randint/randrange/choice/shuffle/sample` は内部で `getrandbits` を呼ぶ
(サブクラスで `getrandbits` を上書きすると `_randbelow_with_getrandbits` が選ばれる)。
"""
from __future__ import annotations

import random
import struct
import zlib
from typing import Any

_MT_N = 624


class RecordingRandom(random.Random):
    """消費語数を数える Random。`trace=True` で呼び出しを記録する。"""

    def __init__(self, x: Any = None, trace: bool = False):
        self.draws = 0
        self.trace: list[tuple] | None = [] if trace else None
        self._depth = 0
        super().__init__(x)

    @classmethod
    def from_random(cls, r: random.Random, trace: bool = False) -> "RecordingRandom":
        new = cls(0, trace=trace)
        new.setstate(r.getstate())
        return new

    def random(self) -> float:
        before = self.draws
        v = super().random()
        self.draws += 2
        self._record("random", (), v, before)
        return v

    def getrandbits(self, k: int) -> int:
        before = self.draws
        v = super().getrandbits(k)
        self.draws += (k + 31) // 32
        self._record("getrandbits", (k,), v, before)
        return v

    def _record(self, method: str, args: tuple, result: Any, before: int) -> None:
        if self.trace is not None and self._depth == 0:
            self.trace.append((method, args, result, before))

    # 上位メソッドは内部の getrandbits を個別に記録せず 1 件にまとめる
    def _wrap(name):  # noqa: N805
        def f(self, *args, **kwargs):
            before = self.draws
            self._depth += 1
            try:
                v = getattr(random.Random, name)(self, *args, **kwargs)
            finally:
                self._depth -= 1
            if self.trace is not None and self._depth == 0:
                shown = tuple(len(a) if isinstance(a, (list, tuple)) else a for a in args)
                self.trace.append((name, shown, v if name != "shuffle" else None, before))
            return v
        f.__name__ = name
        return f

    randint = _wrap("randint")
    randrange = _wrap("randrange")
    choice = _wrap("choice")
    shuffle = _wrap("shuffle")
    sample = _wrap("sample")
    del _wrap


def install_recording_random(battle, trace: bool = False) -> RecordingRandom:
    """`battle.random` を状態を保ったまま RecordingRandom に差し替える (start 前に呼ぶ)。"""
    rr = RecordingRandom.from_random(battle.random, trace=trace)
    battle.random = rr
    return rr


def mt_crc32(r: random.Random) -> int:
    state = r.getstate()[1]
    return zlib.crc32(struct.pack(f"<{_MT_N}I", *state[:_MT_N]))


def rng_fingerprint(r: random.Random) -> dict[str, int]:
    state = r.getstate()[1]
    return {
        "draws": getattr(r, "draws", -1),
        "index": state[_MT_N],
        "crc32": zlib.crc32(struct.pack(f"<{_MT_N}I", *state[:_MT_N])),
    }


def count_draws(a: random.Random, b: random.Random, limit: int = 1_000_000) -> int:
    """a の状態から何語進めると b の状態になるか (見つからなければ -1)。a は変更しない。"""
    shadow = random.Random()
    shadow.setstate(a.getstate())
    target = b.getstate()
    for n in range(limit + 1):
        if shadow.getstate() == target:
            return n
        shadow.getrandbits(32)
    return -1
