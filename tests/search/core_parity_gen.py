"""S4-SRCH: jpoke `MinimaxPlayer` (decision `_ProbePlayer` 相当) の scores を局面ごとに記録する。

局面: champions 合法の 6 体 (先頭 3 体選出、open_sheet・テラスタルなし = decision の `_probe` と同じ)
で seed 固定の対戦を k ターン進めた盤面 (自分は合法手の先頭、相手は Python Random で選んだ手を記録)。
その盤面で `battle.step()` → 自分の `choose_command(観測)` 内で depth=1..D の `evaluate_commands` を
同じ観測に対して繰り返し (`decision.py:171-195`, 締切なし)、最後の scores を記録する。

Rust 側 `crates/fj-search/tests/core_parity.rs` が同じ局面を再構築し、`fj_search::probe` の scores と
ビット一致を確認する。浮動小数は `repr` 文字列 (Rust の `str::parse::<f64>` で往復一致)。
"""
from __future__ import annotations

import json
import random
import sys
from pathlib import Path
from typing import Any

from jpoke import Battle, Player
from jpoke.exceptions import InvalidCommandError
from jpoke.players.minimax_player import MinimaxPlayer

from tests.diff.jpoke_runner import build_pokemon
from tests.diff.scenario_gen import _champ_mon, _champ_pool

N_SELECTED = 3
_BOOST_STATS = ("atk", "def", "spa", "spd", "spe")


class _Done(Exception):
    def __init__(self, scores):
        self.scores = scores


def _eval_extras(battle, me, opp, bw, sw) -> float:
    """bot `eval_extras` (`decision.py:201-215`) の写し。"""
    def boosts(p) -> int:
        mon = battle.get_active(p)
        if mon is None or mon.hp <= 0:
            return 0
        b = mon.boosts
        return sum(int(b.get(k, 0)) for k in _BOOST_STATS)

    def statused(p) -> int:
        return sum(1 for mon in battle.get_team(p) if mon.hp > 0 and getattr(mon.ailment, "name", ""))

    return float(bw) * (boosts(me) - boosts(opp)) + float(sw) * (statused(opp) - statused(me))


def _blend(vals, w, wv) -> float:
    """bot `blend_responses` (`decision.py:218-229`) の写し。"""
    if not vals:
        return float("inf")
    if w >= 1.0:
        return min(vals)
    if all(v == float("inf") for v in vals) or all(v == float("-inf") for v in vals):
        return vals[0]
    fin = [max(-wv, min(wv, v)) for v in vals]
    return w * min(fin) + (1.0 - w) * sum(fin) / len(fin)


class ProbeLike(MinimaxPlayer):
    """`_ProbePlayer` の写し (締切なし)。passive の間は合法手の先頭 (局面を進める用)。
    interrupt="fallback" なら探索 sim 内の自分の交代は `fallback` (BotPolicyPlayer 相当)。"""

    def __init__(self, name: str, cfg: dict[str, Any]):
        super().__init__(name, max_plies=1)
        self.cfg = cfg
        self.passive = True
        self._probing = False

    def evaluate(self, battle):
        v = super().evaluate(battle)
        bw, sw = self.cfg["boost_w"], self.cfg["status_w"]
        if (bw or sw) and v not in (float("inf"), float("-inf")):
            try:
                v += _eval_extras(battle, self, battle.opponent(self), bw, sw)
            except Exception:  # noqa: BLE001
                pass
        return v

    def _score_command(self, battle, my_cmd, opponent, opp_commands, plies):
        w = float(self.cfg["w"])
        if w >= 1.0:
            return super()._score_command(battle, my_cmd, opponent, opp_commands, plies)
        vals = []
        for opp_cmd in opp_commands:
            if self._node_limit_reached():
                break
            sim = self._branch_sim(battle)
            self.configure_sim(sim)
            sim.step({self: my_cmd, opponent: opp_cmd})
            self.nodes_expanded += 1
            vals.append(self._evaluate_node(sim, plies))
        return _blend(vals, w, float(self.cfg["win_value"]))

    def configure_sim(self, sim):
        sim.option.damage_roll = "average"
        sim.option.accuracy_fix_threshold = 1

    def choose_command(self, battle):
        if self.passive:
            return battle.available_commands(self)[0]
        if self._probing:
            if self.cfg["interrupt"] == "fallback":
                return self.fallback(battle)
            return super().choose_command(battle)
        self._probing = True
        try:
            scores = {}
            for depth in range(1, self.cfg["depth"] + 1):
                self.max_plies = depth
                scores = self.evaluate_commands(battle)
        finally:
            self._probing = False
        raise _Done(scores)


