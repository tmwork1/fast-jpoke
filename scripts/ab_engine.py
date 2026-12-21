"""A/B: poke-champ-bot の jpoke バックエンドと fast_jpoke バックエンドを同じ入力で比べる (PHASE4_5 §4.4 B)。

bot (`../poke-champ-bot/src`) は読み取り専用で import する (バイトコードも書かない)。bot のファイル・DB には書き込まない。

1. decision: 記録局面 (bot の対戦ログ `logs/records/battles/**` → `offline_eval.turn_inputs`) と生成局面 (bench/data/teams.json の
   チームで HP・状態異常・ランク・判明情報・メガ・場をランダムに) について、bot `decision.choose_action` (jpoke) と
   `fast_jpoke.integrations.poke_champ_bot.decision.choose_action` を**深さ固定・締切なし**で実行し、
   `_probe` の scores (順序・ビット一致)、交代リスク、Action (kind/index/mega/score/cands) を比較する。
   fast_jpoke は逐次と並列 (`--threads`) の両方。
2. sim_eval: bot `JpokeSimulator.play` と `FastSimulator.play` を同じ (チーム, 相手, 席, seed) で実行し、結果と
   判断回数 (top/blind_calls) を比較。`play_batch` (並列) の結果も逐次と比較。
3. mega: bot `team_preview.mega_base_of`/`mega_forms` (import できれば。cv2 が要る) / jpoke `get_mega_base`/`get_mega_forms`/
   `MEGA_STONES` と fast_jpoke 版の全件比較。
4. `--reach`: fast_jpoke の depth 3 到達率 (max_depth=3, time_limit=1.5 s、逐次 / 並列)。

使い方 (fast-jpoke の .venv、または bot の venv で `PYTHONPATH=<fast-jpoke>/python`):
  python scripts/ab_engine.py                      # 既定: 記録局面全部 + 生成 200、depth 1/2 (depth 2 は 30 局面)、sim 200 戦
  python scripts/ab_engine.py --quick              # 数秒で終わる小さな版
  python scripts/ab_engine.py --sim 500 --d2-n 60 --reach --out ab.json
終了コード: 不一致 0 なら 0、あれば 1。
"""
from __future__ import annotations

import argparse
import json
import math
import os
import random
import statistics
import sys
import time
from pathlib import Path
from typing import Any

sys.dont_write_bytecode = True   # bot の __pycache__ にも書かない
ROOT = Path(__file__).resolve().parents[1]
if str(ROOT / "python") not in sys.path:
    sys.path.insert(0, str(ROOT / "python"))

os.environ["POKE_CHAMP_ENGINE"] = "jpoke"   # bot の既定は fast_jpoke。比較相手を必ず jpoke 経路にする

from fast_jpoke.integrations.poke_champ_bot import _bot  # noqa: E402

INF = float("inf")
WEATHERS = ["", "", "はれ", "あめ", "すなあらし", "ゆき"]
TERRAINS = ["", "", "エレキフィールド", "グラスフィールド", "サイコフィールド", "ミストフィールド"]
SIDES = ["リフレクター", "ひかりのかべ", "オーロラベール", "おいかぜ", "まきびし", "どくびし", "ステルスロック", "ねばねばネット"]
GLOBALS = ["トリックルーム", "じゅうりょく", "マジックルーム", "ワンダールーム"]
AILMENTS = ["", "", "", "", "どく", "もうどく", "まひ", "やけど", "ねむり", "こおり"]
BOOST_KEYS = ["atk", "def", "spa", "spd", "spe", "acc", "eva"]   # 観測側の名前 (bot が acc/eva を読み替える)


# --------------------------------------------------------------------------- 入力

