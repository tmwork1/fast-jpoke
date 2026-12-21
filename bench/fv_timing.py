"""T7: Φ (FV_W > 0) を入れた fast_jpoke の判断時間 (bot 設計書 §3.4 の確認)。

局面は scripts/ab_engine.py と同じ (bot の対戦ログの各ターン + bench/data/teams.json の生成局面)。
`integrations.poke_champ_bot.decision.choose_action` (bot の後処理・fv_tiebreak 込み) を本番相当の設定
(max_depth = 2 / 3、time_limit = 1.5 s、growth = DEFAULT_GROWTH、逐次) で 1 局面 1 回ずつ測り、
FV_W = 0 (現行)・obs (OBS_* だけ)・c-fv1 (OBS_FULL_LINEUP=1, OBS_KEEP_STATS=1, FV_W=1) を比べる。

    PYTHONPATH=python .venv/Scripts/python.exe -B bench/fv_timing.py [--recorded N] [--generated N] [--depths 2,3]

bot は読み取り専用 (TUNABLE はプロセス内で書き換えるだけ)。
"""
from __future__ import annotations

import argparse
import statistics
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
sys.dont_write_bytecode = True

from scripts.ab_engine import (  # noqa: E402
    bot_imports, bot_root, generated_positions, load_team, pct, recorded_positions,
)

CONFIGS = {
    "base": {"FV_W": 0.0, "OBS_FULL_LINEUP": 0.0, "OBS_KEEP_STATS": 0.0},
    "obs": {"FV_W": 0.0, "OBS_FULL_LINEUP": 1.0, "OBS_KEEP_STATS": 1.0},
    "c-fv1": {"FV_W": 1.0, "OBS_FULL_LINEUP": 1.0, "OBS_KEEP_STATS": 1.0},
}


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--recorded", type=int, default=None)
    ap.add_argument("--generated", type=int, default=200)
    ap.add_argument("--depths", default="2,3")
    ap.add_argument("--time-limit", type=float, default=1.5)
    ap.add_argument("--configs", default=",".join(CONFIGS))
    a = ap.parse_args()

    bs, dec, offline_eval, paths, Meta = bot_imports()
    from jpoke.data.move import MOVES

    from fast_jpoke.integrations.poke_champ_bot import decision as fd
    meta = Meta.load()
    team = load_team(bot_root() / "config" / "teams" / "team2.json", bs)
    pos = recorded_positions(a.recorded, meta, team, bs, offline_eval, paths) + generated_positions(
        a.generated, 7, meta, bs)
    print(f"局面 {len(pos)} (time_limit={a.time_limit}s, growth={dec.DEFAULT_GROWTH}, 逐次)")
    print("| depth | 設定 | n | 平均 s | p50 s | p95 s | 最大 s | 5 s 超 | 到達深さ (1/2/3) | 補助技を選んだ数 |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for depth in [int(x) for x in a.depths.split(",")]:
        for name in a.configs.split(","):
            params = CONFIGS[name]
            saved = {k: getattr(dec, k) for k in params}
            for k, v in params.items():
                setattr(dec, k, v)
            ts, reach, n_status = [], {1: 0, 2: 0, 3: 0}, 0
            try:
                for p in pos:
                    st = p["state"]
                    if st.own.mons[st.own.active].fainted:
                        continue
                    try:
                        t0 = time.perf_counter()
                        act = fd.choose_action(st, p["team"], p["builds"], max_depth=depth,
                                               time_limit=a.time_limit)
                        dt = time.perf_counter() - t0
                        res = fd.probe_result(st, p["team"], p["builds"], lead=None, max_depth=depth,
                                              time_limit=a.time_limit, growth=None)
                    except Exception:   # noqa: BLE001 - 探索できない局面 (両設定で同じ) は除く
                        continue
                    ts.append(dt)
                    reach[res.depth] = reach.get(res.depth, 0) + 1
                    mv = p["team"][st.own.active].moves
                    if act.kind == "move" and act.index < len(mv):
                        md = MOVES.get(mv[act.index])
                        if md is not None and (md.category == "status" or not md.power):
                            n_status += 1
            finally:
                for k, v in saved.items():
                    setattr(dec, k, v)
            print(f"| {depth} | {name} | {len(ts)} | {statistics.mean(ts):.3f} | {pct(ts, 0.5):.3f} | "
                  f"{pct(ts, 0.95):.3f} | {max(ts):.3f} | {sum(t > 5 for t in ts)} | "
                  f"{reach.get(1, 0)}/{reach.get(2, 0)}/{reach.get(3, 0)} | {n_status} |", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
