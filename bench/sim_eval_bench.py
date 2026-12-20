"""sim_eval のベンチ (PHASE4_5 §5.3)。release ビルドの fast_jpoke (`maturin develop --release`) で実行。

1. 1 戦 (policy=bot, depth 1, 6 体見せ合い・3 体選出): `sim_eval_many(threads=1)` の各戦の Rust 内時間 → 中央値 / p90。
2. 8 スレッドのスループット (同じジョブ)。
3. 181 候補 × 100 相手 + 現行 100 = 18,200 戦の 8 スレッド wall time (ジョブ構築 = PreparedTeam/BotPolicy 生成は別計上)。
4. jpoke (tests/search/ref_bot = bot の BotPolicyPlayer 縮約) の同じジョブの 1 戦時間 (サンプル) と判断トレースの一致。

`python -m bench.sim_eval_bench [--n 400] [--jpoke 20] [--full]`
"""
from __future__ import annotations

import argparse
import time

from bench.common import campaign_jobs, load_teams, med, pct, sample_jobs, to_fj_jobs


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--n", type=int, default=400, help="1 戦時間・スループットのジョブ数")
    ap.add_argument("--jpoke", type=int, default=20, help="jpoke で回すサンプル数 (0 で省略)")
    ap.add_argument("--full", action="store_true", help="18,200 戦も計測")
    ap.add_argument("--threads", type=int, default=8)
    a = ap.parse_args()
    import fast_jpoke as fj

    jobs = sample_jobs(a.n)
    fjj = to_fj_jobs(jobs)

    outs = fj.sim_eval_many(fjj, max_turns=100, threads=1)
    st = {}
    for o in outs:
        st[o.status] = st.get(o.status, 0) + 1
    secs = [o.seconds for o in outs if o.status == "ok"]
    turns = [o.turns for o in outs if o.status == "ok"]
    calls = [sum(o.top_calls) for o in outs if o.status == "ok"]
    print(f"[1] 1 戦 (1 スレッド, n={len(secs)}, status={st}): 中央値 {med(secs) * 1e3:.2f} ms, "
          f"p90 {pct(secs, 0.9) * 1e3:.2f} ms, 平均 {sum(secs) / len(secs) * 1e3:.2f} ms "
          f"(中央 {med(turns)} ターン, 判断 {med(calls)} 回/戦)")

    t = time.perf_counter()
    fj.sim_eval_many(fjj, max_turns=100, threads=1)
    w1 = time.perf_counter() - t
    t = time.perf_counter()
    fj.sim_eval_many(fjj, max_turns=100, threads=a.threads)
    wn = time.perf_counter() - t
    print(f"[2] スループット: 1 スレッド {len(fjj) / w1:.0f} 戦/s, {a.threads} スレッド {len(fjj) / wn:.0f} 戦/s "
          f"(x{w1 / wn:.1f})")

    if a.full:
        t = time.perf_counter()
        jobs_all = campaign_jobs(load_teams())
        fj_all = to_fj_jobs(jobs_all)
        tb = time.perf_counter() - t
        t = time.perf_counter()
        res = fj.sim_eval_many(fj_all, max_turns=100, threads=a.threads)
        tw = time.perf_counter() - t
        bad = sum(1 for o in res if o.status != "ok")
        print(f"[3] {len(jobs_all)} 戦 ({a.threads} スレッド): {tw:.1f} s (+ ジョブ構築 {tb:.1f} s), status≠ok {bad}")

    if a.jpoke:
        from tests.search.test_bot_parity import first_diff, run_fj, run_ref
        sample = jobs[:: max(1, len(jobs) // a.jpoke)][: a.jpoke]
        fj_out = run_fj(sample)
        js, fs, same = [], [], 0
        for j, f in zip(sample, fj_out):
            t = time.perf_counter()
            r = run_ref(j)
            js.append(time.perf_counter() - t)
            fs.append(f["seconds"])
            same += first_diff(r, f) is None
        print(f"[4] jpoke (n={len(js)}): 1 戦 中央値 {med(js) * 1e3:.0f} ms (fj 同ジョブ {med(fs) * 1e3:.2f} ms, "
              f"x{med(js) / med(fs):.0f})、判断トレース一致 {same}/{len(js)}")


if __name__ == "__main__":
    main()