def bot_imports():
    if not _bot.ensure_importable():
        sys.exit("poke-champ-bot が見つかりません (FJ_POKE_CHAMP_BOT_SRC に bot の src を指定)")
    import importlib
    m = lambda n: importlib.import_module(f"{_bot.PACKAGE}.{n}")  # noqa: E731
    battle_state, decision, offline_eval, paths = (m(n) for n in ("battle_state", "decision", "offline_eval", "paths"))
    Meta = m("meta").Meta
    return battle_state, decision, offline_eval, paths, Meta


def bot_root() -> Path:
    return Path(_bot.find_bot_src() or Path(sys.modules[_bot.PACKAGE].__file__).parents[1]).parent


def load_team(path: Path, bs) -> list:
    """bot `agent.load_team` (agent.py:115-121) と同じ規則 (agent は cv2 を要するので直接読む)。"""
    d = json.loads(path.read_text(encoding="utf-8"))
    return [bs.PokemonBuild(species=p["species"], moves=list(p.get("moves", [])), item=p.get("item", ""),
                            ability=p.get("ability", ""), nature=p.get("nature", "まじめ"), evs=dict(p.get("evs", {})))
            for p in d["pokemon"]]


def from_kwargs(d: dict, bs) -> Any:
    return bs.PokemonBuild(d["name"], list(d.get("moves", [])), d.get("item", ""), d.get("ability", ""),
                           d.get("nature", "まじめ"), dict(d.get("evs", {})))


def builds_for(state, meta, cache: dict, bs) -> dict:
    """bot scripts/offline_eval.py の builds_for (本番 agent._on_team_select と同じ: 相手 6 匹 + 見えた個体の推定型)。"""
    for sp in [*state.opponent.team_species, *(m.species for m in state.opponent.seen)]:
        if sp not in cache:
            e = meta.estimate_build(sp)
            if e is not None:
                cache[sp] = bs.PokemonBuild(sp, list(e.moves), e.item or "", e.ability or "", e.nature or "まじめ",
                                            dict(e.evs))
    return cache


def recorded_positions(limit: int | None, meta, team, bs, offline_eval, paths) -> list[dict]:
    out, cache = [], {}
    for p in paths.list_battle_logs():
        try:
            tis = offline_eval.turn_inputs(paths.read_events(p), paths.battle_id_of(p))
        except (OSError, ValueError):
            continue
        for ti in tis:
            out.append({"id": f"rec:{ti.battle_id}:T{ti.turn}", "state": ti.state, "team": team,
                        "builds": dict(builds_for(ti.state, meta, cache, bs))})
    return out if limit is None else out[:limit]


