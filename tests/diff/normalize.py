"""差分テスト用の正規化状態と比較ヘルパー。

Snapshot (JSON 化可能な dict):
    {
      "turn": int,
      "winner": int | None,
      "sides": [SideState, SideState],
      "field": {"weather": [name, count] | None, "terrain": [name, count] | None,
                "global": {name: count}},
      "logs": [str, ...],     # 前回スナップショット以降に追加されたイベントログ
    }
SideState: {"active": int | None, "fields": {name: count}, "team": [MonState, ...]}
MonState: {"species", "hp", "max_hp", "ailment": [name, count] | None,
           "ranks": {stat: n} (0 は省略), "volatiles": {name: count},
           "ability", "item", "tera": bool}

fast_jpoke 側も同じ形を出力し、`first_divergence` で比較する。
"""
from __future__ import annotations

import json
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
        "ailment": [ailment.name, ailment.count] if ailment.name else None,
        "ranks": {k: v for k, v in mon.boosts.items() if v},
        "volatiles": {name: v.count for name, v in sorted(mon.volatiles.items())},
        "ability": mon.ability.name,
        "item": mon.item.name,
        "tera": mon.is_terastallized,
    }


def _active_fields(manager) -> dict[str, int]:
    return {f.name: f.count for f in manager.fields.values() if f.is_active}


def _exclusive(field) -> list[Any] | None:
    return [field.name, field.count] if field.is_active else None


def snapshot_from_jpoke(battle, log_start: int = 0) -> Snapshot:
    """jpoke の Battle から正規化状態を作る。`log_start` 以降のイベントログを含める。"""
    sides = []
    for i, state in enumerate(battle.states):
        sides.append({
            "active": state.active_index,
            "fields": _active_fields(battle.side_managers[i]),
            "team": [_mon_state(m) for m in state.team],
        })
    return {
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


def first_divergence(a: list[Snapshot], b: list[Snapshot]) -> str | None:
    """2 つのスナップショット列の最初の不一致を報告する。一致なら None。

    返り値の例: "snap[3] turn=3: .sides[1].team[0].hp (a=120, b=118)"
    """
    for i, (x, y) in enumerate(zip(a, b)):
        d = _diff(x, y, "")
        if d:
            return f"snap[{i}] turn={x.get('turn')}: {d}"
    if len(a) != len(b):
        return f"スナップショット数が異なる: a={len(a)}, b={len(b)}"
    return None
