"""致死率計算 (Phase 6) の jpoke vs fast_jpoke 速度比較。

champions の型 (bench/data/teams.json) どうしの初期局面で、攻撃側の各技について
`calc_lethal(max_attack=3)` を計算する時間を比べる (fast_jpoke は PyO3 経由の呼び出し込み)。

    PYTHONPATH=<wheel 展開先> python -m bench.bench_lethal [N_PAIRS]
"""
from __future__ import annotations

import contextlib
import io
import random
import sys
import time

from tests.diff.lethal_diff import _champ_teams


def pairs(n: int):
    rng = random.Random(7)
    mons = [m for t in _champ_teams() for m in t]
    return [tuple(rng.sample(mons, 2)) for _ in range(n)]


def bench_jpoke(ps) -> tuple[float, int]:
    from jpoke import Move

    from tests.diff.jpoke_runner import build_battle
    from tests.diff.scenario import normalize_scenario
    total, q = 0.0, 0
    for a, d in ps:
        sc = normalize_scenario({"seed": 1, "teams": [[a], [d]], "commands": [[], []], "max_turns": 0,
                                 "options": {"n_selected": 1}, "strict": False})
        with contextlib.redirect_stdout(io.StringIO()):
            b = build_battle(sc, strict=False)
            b.start()
        atk = b.actives[0]
        for m in atk.moves:
            if m.data.category == "status":
                continue
            t0 = time.perf_counter()
            b.calc_lethal(atk, [Move(m.name)], max_attack=3)
            total += time.perf_counter() - t0
            q += 1
    return total, q


def bench_fj(ps) -> tuple[float, int]:
    from fast_jpoke import _native as n
    from jpoke.data import MOVES
    total, q = 0.0, 0
    for a, d in ps:
        b = n.Battle([a], [d], seed=1, n_selected=1)
        b.start(([0], [0]))
        for m in a["moves"]:
            if MOVES[m].category == "status":
                continue
            t0 = time.perf_counter()
            n.calc_lethal(b, 0, m, max_attack=3)
            total += time.perf_counter() - t0
            q += 1
    return total, q


def main(argv: list[str]) -> int:
    ps = pairs(int(argv[0]) if argv else 200)
    tj, qj = bench_jpoke(ps)
    tf, qf = bench_fj(ps)
    print(f"jpoke: {qj} queries {tj:.3f}s ({tj / qj * 1e3:.3f} ms/query)")
    print(f"fj   : {qf} queries {tf:.3f}s ({tf / qf * 1e3:.3f} ms/query)  speedup x{tj / qj / (tf / qf):.1f}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