def generated_positions(n: int, seed: int, meta, bs) -> list[dict]:
    """bench/data/teams.json のチームでランダムな局面 (記録局面に無い状態異常・ランク・PP・判明情報・メガ・場を含む)。"""
    from fast_jpoke.integrations.poke_champ_bot.mega import MEGA_STONES
    teams = json.loads((ROOT / "bench" / "data" / "teams.json").read_text(encoding="utf-8"))
    mine = [teams["incumbent"]] + teams["candidates"]
    opps = teams["opponents"]
    all_moves = sorted({m for t in opps for b in t for m in b.get("moves", [])})
    all_items = sorted({b.get("item", "") for t in opps for b in t if b.get("item")})
    rng = random.Random(seed)
    out = []
    for k in range(n):
        team = [from_kwargs(d, bs) for d in mine[rng.randrange(len(mine))]]
        opp = [from_kwargs(d, bs) for d in opps[rng.randrange(len(opps))]]
        sel = rng.sample(range(6), 3)
        active = rng.choice(sel)
        mons = []
        for i, b in enumerate(team):
            fainted = i in sel and i != active and rng.random() < 0.2
            hp = 0 if fainted else rng.choice([999, rng.randint(1, 220)])
            mons.append(bs.OwnMonState(
                hp=hp, max_hp=rng.choice([None, None, 180]),
                pp=[rng.choice([None, None, rng.randint(0, 12)]) for _ in b.moves],
                ailment=rng.choice(AILMENTS),
                boosts={s: rng.randint(-2, 2) for s in rng.sample(BOOST_KEYS, rng.randint(0, 2))} if i == active else {},
                megaevolved=i == active and b.species in MEGA_STONES.get(b.item, {}) and rng.random() < 0.4))
        if rng.random() < 0.1:   # 場の個体が瀕死 → choose_switch
            mons[active].hp = 0
        n_seen = rng.randint(1, 3)
        seen_idx = rng.sample(range(6), n_seen)
        opp_active = rng.randrange(n_seen)
        seen = []
        for j, oi in enumerate(seen_idx):
            b = opp[oi]
            is_act = j == opp_active
            known = rng.sample(b.moves, rng.randint(0, min(3, len(b.moves))))
            if rng.random() < 0.15:
                known.append(rng.choice(all_moves))
            seen.append(bs.OpponentMonState(
                b.species,
                hp_ratio=rng.choice([1.0, round(rng.random(), 3), 0.0 if not is_act else 0.5]),
                known_moves=known,
                item=rng.choice([None, None, b.item, rng.choice(all_items)]),
                ability=rng.choice([None, None, b.ability]),
                ailment=rng.choice(AILMENTS),
                boosts={s: rng.randint(-2, 2) for s in rng.sample(BOOST_KEYS, rng.randint(0, 2))} if is_act else {},
                megaevolved=is_act and b.species in MEGA_STONES.get(b.item, {}) and rng.random() < 0.4))
        field = bs.FieldState(
            weather=rng.choice(WEATHERS), weather_turns=rng.randint(1, 5),
            terrain=rng.choice(TERRAINS), terrain_turns=rng.randint(1, 5),
            own_side={s: rng.randint(1, 3) for s in rng.sample(SIDES, rng.choice([0, 0, 1, 2]))},
            opponent_side={s: rng.randint(1, 3) for s in rng.sample(SIDES, rng.choice([0, 0, 1, 2]))},
            global_fields={s: rng.randint(1, 4) for s in rng.sample(GLOBALS, rng.choice([0, 0, 0, 1]))})
        state = bs.BattleState(bs.OwnSideState(mons, sel, active),
                               bs.OpponentSideState(seen, opp_active, [b.species for b in opp]), field, k + 1)
        builds: dict = {}
        for b in opp:   # 推定型: 本当の型か、使用率の推定型
            e = meta.estimate_build(b.species) if rng.random() < 0.3 else None
            builds[b.species] = (bs.PokemonBuild(b.species, list(e.moves), e.item or "", e.ability or "",
                                                 e.nature or "まじめ", dict(e.evs)) if e is not None else b)
        out.append({"id": f"gen:{seed}:{k}", "state": state, "team": team, "builds": builds})
    return out


# --------------------------------------------------------------------------- 比較の部品

def same_float(a: float | None, b: float | None) -> bool:
    if a is None or b is None:
        return a is b
    return (math.isnan(a) and math.isnan(b)) or (a == b and math.copysign(1, a) == math.copysign(1, b))


def scores_list(scores: dict) -> list[tuple[str, float]]:
    return [(k.name, v) for k, v in scores.items()]


def same_scores(a: list, b: list) -> bool:
    return len(a) == len(b) and all(ka == kb and same_float(va, vb) for (ka, va), (kb, vb) in zip(a, b))


def action_key(a) -> tuple:
    return (a.kind, a.index, a.mega)


def same_action(a, b) -> bool:
    if action_key(a) != action_key(b) or not same_float(a.score, b.score) or len(a.cands) != len(b.cands):
        return False
    return all(x[:3] == y[:3] and same_float(x[3], y[3]) for x, y in zip(a.cands, b.cands))


def fmt_f(v):
    return v if v is None or math.isfinite(v) else str(v)


def pct(xs: list[float], q: float) -> float:
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(len(xs) * q))] if xs else float("nan")


