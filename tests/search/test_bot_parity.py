"""BotPolicy (sim_eval) の jpoke とのパリティ (PHASE4_5 §4.4 A)。

`ref_bot.play_ref` (jpoke 上の bot 方策の縮約コピー) と `fast_jpoke.sim_eval_many(trace=True)` で同じ対戦を
1 戦丸ごと回し、毎判断の (turn, seat, scores, cmd) トレース (scores は順序・ビット一致)、勝敗、ターン数、
top/blind_calls を比較する。fj 側で未移植ハンドラに到達した対戦 (status="unsupported") は別計上して除く。

チームは `tests.diff.scenario_gen.random_mon` (supported の技・特性・道具) で 6 体、選出は 3 体。
信念 (`by`) は相手の本当の型か、同種族の別の乱数型 (fill_from_belief の差し替え経路を通すため) を混ぜる。

- `test_bot_parity_quick`: 2 戦 (通常実行)。
- `test_bot_parity_300`: 300 戦 (slow)。`python -m tests.search.test_bot_parity N` でも実行可。
"""
from __future__ import annotations

import math
import random
import sys
from typing import Any

import pytest

from tests.diff.scenario_gen import load_supported, random_mon

MAX_TURNS = 100


def _evs_dict(spec: dict[str, Any]) -> dict[str, Any]:
    """random_mon の evs (6 要素) を bot の to_kwargs 形 ({stat: v}, 非 0 のみ) に。"""
    out = {k: v for k, v in spec.items() if k != "evs"}
    evs = spec.get("evs")
    if evs:
        d = {s: v for s, v in zip(("hp", "atk", "def", "spa", "spd", "spe"), evs) if v}
        if d:
            out["evs"] = d
    return out


def _belief(rng: random.Random, team: list[dict], sup) -> list[dict]:
    """相手チームの信念: 半々で本当の型 / 同種族の別の乱数型。"""
    out = []
    for m in team:
        if rng.random() < 0.5:
            out.append(m)
        else:
            alt = _evs_dict(random_mon(rng, {**sup, "species": [m["name"]]}))
            out.append(alt)
    return out


def make_jobs(n: int, seed: int = 0) -> list[dict]:
    """n 戦ぶんのジョブ (席順)。決定的。"""
    from tests.search.ref_bot import build_by
    sup = load_supported()
    rng = random.Random(seed)
    jobs = []
    for k in range(n):
        teams = [[_evs_dict(random_mon(rng, sup)) for _ in range(6)] for _ in range(2)]
        sels = [rng.sample(range(6), 3) for _ in range(2)]
        bys = [build_by(_belief(rng, teams[1 - s], sup)) for s in range(2)]
        kinds = ["minimax" if rng.random() < 0.1 else "bot" for _ in range(2)]
        jobs.append({"team": teams, "sel": sels, "by": bys, "kind": kinds,
                     "seed": rng.randrange(1 << 31), "max_turns": MAX_TURNS, "id": k})
    return jobs


def run_ref(job: dict) -> dict:
    from tests.search.ref_bot import play_ref
    return play_ref(job["team"][0], job["team"][1], job["sel"][0], job["sel"][1],
                    job["by"][0], job["by"][1], job["seed"],
                    kind0=job["kind"][0], kind1=job["kind"][1], max_turns=job["max_turns"])


