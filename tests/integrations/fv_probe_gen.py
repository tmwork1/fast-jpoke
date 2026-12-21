"""T7: FV_W > 0 の bot jpoke 経路 (`decision._probe` / `choose_action`) の結果を固定データにする。

`fv_states.RUNS` の (局面, 深さ, TUNABLE) ごとに、bot の decision モジュールの TUNABLE を一時的に書き換え
(`ENGINE = "jpoke"` で jpoke 経路に固定)、`_probe(max_depth, time_limit=inf)` の scores・`fv_out`・交代リスクと
`choose_action` の手 (同点の決め手 `fv_tiebreak` 込み) を記録する。bot のファイルは書き換えない。

生成: `python -m tests.integrations.fv_probe_gen [OUT.json]` (既定 tests/integrations/data/fv_probe.json)。
"""
from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import Any

from tests.integrations.fv_states import BASE_PARAMS, RUNS, STATES, build

OUT = Path(__file__).resolve().parent / "data" / "fv_probe.json"
INF = float("inf")


def bot_modules():
    sys.dont_write_bytecode = True
    from fast_jpoke.integrations.poke_champ_bot import _bot
    if not _bot.ensure_importable():
        raise RuntimeError("poke-champ-bot が見つからない")
    from poke_champ_bot import battle_state, decision
    return battle_state, decision


def run_bot(dec, bs, name: str, depth: int, params: dict[str, float]) -> dict[str, Any]:
    p = {**BASE_PARAMS, **params}
    keys = [*p, "ENGINE"]
    saved = {k: getattr(dec, k) for k in keys}
    try:
        for k, v in p.items():
            setattr(dec, k, v)
        dec.ENGINE = "jpoke"
        st, team, builds = build(STATES[name], bs)
        risks: dict[int, float] = {}
        fv: dict[str, float] = {}
        scores = dec._probe(st, team, builds, lead=None, max_depth=depth, time_limit=INF, growth=None,
                            risks_out=risks, fv_out=fv)
        act = dec.choose_action(st, team, builds, max_depth=depth, time_limit=INF)
    finally:
        for k, v in saved.items():
            setattr(dec, k, v)
    return {
        "state": name, "depth": depth, "params": p,
        "scores": [[c.name, repr(float(v))] for c, v in scores.items()],
        "fv_delta": {k: repr(float(v)) for k, v in fv.items()},
        "risks": {str(k): repr(float(v)) for k, v in risks.items()},
        "action": [act.kind, act.index, bool(act.mega), repr(float(act.score))],
    }


def generate() -> list[dict[str, Any]]:
    bs, dec = bot_modules()
    out = []
    for i, (name, depth, params) in enumerate(RUNS):
        r = run_bot(dec, bs, name, depth, params)
        r["id"] = f"{i}-{name}-d{depth}"
        out.append(r)
        print(r["id"], len(r["scores"]), "fv:", len(r["fv_delta"]), file=sys.stderr)
    return out


if __name__ == "__main__":
    path = Path(sys.argv[1]) if len(sys.argv) > 1 else OUT
    cases = generate()
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("[\n" + ",\n".join(json.dumps(c, ensure_ascii=False) for c in cases) + "\n]\n")
    print(f"{len(cases)} cases -> {path}")