def ms(xs: list[float]) -> str:
    if not xs:
        return "-"
    return f"{statistics.median(xs) * 1e3:.2f} / {pct(xs, 0.95) * 1e3:.2f} / {max(xs) * 1e3:.1f}"


class Capture:
    """`module.<name>` を実行時だけ包んで呼び出し (kwargs の risks_out 込み) と戻り値を記録する (ファイルは変更しない)。"""

    def __init__(self, module, name: str):
        self.module, self.name, self.calls = module, name, []

    def __enter__(self):
        orig = self.orig = getattr(self.module, self.name)

        def wrapped(*a, **kw):
            r = orig(*a, **kw)
            risks = kw.get("risks_out")
            self.calls.append((scores_list(r), dict(risks) if risks is not None else None))
            return r
        setattr(self.module, self.name, wrapped)
        return self

    def __exit__(self, *exc):
        setattr(self.module, self.name, self.orig)


# --------------------------------------------------------------------------- 1. decision

def run_one(fn, cap_mod, cap_name, *a, **kw):
    t = time.perf_counter()
    with Capture(cap_mod, cap_name) as cap:
        try:
            act, err = fn(*a, **kw), None
        except Exception as e:   # noqa: BLE001
            act, err = None, f"{type(e).__name__}: {e}"[:160]
    return act, err, cap.calls, time.perf_counter() - t


def ab_decision(positions: list[dict], depth: int, threads: int | None, decision, fd) -> dict:
    res = {"depth": depth, "n": 0, "agree": 0, "both_error": 0, "bad": [], "t_jpoke": [], "t_fj": [], "t_fj_par": [],
           "switch_path": 0}
    for pos in positions:
        st, team, builds = pos["state"], pos["team"], pos["builds"]
        kw = dict(max_depth=depth, time_limit=INF)
        ja, je, jc, jt = run_one(decision.choose_action, decision, "_probe", st, team, builds, **kw)
        fa, fe, fc, ft = run_one(fd.choose_action, fd, "probe", st, team, builds, **kw)
        pa, pe, pc, pt = run_one(fd.choose_action, fd, "probe", st, team, builds, threads=threads, **kw) \
            if threads else (fa, fe, fc, ft)
        res["n"] += 1
        res["switch_path"] += st.own.mons[st.own.active].fainted
        ok = True
        why = ""
        if je or fe or pe:
            ok = bool(je) and bool(fe) and bool(pe)
            why = f"例外: jpoke={je} fj={fe} fj_par={pe}"
            res["both_error"] += ok
        else:
            for name, a, c in (("fj", fa, fc), ("fj_par", pa, pc)):
                if len(c) != len(jc):
                    ok, why = False, f"{name}: probe 回数 {len(jc)} vs {len(c)}"
                    break
                for (js, jr), (fs, fr) in zip(jc, c):
                    if not same_scores(js, fs):
                        ok, why = False, f"{name}: scores jpoke={js} fj={fs}"
                        break
                    if jr != fr:
                        ok, why = False, f"{name}: risks jpoke={jr} fj={fr}"
                        break
                if ok and not same_action(ja, a):
                    ok, why = False, f"{name}: action jpoke={ja!r}/{ja.cands} fj={a!r}/{a.cands}"
                if not ok:
                    break
            res["t_jpoke"].append(jt)
            res["t_fj"].append(ft)
            res["t_fj_par"].append(pt)
        if ok:
            res["agree"] += 1
        else:
            res["bad"].append({"id": pos["id"], "why": why[:600]})
    return res


def reach_rate(positions: list[dict], threads: int | None, fd) -> dict:
    """fast_jpoke の depth 3 到達率 (max_depth=3, time_limit=1.5 s、growth = bot の DEFAULT_GROWTH)。"""
    out = {}
    for label, th in (("逐次", None), (f"並列 {threads}", threads)):
        depths = []
        for pos in positions:
            st = pos["state"]
            if st.own.mons[st.own.active].fainted:
                continue
            try:
                r = fd.probe_result(st, pos["team"], pos["builds"], lead=None, max_depth=3, time_limit=1.5,
                                    growth=None, threads=th)
                depths.append(r.depth)
            except Exception:   # noqa: BLE001
                continue
        out[label] = {"n": len(depths), "d3": sum(d >= 3 for d in depths), "d2": sum(d >= 2 for d in depths)}
    return out


