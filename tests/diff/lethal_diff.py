"""致死率計算 (Phase 6) の jpoke vs fast_jpoke 差分。

1. シナリオ (scenario.py 形式) を両者で最後まで実行する (jpoke: `jpoke_runner.build_battle` + step ループ、
   fast_jpoke: `_native.run_lethal_scenario` が diff.rs と同じ手順で実行)。
2. その局面で致死率クエリ列 (攻撃側の技・連続技・技の列・急所・追加効果・max_attack・resume_from) を計算し、
   結果列 (各ヒットの HP 分布・ダメージ分布をフラグ込みで) と monitor (計算後の両者の HP・ランク・状態) を
   正規化文字列で比較する。

シナリオ: champions の実際の型 (`bench/data/teams.json` の相手 100 チーム、使用率最頻の型) を優先し、
`scenario_gen.random_scenario_champ` (champions 合法のランダム型) も使う。

CLI: `python -m tests.diff.lethal_diff N [START]` で N 件回して不一致を表示 (時間計測付き)。
"""
from __future__ import annotations

import json
import random
import sys
import time
from functools import lru_cache
from pathlib import Path
from typing import Any

from .scenario import normalize_scenario, to_json

ROOT = Path(__file__).resolve().parents[2]
TEAMS = ROOT / "bench" / "data" / "teams.json"
STATS6 = ("hp", "atk", "def", "spa", "spd", "spe")
STATS5 = ("atk", "def", "spa", "spd", "spe")
# ターン終了時の致死率ハンドラ (揮発状態・状態異常・場) を作る変化技。
SETUP_MOVES = ("ねをはる", "のろい", "アクアリング", "やどりぎのタネ", "どくどく", "おにび", "どくのこな",
               "すなあらし", "にほんばれ", "あまごい", "ゆきげしき", "グラスフィールド", "かいふくふうじ",
               "たくわえる", "つるぎのまい", "ちょうはつ")


@lru_cache(maxsize=None)
def _champ_teams() -> list[list[dict[str, Any]]]:
    d = json.loads(TEAMS.read_text(encoding="utf-8"))
    out = []
    for team in [d["incumbent"], *d["opponents"]]:
        mons = []
        for m in team:
            spec = {k: m[k] for k in ("name", "nature", "ability", "item", "moves") if m.get(k)}
            evs = m.get("evs") or {}
            spec["evs"] = [int(evs.get(s, 0)) for s in STATS6]
            mons.append(spec)
        out.append(mons)
    return out


def champ_set_scenario(seed: int) -> dict[str, Any]:
    """bench の champions チーム 2 つ (6 体見せ合い 3 体選出) + ランダム指示、0〜8 ターンで止める。"""
    from .scenario_gen import random_commands
    rng = random.Random(seed ^ 0x1E7A1)
    teams = rng.sample(_champ_teams(), 2)
    teams = [rng.sample(t, len(t)) for t in teams]
    max_turns = rng.randint(0, 8)
    cmds = []
    for _ in teams:
        seq = random_commands(rng, 4, 3, max_turns * 2 + 2, switch_rate=0.15)
        cmds.append([("TERASTAL_" + c[5:]) if c.startswith("MOVE_") and rng.random() < 0.08 else c for c in seq])
    return {"name": f"lethal-champ-{seed}", "seed": rng.getrandbits(32), "teams": teams, "commands": cmds,
            "max_turns": max_turns, "options": {"n_selected": 3, "terastal": True}, "strict": False}


def random_champ_scenario(seed: int) -> dict[str, Any]:
    from .scenario_gen import random_scenario_champ
    rng = random.Random(seed ^ 0x51EE7)
    return random_scenario_champ(seed, max_turns=rng.randint(0, 8))