def run_fj(jobs: list[dict]) -> list[dict]:
    """fast_jpoke.sim_eval_many(trace=True) (PHASE4_5 §3.2)。"""
    import fast_jpoke as fj
    from tests.search.ref_bot import ABILITY_IMMUNE, MEGA_BONUS, SWITCH_OHKO_PENALTY
    params = fj.BotParams(switch_ohko_penalty=SWITCH_OHKO_PENALTY, mega_bonus=MEGA_BONUS,
                          ability_immune=ABILITY_IMMUNE)
    fj_jobs = []
    for j in jobs:
        teams = [fj.PreparedTeam(t) for t in j["team"]]
        pols = [fj.BotPolicy(j["team"][s], j["by"][s], params, None, j["kind"][s]) for s in range(2)]
        fj_jobs.append((teams[0], teams[1], j["sel"][0], j["sel"][1], pols[0], pols[1], j["seed"]))
    outs = fj.sim_eval_many(fj_jobs, max_turns=jobs[0]["max_turns"] if jobs else MAX_TURNS, trace=True)
    res = []
    for o in outs:
        res.append({
            "status": o.status, "message": o.message, "winner": o.winner, "turns": o.turns,
            "top_calls": tuple(o.top_calls), "blind_calls": tuple(o.blind_calls),
            "seconds": o.seconds,
            "trace": [(t, s, list(sc.items()), c) for t, s, sc, c in o.trace],
        })
    return res


def _same_float(a: float, b: float) -> bool:
    return (math.isnan(a) and math.isnan(b)) or (a == b and math.copysign(1, a) == math.copysign(1, b))


def first_diff(ref: dict, fj: dict) -> str | None:
    """最初に食い違った判断 (None = 一致)。"""
    for i, (r, f) in enumerate(zip(ref["trace"], fj["trace"])):
        rt, rs, rsc, rc = r
        ft, fs, fsc, fc = f
        same_sc = len(rsc) == len(fsc) and all(
            ka == kb and _same_float(va, vb) for (ka, va), (kb, vb) in zip(rsc, fsc))
        if (rt, rs, rc) != (ft, fs, fc) or not same_sc:
            return f"判断 #{i}: jpoke={r} fj={f}"
    if len(ref["trace"]) != len(fj["trace"]):
        return f"判断数: jpoke={len(ref['trace'])} fj={len(fj['trace'])}"
    def norm(v):
        return tuple(v) if isinstance(v, (list, tuple)) else v

    for k in ("winner", "turns", "top_calls", "blind_calls"):
        if norm(ref[k]) != norm(fj[k]):
            return f"{k}: jpoke={ref[k]} fj={fj[k]}"
    return None


def compare(jobs: list[dict], fj_outs: list[dict]) -> tuple[int, int, list[str]]:
    """(一致数, unsupported 数, 不一致メッセージ)。"""
    ok, unsupported, bad = 0, 0, []
    for job, f in zip(jobs, fj_outs):
        if f["status"] == "unsupported":
            unsupported += 1
            continue
        if f["status"] != "ok":
            bad.append(f"job {job['id']} seed={job['seed']}: fj status={f['status']} {f.get('message')}")
            continue
        d = first_diff(run_ref(job), f)
        if d is None:
            ok += 1
        else:
            bad.append(f"job {job['id']} seed={job['seed']}: {d}")
    return ok, unsupported, bad


@pytest.fixture(scope="module")
def fj_sim():
    try:
        import fast_jpoke as fj
        run_fj(make_jobs(1, seed=12345))
    except BaseException as e:   # noqa: BLE001 - 未ビルド / S5-PY 未実装 (PanicException) は skip
        if isinstance(e, KeyboardInterrupt):
            raise
        pytest.skip(f"fast_jpoke.sim_eval_many が使えない: {e!r}"[:200])
    return fj


def _check(n: int, seed: int) -> None:
    jobs = make_jobs(n, seed)
    ok, uns, bad = compare(jobs, run_fj(jobs))
    assert not bad, f"{len(bad)} 件不一致 (一致 {ok}, unsupported {uns}):\n" + "\n".join(bad[:5])
    assert uns <= max(1, n // 100), f"unsupported {uns}/{n}"


def test_bot_parity_quick(fj_sim):
    _check(2, seed=1)


@pytest.mark.slow
def test_bot_parity_300(fj_sim):
    _check(300, seed=2026)


if __name__ == "__main__":
    n = int(sys.argv[1]) if len(sys.argv) > 1 else 300
    jobs = make_jobs(n, 2026)
    ok, uns, bad = compare(jobs, run_fj(jobs))
    print(f"一致 {ok} / unsupported {uns} / 不一致 {len(bad)}")
    for b in bad[:10]:
        print(b)