# --------------------------------------------------------------------------- 2. sim_eval

def sim_jobs(n: int, seed: int, own_team: list, bs, sim_eval) -> list[tuple]:
    """(team, opp, seat, seed)。相手は bench の型 (PokemonBuild) と種族名だけ (推定型を使う経路) を交互に。"""
    teams = json.loads((ROOT / "bench" / "data" / "teams.json").read_text(encoding="utf-8"))
    mine = [own_team] + [[from_kwargs(d, bs) for d in t] for t in [teams["incumbent"]] + teams["candidates"][:20]]
    rng = random.Random(seed)
    jobs = []
    for j in range(n):
        team = mine[rng.randrange(len(mine))]
        o = teams["opponents"][j % len(teams["opponents"])]
        opp = tuple(from_kwargs(d, bs) for d in o) if j % 2 == 0 else tuple(d["name"] for d in o)
        for seat, s in sim_eval.block_plan(j, seed, "alt"):
            jobs.append((team, opp, seat, s))
    return jobs


def ab_sim(jobs: list[tuple], meta, threads: int | None, sim_eval, FastSimulator) -> dict:
    js = sim_eval.JpokeSimulator(meta)
    fs = FastSimulator(meta)
    res = {"n": 0, "agree": 0, "both_error": 0, "bad": [], "t_jpoke": [], "t_fj": [], "unevaluable_diff": []}
    seen_teams: dict[str, None] = {}
    for team in [t for t, *_ in jobs]:
        k = repr(team)
        if k in seen_teams:
            continue
        seen_teams[k] = None
        uj, uf = js.unevaluable(team), fs.unevaluable(team)
        if bool(uj) != bool(uf):
            res["unevaluable_diff"].append({"team": [b.species for b in team], "jpoke": uj, "fj": uf})
    seq: list = []
    for k, (team, opp, seat, s) in enumerate(jobs):
        tj0, bj0, tf0, bf0 = js.top_calls, js.blind_calls, fs.top_calls, fs.blind_calls
        t = time.perf_counter()
        try:
            rj, ej = js.play(team, opp, seat, s), None
        except sim_eval.SimError as e:
            rj, ej = None, str(e)
        res["t_jpoke"].append(time.perf_counter() - t)
        t = time.perf_counter()
        try:
            rf, ef = fs.play(team, opp, seat, s), None
        except sim_eval.SimError as e:
            rf, ef = None, str(e)
        res["t_fj"].append(time.perf_counter() - t)
        seq.append(rf if ef is None else "err")
        res["n"] += 1
        calls_j = (js.top_calls - tj0, js.blind_calls - bj0)
        calls_f = (fs.top_calls - tf0, fs.blind_calls - bf0)
        if ej or ef:
            if ej and ef:
                res["both_error"] += 1
                res["agree"] += 1
            else:
                res["bad"].append({"job": k, "why": f"例外: jpoke={ej} fj={ef}"})
        elif rj != rf or calls_j != calls_f:
            res["bad"].append({"job": k, "why": f"結果 jpoke={rj} {calls_j} fj={rf} {calls_f}"})
        else:
            res["agree"] += 1
    # 並列 (play_batch) = 逐次
    fs2 = FastSimulator(meta, threads=threads)
    t = time.perf_counter()
    batch = fs2.play_batch(jobs)
    res["t_batch"] = time.perf_counter() - t
    res["batch_same"] = sum((r if not isinstance(r, Exception) else "err") == q for r, q in zip(batch, seq))
    res["fj_status"] = fs.status_counts
    return res


