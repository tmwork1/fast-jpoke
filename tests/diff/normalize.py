"""差分テスト用の正規化状態と比較ヘルパー。

Snapshot (JSON 化可能な dict, キー順も固定):
    {
      "turn": int,
      "winner": int | None,
      "sides": [SideState, SideState],
      "field": {"weather": [name, count] | None, "terrain": [name, count] | None,
                "global": {name: count}},
      "logs": [str, ...],     # 前回スナップショット以降に追加されたイベントログ
      "rng": {"draws": int, "index": int, "crc32": int},   # battle.random の指紋 (省略可)
    }
SideState: {"active": int | None, "fields": {name: count}, "team": [MonState, ...]}
MonState: {"species", "hp", "max_hp", "ailment": [name, count, elapsed] | None,
           "ranks": {stat: n} (0 は省略), "volatiles": {name: count},
           "ability", "item", "tera": bool, "types": [名前, ...], "ability_activated": bool, "ability_count": int, "times_hit": int,
           "last_move": 名前 | None, "failed_or_immobile": bool, "moves": [[name, pp], ...]}
ログ行: `idx|LogCode名|pokemon|payload` (payload は `json.dumps(asdict, ensure_ascii=False, sort_keys=True)`)。

fast_jpoke 側は `fj_core::Battle::diff_snapshot` (crates/fj-core/src/log/dump.rs) が同じ形を出力する。
比較は `find_divergence` / `first_divergence`。"rng" は各スナップショットの末尾キーなので、
同じスナップショット内では状態・ログの不一致が先に報告される。
"""
from __future__ import annotations

import json
from dataclasses import dataclass
from typing import Any

Snapshot = dict[str, Any]


def _log_str(log) -> str:
    payload = None
    d = log.to_dict()
    if d["payload"] is not None:
        payload = json.dumps(d["payload"], ensure_ascii=False, sort_keys=True, default=str)
    return f"{d['idx']}|{d['log']}|{d['pokemon'] or ''}|{payload or ''}"


def _mon_state(mon) -> dict[str, Any]:
    ailment = mon.ailment
    return {
        "species": mon.name,
        "hp": mon.hp,
        "max_hp": mon.max_hp,
        "ailment": [ailment.name, ailment.count, ailment.elapsed_turns] if ailment.name else None,
        "ranks": {k: v for k, v in mon.boosts.items() if v},
        "volatiles": {name: v.count for name, v in sorted(mon.volatiles.items())},
        "ability": mon.ability.name,
        "item": mon.item.name,
        "tera": mon.is_terastallized,
        "types": list(mon.types),
        "ability_activated": mon.ability.activated_since_switch_in,
        "ability_count": mon.ability.count,
        "times_hit": mon.times_hit,
        "last_move": mon.last_move_name,
        "failed_or_immobile": mon.failed_or_immobile_last_turn,
        "moves": [[mv.base_name, mv.pp] for mv in mon.moves],
    }


def _active_fields(manager) -> dict[str, int]:
    return {f.name: f.count for f in manager.fields.values() if f.is_active}


def _exclusive(field) -> list[Any] | None:
    return [field.name, field.count] if field.is_active else None


def snapshot_from_jpoke(battle, log_start: int = 0, rng: dict[str, int] | None = None) -> Snapshot:
    """jpoke の Battle から正規化状態を作る。`log_start` 以降のイベントログを含める。"""
    sides = []
    for i, state in enumerate(battle.states):
        sides.append({
            "active": state.active_index,
            "fields": _active_fields(battle.side_managers[i]),
            "team": [_mon_state(m) for m in state.team],
        })
    snap = {
        "turn": battle.turn,
        "winner": battle.winner_index,
        "sides": sides,
        "field": {
            "weather": _exclusive(battle.raw_weather),
            "terrain": _exclusive(battle.terrain),
            "global": _active_fields(battle.global_manager),
        },
        "logs": [_log_str(log) for log in battle.event_logger.logs[log_start:]],
    }
    if rng is not None:
        snap["rng"] = rng
    return snap


def _diff(a: Any, b: Any, path: str) -> str | None:
    """最初に異なる箇所のパスを返す (同一なら None)。"""
    if isinstance(a, dict) and isinstance(b, dict):
        for k in list(a.keys()) + [k for k in b.keys() if k not in a]:
            if k not in a or k not in b:
                return f"{path}.{k} (片側のみ: a={a.get(k, '<なし>')!r}, b={b.get(k, '<なし>')!r})"
            d = _diff(a[k], b[k], f"{path}.{k}")
            if d:
                return d
        return None
    if isinstance(a, list) and isinstance(b, list):
        for i, (x, y) in enumerate(zip(a, b)):
            d = _diff(x, y, f"{path}[{i}]")
            if d:
                return d
        if len(a) != len(b):
            return f"{path} (長さ: a={len(a)}, b={len(b)})"
        return None
    if a != b:
        return f"{path} (a={a!r}, b={b!r})"
    return None


def _fp(snap: Snapshot | None) -> str:
    r = (snap or {}).get("rng")
    if not r:
        return "-"
    return f"(draws={r['draws']}, index={r['index']}, crc32={r['crc32']:08x})"


@dataclass
class Divergence:
    """最初の不一致。`snap` は列の添字 (0 = start 直後)。"""
    snap: int
    turn: Any
    detail: str               # ".sides[1].team[0].hp (a=120, b=118)" / 長さ不一致の説明
    rng_a: str                # そのスナップショットの RNG 指紋
    rng_b: str
    first_rng_snap: int | None  # RNG 指紋が最初に食い違ったスナップショット (無ければ None)

    def __str__(self) -> str:
        s = f"snap[{self.snap}] turn={self.turn}: {self.detail} | rng a={self.rng_a} b={self.rng_b}"
        if self.first_rng_snap is not None:
            s += f" | RNG は snap[{self.first_rng_snap}] で最初にずれた"
        return s


def _first_rng_divergence(a: list[Snapshot], b: list[Snapshot]) -> int | None:
    for i, (x, y) in enumerate(zip(a, b)):
        if "rng" in x and "rng" in y and x["rng"] != y["rng"]:
            return i
    return None


def find_divergence(a: list[Snapshot], b: list[Snapshot]) -> Divergence | None:
    """2 つのスナップショット列の最初の不一致 (ターン・フィールド・RNG 指紋)。一致なら None。"""
    rng_snap = _first_rng_divergence(a, b)
    for i, (x, y) in enumerate(zip(a, b)):
        d = _diff(x, y, "")
        if d:
            return Divergence(i, x.get("turn"), d, _fp(x), _fp(y), rng_snap)
    if len(a) != len(b):
        i = min(len(a), len(b))
        last = i - 1
        return Divergence(
            i, (a[last] if last >= 0 else {}).get("turn"),
            f"スナップショット数が異なる: a={len(a)}, b={len(b)}",
            _fp(a[last] if last >= 0 else None), _fp(b[last] if last >= 0 else None), rng_snap,
        )
    return None


def first_divergence(a: list[Snapshot], b: list[Snapshot]) -> str | None:
    """`find_divergence` の文字列版。

    例: "snap[3] turn=3: .sides[1].team[0].hp (a=120, b=118) | rng a=(draws=14, ...) b=(...)"
    """
    d = find_divergence(a, b)
    return None if d is None else str(d)
