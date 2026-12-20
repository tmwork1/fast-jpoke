"""decision probe ベンチ用の局面 (jpoke で生成・計時)。PHASE4_5 §5.3。

現実的なチーム (bench/data/teams.json: incumbent/候補 vs 相手) で seed 固定の対戦を k ターン (0..8) 進めた盤面
(自分 = 合法手の先頭、相手 = 記録した乱数手。`tests/search/core_parity_gen.py` と同じ再現方式) で、
decision `_probe` 相当 (`ProbeLike`: open_sheet・Nested・minimax・configure_sim) を jpoke で実行し
depth 1 の scores と所要時間 (`battle.step()` = 観測構築 + 探索) を記録する。depth 2 (締切なし) の所要時間は
`--d2-every` ごとのサンプルのみ (jpoke は 1 局面数秒〜数十秒)。

出力 `bench/data/positions.json` (core_parity.json と同じ形 + `jpoke_secs`/`jpoke_d2_secs`)。
Rust 側 `cargo run --release -p fj-search --example bench_search -- probe` が読む。

`python -m bench.make_positions [--n 200] [--d2-every 5]`
"""
from __future__ import annotations

import argparse
import json
import random
import time

from bench.common import DATA, load_teams
from tests.search.core_parity_gen import CFGS, ProbeLike, RecordingRandomPlayer, _Done, _fmt

STATS = ("hp", "atk", "def", "spa", "spd", "spe")


def to_monspec(b: dict) -> dict:
    """bot の to_kwargs 形 → tests/diff の MonSpec (evs は 6 要素)。"""
    out = {k: v for k, v in b.items() if k != "evs"}
    out["evs"] = [int(b.get("evs", {}).get(s, 0)) for s in STATS]
    return out


def run_case(teams, me, turns, bseed, op_seed, depth):
    from jpoke import Battle

    from tests.diff.jpoke_runner import build_pokemon
    cfg = dict(CFGS["minimax"], depth=depth, kind="minimax")
    prober = ProbeLike("me", cfg)
    other = RecordingRandomPlayer("op", random.Random(op_seed))
    players = [None, None]
    players[me], players[1 - me] = prober, other
    for p, team in zip(players, teams):
        for spec in team:
            p.team.append(build_pokemon(spec))
    battle = Battle(*players, seed=bseed, n_selected=3, terastal=False, mega_evolution=True, open_sheet=True)
    battle.start()
    for _ in range(turns):
        if not battle.can_continue(100):
            return None
        battle.step()
    if not battle.can_continue(100):
        return None
    prober.passive = False
    t = time.perf_counter()
    try:
        battle.step()
    except _Done as d:
        return cfg, list(other.log), d.scores, time.perf_counter() - t
    return None


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--n", type=int, default=200)
    ap.add_argument("--d2-every", type=int, default=5)
    ap.add_argument("--seed", type=int, default=7)
    a = ap.parse_args()
    t = load_teams()
    mine = [t["incumbent"]] + t["candidates"]
    rng = random.Random(a.seed)
    cases = []
    while len(cases) < a.n:
        sel_me = rng.sample(range(6), 3)
        sel_op = rng.sample(range(6), 3)
        my_team = [to_monspec(m) for m in (mine[rng.randrange(len(mine))][i] for i in sel_me)]
        op_team = [to_monspec(m) for m in (t["opponents"][rng.randrange(100)][i] for i in sel_op)]
        me = rng.randrange(2)
        teams = [None, None]
        teams[me], teams[1 - me] = my_team, op_team
        turns = rng.randrange(0, 9)
        bseed, op_seed = rng.getrandbits(32), rng.getrandbits(32)
        try:
            r = run_case(teams, me, turns, bseed, op_seed, 1)
        except Exception as e:  # noqa: BLE001 - jpoke 側の例外局面は除外
            print(f"jpoke 例外 {type(e).__name__}: {e}")
            continue
        if r is None:
            continue
        cfg, script, scores, secs = r
        case = {"id": f"pos-{len(cases)}", "seed": bseed, "teams": teams, "me": me, "turns": turns,
                "op_script": script, "cfg": cfg, "scores": [[c.name, _fmt(v)] for c, v in scores.items()],
                "jpoke_secs": secs}
        if len(cases) % a.d2_every == 0:
            try:
                r2 = run_case(teams, me, turns, bseed, op_seed, 2)
                case["jpoke_d2_secs"] = r2[3] if r2 else None
            except Exception as e:  # noqa: BLE001
                print(f"jpoke depth2 例外 {type(e).__name__}: {e}")
        cases.append(case)
        print(f"{case['id']}: turns={turns} d1={secs * 1e3:.0f}ms d2={case.get('jpoke_d2_secs')}", flush=True)
    (DATA / "positions.json").write_text(json.dumps(cases, ensure_ascii=False, separators=(",", ":")),
                                         encoding="utf-8")
    print(f"positions.json: {len(cases)}")


if __name__ == "__main__":
    main()