# --------------------------------------------------------------------------- 3. mega

def ab_mega() -> dict:
    from jpoke import get_mega_base, get_mega_forms
    from jpoke.data import POKEDEX
    from jpoke.data.megaevol import MEGA_STONES as J_STONES

    import fast_jpoke as fj
    from fast_jpoke.integrations.poke_champ_bot import mega as fm
    names = list(POKEDEX)
    bad = [n for n in names if fj.get_mega_base(n) != get_mega_base(n) or fj.get_mega_forms(n) != get_mega_forms(n)]
    stones_same = {k: dict(v) for k, v in fm.MEGA_STONES.items()} == {k: dict(v) for k, v in J_STONES.items()}
    out = {"names": len(names), "api_bad": bad[:20], "mega_stones_same": stones_same, "team_preview": None}
    try:
        from poke_champ_bot import team_preview as tp   # cv2 が要る (bot の venv なら可)
    except Exception as e:   # noqa: BLE001
        out["team_preview"] = f"skip ({type(e).__name__}: {e})"[:120]
        return out
    stems = tp._all_stems()
    idx = tp._mega_index()
    tp_bad = [n for n in stems if tp.mega_base_of(n) != fm.mega_base_of(n)]
    tp_bad += [n for n in stems if tp.mega_forms(n) != fm.mega_forms(n, idx)]
    out["team_preview"] = {"stems": len(stems), "index_same": fm.build_mega_index(stems) == idx, "bad": tp_bad[:20]}
    return out


# --------------------------------------------------------------------------- main

