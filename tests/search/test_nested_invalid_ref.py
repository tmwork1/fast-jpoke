"""Nested の入れ子探索内で起きる不正コマンド (PHASE4_5 §1.2.3) の jpoke 参照局面。

自分 (席 0) の とんぼがえり で交代フェーズの観測 (相手は後攻・生存 → `_mask_command` で required=MOVE) から
探索すると、探索 sim で自分の交代先 (HP 1) が相手の技で倒れ、ターン末の自分の交代で入れ子探索が走る。
入れ子の obs2 では相手の候補が from_observation 補完の SWITCH になる。以前は required=MOVE と不一致で
`InvalidCommandError` が抜けたが、jpoke 2026-12-21 の `_filter_resume_commands` で再開 step では捨てられ、
スコアが返る。Rust 側 `fj-search` の `search::tests::nested_inner_invalid_command` が同じ局面で同じ値 (bit 一致) を確認する。

`python -m tests.search.test_nested_invalid_ref` で jpoke の結果を表示 (pytest `test_nested_invalid_ref` も同じ)。
"""
from __future__ import annotations

from jpoke import Battle, Player
from jpoke.exceptions import InvalidCommandError

from tests.diff.jpoke_runner import build_pokemon
from tests.search.core_parity_gen import ProbeLike

# fj-search search.rs の nested_inner_invalid_command と同じ
TEAM0 = [dict(name="ガブリアス", moves=["とんぼがえり"]), dict(name="ピカチュウ", moves=["でんこうせっか"]),
         dict(name="カビゴン", moves=["のしかかり"])]
TEAM1 = [dict(name="カビゴン", moves=["のしかかり"]), dict(name="ピカチュウ", moves=["でんこうせっか"]),
         dict(name="ミミッキュ", moves=["じゃれつく"])]
SEED = 11


class _Done(Exception):
    def __init__(self, result):
        self.result = result


class SwitchProber(ProbeLike):
    """行動は先頭 (とんぼがえり)。最初の交代要求で観測から evaluate_commands (Nested, depth 1)。"""

    def choose_command(self, battle):
        if self.passive and battle.phase == "switch":
            self.passive = False
            self._probing = True
            self.max_plies = 1
            try:
                res = ("scores", {c.name: v for c, v in self.evaluate_commands(battle).items()})
            except InvalidCommandError as e:
                res = ("invalid", str(e))
            raise _Done(res)
        return super().choose_command(battle)


def run():
    cfg = {"w": 1.0, "win_value": 100.0, "boost_w": 0.0, "status_w": 0.0, "interrupt": "nested", "depth": 1}
    p0, p1 = SwitchProber("me", cfg), Player("op")
    for p, team in ((p0, TEAM0), (p1, TEAM1)):
        for spec in team:
            p.team.append(build_pokemon(spec))
    b = Battle(p0, p1, seed=SEED, n_selected=3, terastal=False, mega_evolution=True, open_sheet=True)
    b.start()
    for mon in b.get_team(p0)[1:]:
        mon.hp = 1
    try:
        b.step()
    except _Done as d:
        return d.result
    raise RuntimeError("交代要求が来なかった")


EXPECTED = {"SWITCH_1": -1.7617021276595743, "SWITCH_2": -1.7568665377176014}


def test_nested_invalid_ref():
    kind, detail = run()
    assert kind == "scores", detail
    assert detail == EXPECTED


if __name__ == "__main__":
    print(run())