@lru_cache(maxsize=None)
def _lethal_pools() -> tuple[tuple[str, ...], ...]:
    """致死率ハンドラを持つ技・特性・道具と、全種族 (メガ除く)。"""
    from jpoke.data import ABILITIES, ITEMS, MOVES, POKEDEX
    moves = tuple(sorted(k for k, d in MOVES.items() if d.lethal_handlers))
    abilities = tuple(sorted(k for k, d in ABILITIES.items() if d.lethal_handlers))
    items = tuple(sorted(k for k, d in ITEMS.items() if d.lethal_handlers))
    species = tuple(sorted(k for k, d in POKEDEX.items() if "メガ" not in k and d.base))
    return moves, abilities, items, species


def wide_scenario(seed: int) -> dict[str, Any]:
    """全種族から、致死率ハンドラを持つ技・特性・道具を多めに混ぜた 3 対 3 (champions 外の効果も網羅する)。"""
    from jpoke.data import ABILITIES, MOVES, POKEDEX, TYPES

    from .scenario_gen import random_commands
    moves, abilities, items, species = _lethal_pools()
    rng = random.Random(seed ^ 0x3A11)
    all_moves = sorted(k for k, d in MOVES.items() if d.exist and d.category != "status")
    teams = []
    for _ in range(2):
        team = []
        for name in rng.sample(species, 3):
            d = POKEDEX[name]
            mv = rng.sample(moves, 2) + [rng.choice(SETUP_MOVES), rng.choice(all_moves)]
            team.append({
                "name": name,
                "moves": mv,
                "ability": rng.choice(abilities) if rng.random() < 0.5 else rng.choice(sorted(a for a in d.abilities if a in ABILITIES and a) or abilities),
                "item": rng.choice(items) if rng.random() < 0.7 else "",
                "evs": [rng.choice([0, 32]) for _ in range(6)],
                "tera_type": rng.choice([t for t in TYPES if t]),
            })
        teams.append(team)
    max_turns = rng.randint(0, 6)
    cmds = []
    for _ in teams:
        seq = random_commands(rng, 4, 3, max_turns * 2 + 2, switch_rate=0.1)
        cmds.append([("TERASTAL_" + c[5:]) if c.startswith("MOVE_") and rng.random() < 0.2 else c for c in seq])
    return {"name": f"lethal-wide-{seed}", "seed": rng.getrandbits(32), "teams": teams, "commands": cmds,
            "max_turns": max_turns, "options": {"n_selected": 3, "terastal": True}, "strict": False}


def make_queries(battle, seed: int) -> list[dict[str, Any]]:
    """jpoke の局面から致死率クエリ列を作る (両席の場のポケモンが生存しているときのみ)。"""
    from jpoke.data import MOVES
    rng = random.Random(seed ^ 0x9E7)
    qs: list[dict[str, Any]] = []
    actives = battle.actives
    if len(actives) != 2 or any(m is None or m.hp <= 0 for m in actives):
        return qs
    for seat in (0, 1):
        names = [m.name for m in actives[seat].moves]
        for name in names:
            d = MOVES[name]
            n = 1
            if d.multi_hit is not None:
                n = rng.randint(d.multi_hit["min"], d.multi_hit["max"])
            qs.append({"seat": seat, "moves": [[name, n]], "critical": rng.random() < 0.2,
                       "secondary": rng.random() < 0.5, "max_attack": rng.choice([1, 2, 3, 10])})
        if len(names) >= 2:
            qs.append({"seat": seat, "moves": [[x, 1] for x in rng.sample(names, 2)], "critical": False,
                       "secondary": True, "max_attack": 4})
            qs.append({"seat": seat, "moves": [[names[0], 1]], "critical": False, "secondary": True,
                       "max_attack": 1})
            qs.append({"seat": seat, "moves": [[names[-1], 1]], "critical": False, "secondary": True,
                       "max_attack": 2, "resume": len(qs) - 1})
    return qs


def _canon_dist(d) -> str:
    items = sorted(d.items(), key=lambda kv: (kv[0].value, kv[0].ability_enabled, kv[0].item_enabled))
    return ",".join(f"{s.value}{'T' if s.ability_enabled else 'F'}{'T' if s.item_enabled else 'F'}*{f}"
                    for s, f in items)


