"""S5-BENCH のデータ生成 (PHASE4_5 §5.3)。

現実的なチャンピオンズのチーム:
- 自分 (incumbent): `--team` のチーム JSON (`{"pokemon": [{species, nature, ability, item, moves, evs}]}`)。
- 相手 100: `--usage` の使用率 JSON (`{"pokemon": [{name, rank, moves, abilities, natures, items, stat_points}]}`) の上位 60 種族から順位重み付きで 6 体、
  各個体は最頻の型 (技上位 4・特性・性格・道具・努力値。道具はチーム内で重複させない = アイテム条項)。
- 候補 180: incumbent の 1 枠を上位種族 (チーム外) の最頻型に差し替え (6 枠 × 30 種族)。+ incumbent = 181。

出力 (`bench/data/`, commit する。入力が無くても再計測できるように):
- `teams.json`: {"incumbent": [...], "candidates": [[...] × 180], "opponents": [[...] × 100]}。
  個体は `fj.check_team` に渡せる形 (name, nature, ability, item, moves, evs={stat: v})。

`python -m bench.make_data --usage USAGE.json --team TEAM.json`。fj.check_team で評価不能な型は除外する。
"""
from __future__ import annotations

import argparse
import json
import random
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "bench" / "data"
STAT_KEYS = {"H": "hp", "A": "atk", "B": "def", "C": "spa", "D": "spd", "S": "spe"}


def _evs(sp: str) -> dict[str, int]:
    out = {}
    for part in sp.split("-"):
        if part and part[0] in STAT_KEYS:
            out[STAT_KEYS[part[0]]] = int(part[1:])
    return out


def _top(d: dict[str, float], ok) -> list[str]:
    return [k for k, _ in sorted(d.items(), key=lambda kv: -kv[1]) if ok(k)]


def modal_build(p: dict, used_items: set[str], fj) -> dict | None:
    known = fj.data.is_known
    moves = _top(p.get("moves", {}), lambda m: known("move", m))[:4]
    abil = _top(p.get("abilities", {}), lambda a: known("ability", a))
    nat = _top(p.get("natures", {}), lambda n: known("nature", n))
    items = [i for i in _top(p.get("items", {}), lambda i: known("item", i)) if i not in used_items]
    sp = _top(p.get("stat_points", {}), lambda s: True)
    if not moves or not known("species", p["name"]):
        return None
    b = {"name": p["name"], "nature": nat[0] if nat else "まじめ", "ability": abil[0] if abil else "",
         "item": items[0] if items else "", "moves": moves, "evs": _evs(sp[0]) if sp else {}}
    if fj.check_team([b]):
        return None
    return b


def team_from(names: list[str], pdb: dict[str, dict], fj) -> list[dict] | None:
    used: set[str] = set()
    out = []
    for n in names:
        b = modal_build(pdb[n], used, fj)
        if b is None:
            return None
        if b["item"]:
            used.add(b["item"])
        out.append(b)
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--usage", type=Path, required=True, help="使用率 JSON")
    ap.add_argument("--team", type=Path, required=True, help="自チーム JSON")
    ap.add_argument("--seed", type=int, default=2026)
    a = ap.parse_args()
    import fast_jpoke as fj

    pdb_list = json.loads(a.usage.read_text(encoding="utf-8"))["pokemon"]
    pdb = {p["name"]: p for p in pdb_list}
    ranked = [p["name"] for p in sorted(pdb_list, key=lambda p: p["rank"])]
    team2 = json.loads(a.team.read_text(encoding="utf-8"))["pokemon"]
    incumbent = [{"name": m["species"], "nature": m.get("nature") or "まじめ", "ability": m.get("ability", ""),
                  "item": m.get("item", ""), "moves": list(m["moves"]), "evs": dict(m.get("evs") or {})}
                 for m in team2]
    assert not fj.check_team(incumbent), fj.check_team(incumbent)

    rng = random.Random(a.seed)
    pool = [n for n in ranked[:60] if modal_build(pdb[n], set(), fj) is not None]
    weights = [1.0 / (i + 5) for i in range(len(pool))]
    opponents: list[list[dict]] = []
    while len(opponents) < 100:
        names: list[str] = []
        while len(names) < 6:
            n = rng.choices(pool, weights)[0]
            if n not in names:
                names.append(n)
        t = team_from(names, pdb, fj)
        if t is not None:
            opponents.append(t)

    inc_names = {m["name"] for m in incumbent}
    swap_pool = [n for n in pool if n not in inc_names][:30]
    candidates = []
    for slot in range(6):
        for n in swap_pool:
            used = {m["item"] for i, m in enumerate(incumbent) if i != slot and m["item"]}
            b = modal_build(pdb[n], used, fj)
            if b is None:
                continue
            t = [dict(m) for m in incumbent]
            t[slot] = b
            candidates.append(t)
    candidates = candidates[:180]
    assert len(candidates) == 180, len(candidates)

    OUT.mkdir(parents=True, exist_ok=True)
    data = {"source": {"pdb": a.usage.name,
                       "season": pdb_list and json.loads(a.usage.read_text(
                           encoding="utf-8")).get("season_name"),
                       "incumbent": a.team.name, "seed": a.seed},
            "incumbent": incumbent, "candidates": candidates, "opponents": opponents}
    (OUT / "teams.json").write_text(json.dumps(data, ensure_ascii=False, separators=(",", ":")), encoding="utf-8")
    print(f"teams.json: candidates {len(candidates)}, opponents {len(opponents)}, pool {len(pool)}")


if __name__ == "__main__":
    main()