def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--recorded", type=int, default=None, help="記録局面の上限 (既定: 全部)")
    ap.add_argument("--generated", type=int, default=200)
    ap.add_argument("--depths", default="1,2")
    ap.add_argument("--d2-n", type=int, default=30, help="depth >= 2 で比べる局面数 (記録・生成から半々)")
    ap.add_argument("--sim", type=int, default=200, help="sim_eval の対戦数")
    ap.add_argument("--threads", type=int, default=min(8, os.cpu_count() or 1))
    ap.add_argument("--seed", type=int, default=7)
    ap.add_argument("--reach", action="store_true", help="depth 3 到達率 (fast_jpoke のみ)")
    ap.add_argument("--no-mega", action="store_true")
    ap.add_argument("--quick", action="store_true", help="記録 10 + 生成 10、depth 1 のみ、sim 6")
    ap.add_argument("--out", type=Path, default=None, help="結果 JSON (不一致の詳細込み)")
    a = ap.parse_args(argv)
    if a.quick:
        a.recorded, a.generated, a.depths, a.sim = 10, 10, "1", 6

    bs, decision, offline_eval, paths, Meta = bot_imports()
    from poke_champ_bot.party import sim_eval

    import fast_jpoke as fj
    from fast_jpoke.integrations.poke_champ_bot import FastSimulator
    from fast_jpoke.integrations.poke_champ_bot import decision as fd
    print(f"fast_jpoke {fj.__version__} ({Path(fj.__file__).parent}) / bot {bot_root()}")
    meta = Meta.load()
    team = load_team(bot_root() / "config" / "teams" / "team2.json", bs)
    rec = recorded_positions(a.recorded, meta, team, bs, offline_eval, paths)
    gen = generated_positions(a.generated, a.seed, meta, bs)
    print(f"局面: 記録 {len(rec)} / 生成 {len(gen)}")
    report: dict[str, Any] = {"decision": [], "sim": None, "mega": None, "reach": None}
    total_bad = 0

    print("\n## decision (深さ固定・締切なし。時間は choose_action 1 回: 中央値 / p95 / 最大 ms)\n")
    print("| 局面 | depth | n | 一致 | (両方例外) | 不一致 | jpoke | fj 逐次 | fj 並列 | 倍率 (中央値) |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for depth in [int(x) for x in a.depths.split(",") if x]:
        for label, pool in (("記録", rec), ("生成", gen)):
            if depth >= 2:
                h = a.d2_n // 2
                pool = pool[:: max(1, len(pool) // max(1, h))][:h]
            r = ab_decision(pool, depth, a.threads, decision, fd)
            total_bad += len(r["bad"])
            sp = (statistics.median(r["t_jpoke"]) / statistics.median(r["t_fj"])) if r["t_fj"] else float("nan")
            print(f"| {label} | {depth} | {r['n']} | {r['agree']} | {r['both_error']} | {len(r['bad'])} | "
                  f"{ms(r['t_jpoke'])} | {ms(r['t_fj'])} | {ms(r['t_fj_par'])} | x{sp:.0f} |", flush=True)
            report["decision"].append({k: v for k, v in r.items() if not k.startswith("t_")} | {
                "label": label, "t_jpoke_ms": ms(r["t_jpoke"]), "t_fj_ms": ms(r["t_fj"]), "t_fj_par_ms": ms(r["t_fj_par"])})
            for b in r["bad"][:3]:
                print(f"  - {b['id']}: {b['why'][:300]}")

    if a.reach:
        pool = rec[:: max(1, len(rec) // 100)][:100] + gen[:100]
        report["reach"] = reach_rate(pool, a.threads, fd)
        print("\n## depth 3 到達率 (fast_jpoke, max_depth=3, time_limit=1.5 s, growth=DEFAULT_GROWTH)\n")
        for k, v in report["reach"].items():
            print(f"- {k}: depth 3 {v['d3']}/{v['n']} ({v['d3'] / max(1, v['n']):.0%}), depth 2 {v['d2']}/{v['n']}")

    if a.sim:
        jobs = sim_jobs(a.sim, a.seed, team, bs, sim_eval)
        r = ab_sim(jobs, meta, a.threads, sim_eval, FastSimulator)
        total_bad += len(r["bad"]) + (len(jobs) - r["batch_same"])
        report["sim"] = {k: v for k, v in r.items() if not k.startswith("t_")} | {
            "t_jpoke_ms": ms(r["t_jpoke"]), "t_fj_ms": ms(r["t_fj"])}
        print(f"\n## sim_eval ({r['n']} 戦, policy=bot)\n")
        print(f"- 一致 {r['agree']} (両方 SimError {r['both_error']}) / 不一致 {len(r['bad'])}、"
              f"play_batch (並列 {a.threads}) = 逐次: {r['batch_same']}/{len(jobs)}、fj status {r['fj_status']}")
        print(f"- 評価不能の判定が食い違うチーム: {len(r['unevaluable_diff'])}")
        print(f"- 1 戦 (中央値 / p95 / 最大 ms): jpoke {ms(r['t_jpoke'])}、fj play {ms(r['t_fj'])} "
              f"(x{statistics.median(r['t_jpoke']) / statistics.median(r['t_fj']):.0f})、"
              f"fj play_batch {len(jobs) / r['t_batch']:.0f} 戦/s")
        for b in r["bad"][:3]:
            print(f"  - job {b['job']}: {b['why'][:300]}")

    if not a.no_mega:
        m = ab_mega()
        report["mega"] = m
        total_bad += len(m["api_bad"]) + (not m["mega_stones_same"])
        tp = m["team_preview"]
        if isinstance(tp, dict):
            total_bad += len(tp["bad"]) + (not tp["index_same"])
        print(f"\n## mega\n\n- get_mega_base/get_mega_forms (jpoke POKEDEX {m['names']} 名): 不一致 {len(m['api_bad'])}、"
              f"MEGA_STONES 一致 {m['mega_stones_same']}、team_preview: {tp}")

    print(f"\n不一致 合計 {total_bad}")
    if a.out:
        a.out.write_text(json.dumps(report, ensure_ascii=False, indent=1, default=fmt_f), encoding="utf-8")
    return 0 if total_bad == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
