"""bot `party/sim_eval.py` の `JpokeSimulator` の差し替え `FastSimulator` (`Simulator` プロトコル互換)。

`play(team, opp, seat, seed)` は `JpokeSimulator.play` (sim_eval.py:553-586) と同じ前処理 (推定型・選出・信念) を Python で
行い、1 戦は `fj.sim_eval_many` (BotPolicy = `BotPolicyPlayer` :445-503 のネイティブ版) で打つ。
`play_batch` / `prefetch_into` は複数戦をまとめて rayon で並列に打つ (pipeline の `CachedSim.prefetch` の置き換え)。

対応方策: "bot" (既定) / "minimax"。"bot-full" / "bot-shadow" は bot 本体の decision を Python で呼ぶ方策なので
JpokeSimulator を使うこと (ValueError)。

jpoke との差 (docs/BOT_INTEGRATION.md):
- `unevaluable` は `fj.check_team` も見る (fast_jpoke に未移植の効果を持つチームは評価不能)。
- 対戦中に未移植の効果へ到達した戦 (`status="unsupported"`) と panic は `SimError` (jpoke は対戦できる)。
- seed は 0 <= seed < 2**32 (jpoke は任意の整数)。範囲外は ValueError。
"""
from __future__ import annotations

import json
from collections.abc import Mapping, Sequence
from typing import Any

import fast_jpoke as fj
from fast_jpoke.integrations.poke_champ_bot._bot import bot_module
from fast_jpoke.integrations.poke_champ_bot.decision import tunables
from fast_jpoke.integrations.poke_champ_bot.mega import mega_name

__all__ = ["FastSimulator", "belief_index", "bot_params", "POLICIES"]

POLICIES = ("bot", "minimax")
DRAW = 0.5
_SEED_MAX = 1 << 32


def belief_index(belief: Mapping[str, Any]) -> dict[str, dict]:
    """bot `fill_from_belief` (sim_eval.py:389-393) の `by` を `fj.BotPolicy` の belief 形 (`{名前: kwargs}`) で。"""
    by: dict[str, Any] = {}
    for b in belief.values():
        by[b.species] = b
        if b.item:
            by.setdefault(mega_name(b.species, b.item), b)
    return {k: b.to_kwargs() for k, b in by.items()}


def bot_params(params: Mapping[str, float] | None = None) -> Any:
    """bot decision の現在値 (SWITCH_OHKO_PENALTY, MEGA_BONUS, _ABILITY_IMMUNE) から `fj.BotParams`。"""
    p = tunables() if params is None else params
    try:
        immune = dict(bot_module("decision")._ABILITY_IMMUNE)
    except ImportError:
        immune = dict(_ABILITY_IMMUNE_DEFAULT)
    return fj.BotParams(switch_ohko_penalty=float(p["SWITCH_OHKO_PENALTY"]), mega_bonus=float(p["MEGA_BONUS"]),
                        ability_immune=immune)


# bot decision.py:548-550 (bot が import できないとき用)
_ABILITY_IMMUNE_DEFAULT = {"ふゆう": "じめん", "もらいび": "ほのお", "ちょすい": "みず", "かんそうはだ": "みず",
                           "ひらいしん": "でんき", "ちくでん": "でんき", "でんきエンジン": "でんき",
                           "そうしょく": "くさ", "よびみず": "みず"}