def canon(results) -> str:
    return ";".join(f"{r.attack_count}.{r.hit_count}[{_canon_dist(r.hp_dist)}][{_canon_dist(r.damage_dist)}]"
                    for r in results)


def _canon_mon(m) -> str:
    boosts = ",".join(f"{s}{m.boosts[s]}" for s in STATS5 if m.boosts[s])
    return f"hp{m.hp} b[{boosts}] a[{m.ailment.name}] v[{','.join(m.volatiles)}] i[{m.item.name}]"


def run_jpoke(scenario: dict[str, Any], seed: int) -> tuple[list[dict], list[dict | None], float]:
    """(クエリ列, 結果列, lethal 計算時間 s)。"""
    from jpoke import Move
    from jpoke.core.lethal import LethalMonitor

    from .jpoke_runner import build_battle
    scenario = normalize_scenario(scenario)
    battle = build_battle(scenario, strict=False)
    battle.start()
    while battle.can_continue(scenario["max_turns"]):
        battle.step()
    qs = make_queries(battle, seed)
    out: list[dict | None] = []
    last: list[Any] = []
    elapsed = 0.0
    for q in qs:
        mon = LethalMonitor()
        attacker = battle.actives[q["seat"]]
        resume = last[q["resume"]] if "resume" in q else None
        t0 = time.perf_counter()
        res = battle.calc_lethal(attacker, [(Move(m), n) for m, n in q["moves"]], critical=q["critical"],
                                 move_secondary=q["secondary"], max_attack=q["max_attack"],
                                 resume_from=resume, monitor=mon)
        elapsed += time.perf_counter() - t0
        out.append({"results": canon(res),
                    "monitor": f"A:{_canon_mon(mon.attacker)} D:{_canon_mon(mon.defender)}"})
        last.append(res[-1] if res else None)
    return qs, out, elapsed


def run_fj(scenario: dict[str, Any], queries: list[dict]) -> tuple[list[dict | None], float]:
    from fast_jpoke import _native
    t0 = time.perf_counter()
    out = json.loads(_native.run_lethal_scenario(to_json(normalize_scenario(scenario)), json.dumps(queries)))
    return out, time.perf_counter() - t0


def compare(scenario: dict[str, Any], seed: int) -> tuple[int, list[str], float, float]:
    """(クエリ数, 不一致メッセージ, jpoke lethal 時間, fj 全体時間 (シナリオ実行込み))。"""
    qs, a, ta = run_jpoke(scenario, seed)
    b, tb = run_fj(scenario, qs)
    msgs = []
    for i, (q, x, y) in enumerate(zip(qs, a, b)):
        if x != y:
            msgs.append(f"{scenario.get('name')} q{i} {q}:\n  jpoke={x}\n  fj   ={y}")
    if len(a) != len(b):
        msgs.append(f"{scenario.get('name')}: クエリ数 {len(a)} != {len(b)}")
    return len(qs), msgs, ta, tb


def main(argv: list[str]) -> int:
    n = int(argv[0]) if argv else 20
    start = int(argv[1]) if len(argv) > 1 else 0
    total_q, bad, ta, tb = 0, 0, 0.0, 0.0
    for seed in range(start, start + n):
        for sc in (champ_set_scenario(seed), random_champ_scenario(seed), wide_scenario(seed)):
            try:
                nq, msgs, a, b = compare(sc, seed)
            except NotImplementedError as e:  # 未移植ハンドラ到達 (fj) は対象外
                print(f"skip {sc['name']}: {e}")
                continue
            total_q += nq
            ta += a
            tb += b
            for m in msgs:
                bad += 1
                print(m[:2000])
    print(f"queries={total_q} mismatches={bad} jpoke_lethal={ta:.2f}s fj_total={tb:.2f}s")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
