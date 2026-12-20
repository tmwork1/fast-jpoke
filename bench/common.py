"""S5-BENCH 共通: teams.json の読み込みと sim_eval ジョブ生成 (tests/search/test_bot_parity と同じジョブ形)。"""
from __future__ import annotations

import json
import random
import statistics
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "bench" / "data"
MAX_TURNS = 100


def load_teams() -> dict:
    return json.loads((DATA / "teams.json").read_text(encoding="utf-8"))


def build_by(belief: list[dict], mega_stones: dict[str, dict[str, str]]) -> dict[str, dict]:
    """bot party/sim_eval.py:389-393 (= tests/search/ref_bot.build_by。jpoke を import しない版)。"""
    by: dict[str, dict] = {}
    for b in belief:
        by[b["name"]] = b
        if b.get("item"):
            by.setdefault(mega_stones.get(b["item"], {}).get(b["name"], b["name"]), b)
    return by


def make_job(me: list[dict], opp: list[dict], k: int, rng: random.Random, ms: dict) -> dict:
    """1 戦: 自分 = me (席 k%2)、選出は各 3 体 (乱数)、信念は相手の型 (相手は最頻型なので推定型 = 本当の型)。"""
    teams = [me, opp] if k % 2 == 0 else [opp, me]
    sels = [rng.sample(range(6), 3) for _ in range(2)]
    bys = [build_by(teams[1 - s], ms) for s in range(2)]
    return {"team": teams, "sel": sels, "by": bys, "kind": ["bot", "bot"],
            "seed": rng.randrange(1 << 31), "max_turns": MAX_TURNS, "id": k}


def campaign_jobs(teams: dict, n_candidates: int = 181, n_opp: int = 100, seed: int = 0) -> list[dict]:
    """pipeline 1 回分: (incumbent + 候補 180) × 相手 100 + 現行 100 (incumbent の再評価) = 18,200 戦。"""
    import fast_jpoke as fj
    ms = fj.data.mega_stones()
    rng = random.Random(seed)
    cands = [teams["incumbent"]] + teams["candidates"]
    jobs = []
    for c in cands[:n_candidates]:
        for o in teams["opponents"][:n_opp]:
            jobs.append(make_job(c, o, len(jobs), rng, ms))
    for o in teams["opponents"][:n_opp]:
        jobs.append(make_job(teams["incumbent"], o, len(jobs), rng, ms))
    return jobs


def to_fj_jobs(jobs: list[dict]):
    """ジョブ dict → `fast_jpoke.sim_eval_many` の引数 (PreparedTeam / BotPolicy はチームごとにキャッシュ)。"""
    import fast_jpoke as fj
    from tests.search.ref_bot import ABILITY_IMMUNE, MEGA_BONUS, SWITCH_OHKO_PENALTY
    params = fj.BotParams(switch_ohko_penalty=SWITCH_OHKO_PENALTY, mega_bonus=MEGA_BONUS,
                          ability_immune=ABILITY_IMMUNE)
    prepared: dict[str, object] = {}

    def prep(t):
        key = json.dumps(t, ensure_ascii=False, sort_keys=True)
        if key not in prepared:
            prepared[key] = fj.PreparedTeam(t)
        return prepared[key]

    out = []
    for j in jobs:
        pols = [fj.BotPolicy(j["team"][s], j["by"][s], params, None, j["kind"][s]) for s in range(2)]
        out.append((prep(j["team"][0]), prep(j["team"][1]), j["sel"][0], j["sel"][1], pols[0], pols[1], j["seed"]))
    return out


def pct(xs: list[float], q: float) -> float:
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(len(xs) * q))]


def med(xs: list[float]) -> float:
    return statistics.median(xs)


def sample_jobs(n: int) -> list[dict]:
    """campaign_jobs から等間隔に n 件 (Rust ベンチ・Python ベンチ共通のサンプル)。"""
    jobs_all = campaign_jobs(load_teams())
    step = max(1, len(jobs_all) // n)
    return jobs_all[::step][:n]


def export_jobs(n: int = 400) -> None:
    """Rust ベンチ (`cargo run --release -p fj-search --example bench_search -- sim`) 用の JSON。
    by は挿入順を保つため [[名前, 型], ...] の列にする。"""
    jobs = sample_jobs(n)
    out = [{"team": j["team"], "sel": j["sel"], "by": [list(b.items()) for b in j["by"]],
            "seed": j["seed"], "max_turns": j["max_turns"]} for j in jobs]
    (DATA / "sim_jobs.json").write_text(json.dumps(out, ensure_ascii=False, separators=(",", ":")),
                                        encoding="utf-8")
    print(f"sim_jobs.json: {len(out)} jobs")


if __name__ == "__main__":
    export_jobs()