class RecordingRandomPlayer(Player):
    """観測上の合法手から Python Random で選び、問われた順に記録する (Rust は Scripted で再生)。"""

    def __init__(self, name: str, rng: random.Random):
        super().__init__(name)
        self.rng = rng
        self.log: list[str] = []

    def choose_command(self, battle):
        cmds = battle.available_commands(self)
        c = self.rng.choice(cmds)
        self.log.append(c.name)
        return c


def _fmt(v: float) -> str:
    return repr(float(v))


def make_case(seed: int, cfg: dict[str, Any]) -> dict[str, Any] | None:
    species, items = _champ_pool()
    rng = random.Random(seed * 7919 + 13)
    teams = [[_champ_mon(rng, n, items) for n in rng.sample(species, 6)] for _ in range(2)]
    me = rng.randrange(2)
    turns = rng.randrange(0, 4)
    bseed = rng.getrandbits(32)

    prober = ProbeLike("me", cfg)
    other = RecordingRandomPlayer("op", random.Random(rng.getrandbits(32)))
    players = [None, None]
    players[me], players[1 - me] = prober, other
    for p, team in zip(players, teams):
        for spec in team:
            p.team.append(build_pokemon(spec))
    battle = Battle(*players, seed=bseed, n_selected=N_SELECTED, terastal=False,
                    mega_evolution=True, open_sheet=True)
    battle.start()
    for _ in range(turns):
        if not battle.can_continue(100):
            return None
        battle.step()
    if not battle.can_continue(100):
        return None
    prober.passive = False
    case: dict[str, Any] = {
        "seed": bseed, "teams": teams, "me": me, "turns": turns, "op_script": list(other.log),
        "cfg": cfg,
    }
    try:
        battle.step()
    except _Done as d:
        case["scores"] = [[c.name, _fmt(v)] for c, v in d.scores.items()]
        return case
    except InvalidCommandError as e:
        case["error"] = f"invalid: {e}"
        return case
    raise RuntimeError("choose_command が呼ばれなかった")


CFGS = {
    "minimax": {"w": 1.0, "win_value": 100.0, "boost_w": 0.0, "status_w": 0.0, "interrupt": "nested"},
    "fallback": {"w": 1.0, "win_value": 100.0, "boost_w": 0.0, "status_w": 0.0, "interrupt": "fallback"},
    "blend": {"w": 0.6, "win_value": 1.5, "boost_w": 0.0, "status_w": 0.0, "interrupt": "nested"},
    "extras": {"w": 1.0, "win_value": 100.0, "boost_w": 0.05, "status_w": 0.1, "interrupt": "nested"},
}


def generate(seeds, depth: int, kinds=tuple(CFGS)) -> list[dict[str, Any]]:
    out = []
    for i, s in enumerate(seeds):
        kind = kinds[i % len(kinds)]
        cfg = dict(CFGS[kind], depth=depth, kind=kind)
        try:
            c = make_case(s, cfg)
        except Exception as e:  # noqa: BLE001 - jpoke 側の例外局面は除外 (報告用に記録)
            c = None
            print(f"seed={s}: jpoke 例外 {type(e).__name__}: {e}", file=sys.stderr)
        if c is not None:
            c["id"] = f"{kind}-d{depth}-{s}"
            out.append(c)
    return out


def dump(cases, path: str | Path) -> None:
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(cases, f, ensure_ascii=False)


if __name__ == "__main__":
    # python -m tests.search.core_parity_gen OUT.json N_DEPTH1 N_DEPTH2 [START]
    out, n1, n2 = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    start = int(sys.argv[4]) if len(sys.argv) > 4 else 0
    cases = generate(range(start, start + n1), 1) + generate(range(start + n1, start + n1 + n2), 2)
    dump(cases, out)
    print(f"{len(cases)} cases -> {out}")