class FastSimulator:
    """`JpokeSimulator` 互換 (meta, max_turns, policy)。``threads`` は `play_batch` の並列数 (None = rayon 既定)。"""

    def __init__(self, meta=None, max_turns: int = 100, policy: str = "bot", threads: int | None = None):
        if policy not in POLICIES:
            raise ValueError(f"FastSimulator の policy は {' / '.join(POLICIES)}: {policy!r}")
        if meta is None:
            meta = bot_module("meta")._default_meta()
        self.meta = meta
        self.max_turns = max_turns
        self.policy = policy
        self.threads = threads
        self._opp_cache: dict[str, Any] = {}
        self._prepared: dict[str, Any] = {}
        self.top_calls = 0
        self.blind_calls = 0
        self.status_counts: dict[str, int] = {}
        self.seconds = 0.0          # Rust 内の対戦時間の合計 (診断用)
        self.played = 0

    # --- bot の型 (JpokeSimulator と同じ)
    @staticmethod
    def _build_cls():
        return bot_module("battle_state").PokemonBuild

    @staticmethod
    def _sim_error():
        return bot_module("party.sim_eval").SimError

    def opp_build(self, species: str) -> Any:
        """`JpokeSimulator.opp_build` (sim_eval.py:533-541) と同じ。"""
        b = self._opp_cache.get(species)
        if b is None:
            pb = self._build_cls()
            e = self.meta.estimate_build(species)
            b = (pb(species, ["たいあたり"]) if e is None else
                 pb(e.species, list(e.moves) or ["たいあたり"], e.item or "", e.ability or "",
                    e.nature or "まじめ", dict(e.evs)))
            self._opp_cache[species] = b
        return b

    def unevaluable(self, team: Sequence) -> list[str]:
        errs = bot_module("party.legality").sim_unsupported(team)
        if errs:
            return errs
        try:
            return [f"fast_jpoke: {r}" for r in fj.check_team([b.to_kwargs() for b in team])]
        except Exception as e:   # noqa: BLE001
            return [f"fast_jpoke のチーム構築が失敗: {e!r}"[:200]]

    # --- ジョブ構築
    def _prep(self, team: Sequence) -> Any:
        specs = [b.to_kwargs() for b in team]
        key = json.dumps(specs, ensure_ascii=False, sort_keys=True)
        p = self._prepared.get(key)
        if p is None:
            p = self._prepared[key] = fj.PreparedTeam(specs)
        return p

    def job(self, team: Sequence, opp: Sequence, seat: int, seed: int, params: Any = None) -> tuple:
        """1 戦の `sim_eval_many` ジョブ (席順の 7 要素)。`JpokeSimulator.play` の :564-571 に相当。"""
        dec = bot_module("decision")
        pb = self._build_cls()
        opp_team = [x if isinstance(x, pb) else self.opp_build(x) for x in opp]
        names = [b.species for b in opp_team]
        my_belief = {s: self.opp_build(s) for s in names}
        op_belief = {b.species: b for b in team}
        sel_me = dec.choose_selection(list(team), names)
        sel_op = dec.choose_selection(opp_team, [b.species for b in team])
        params = bot_params() if params is None else params
        kind = "bot" if self.policy == "bot" else "minimax"
        t_me, t_op = self._prep(team), self._prep(opp_team)
        p_me = fj.BotPolicy(t_me, belief_index(my_belief), params, None, kind)
        p_op = fj.BotPolicy(t_op, belief_index(op_belief), params, None, kind)
        if seat == 0:
            return (t_me, t_op, sel_me, sel_op, p_me, p_op, int(seed))
        return (t_op, t_me, sel_op, sel_me, p_op, p_me, int(seed))

    def _result(self, o: Any, seat: int) -> float | Exception:
        self.played += 1
        self.status_counts[o.status] = self.status_counts.get(o.status, 0) + 1
        self.top_calls += sum(o.top_calls)
        self.blind_calls += sum(o.blind_calls)
        self.seconds += o.seconds
        if o.status != "ok":
            return self._sim_error()(f"fast_jpoke status={o.status}: {o.message}"[:200])
        if o.winner is None:
            return DRAW
        return 1.0 if o.winner == seat else 0.0

    # --- Simulator プロトコル
    def play(self, team: Sequence, opp: Sequence, seat: int, seed: int) -> float:
        """team 側の結果 (勝ち 1.0 / 引分 0.5 / 負け 0.0)。失敗は bot の `SimError`。"""
        r = self.play_batch([(team, opp, seat, seed)], threads=1)[0]
        if isinstance(r, Exception):
            raise r
        return r

    def play_batch(self, items: Sequence[tuple[Sequence, Sequence, int, int]], *, threads: int | None = None,
                   deadline: float | None = None) -> list[float | Exception | None]:
        """複数戦を並列に。要素は結果 (float)・`SimError` (例外オブジェクト)・None (deadline 超過で未実行)。
        deadline は `time.perf_counter()` の時刻。"""
        for _team, _opp, _seat, seed in items:
            if not 0 <= int(seed) < _SEED_MAX:
                raise ValueError(f"FastSimulator の seed は 0 <= seed < 2**32: {seed}")
        err = self._sim_error()
        params = bot_params()
        jobs: list[tuple | None] = []
        out: list[float | Exception | None] = [None] * len(items)
        for k, (team, opp, seat, seed) in enumerate(items):
            try:
                jobs.append(self.job(team, opp, seat, seed, params))
            except Exception as e:   # noqa: BLE001 - JpokeSimulator と同じく構築失敗も SimError
                jobs.append(None)
                out[k] = err(repr(e)[:200])
        idx = [k for k, j in enumerate(jobs) if j is not None]
        if not idx:
            return out
        res = fj.sim_eval_many([jobs[k] for k in idx], max_turns=self.max_turns,
                               threads=self.threads if threads is None else threads, deadline=deadline)
        for k, o in zip(idx, res):
            if o is not None:
                out[k] = self._result(o, items[k][2])
        return out

    def prefetch_into(self, csim: Any, teams: Sequence[Sequence], opps: Sequence, seed: int, block: str = "alt",
                      *, chunk: int = 2048) -> None:
        """pipeline `CachedSim.prefetch` (pipeline.py:204-238) の置き換え: 未計算の (チーム, 相手, 席, seed) を
        chunk 件ずつ並列に打って `csim` のキャッシュへ入れる。期限 (`csim.over()`) を過ぎたら `BudgetExceeded`。"""
        se = bot_module("party.sim_eval")
        pipeline = bot_module("party.pipeline")
        jobs: dict[str, tuple] = {}
        for t in teams:
            if csim.unevaluable(t):
                continue
            for j, opp in enumerate(opps):
                for seat, s in se.block_plan(j, seed, block):
                    k = csim.key(t, opp, seat, s)
                    if k not in jobs and csim._get(k) is None:
                        jobs[k] = (list(t), tuple(opp), seat, s)
        todo = list(jobs.items())
        while todo:
            if csim.over():
                raise pipeline.BudgetExceeded()
            part, todo = todo[:chunk], todo[chunk:]
            res = self.play_batch([job for _, job in part])
            for (k, _), r in zip(part, res):
                if r is None:
                    continue
                if isinstance(r, Exception):
                    csim._put(k, None, str(r))
                else:
                    csim._put(k, r, None)
                csim.played += 1

    # 互換: JpokeSimulator の診断属性
    full_failed = 0
    full_seconds = 0.0

    def stats(self) -> dict[str, Any]:
        return {"played": self.played, "status": dict(self.status_counts), "top_calls": self.top_calls,
                "blind_calls": self.blind_calls, "seconds": round(self.seconds, 3)}
