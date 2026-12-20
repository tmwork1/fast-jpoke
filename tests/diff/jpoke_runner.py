"""差分テスト用: jpoke (オラクル) 側の対戦実行と正規化状態ダンプ。

jpoke 本体は変更せず、公開 API (`Battle.start/step`, `Player`) だけで動かす。
fast_jpoke 側の同等ランナーは後続フェーズで追加し、両者の出力を
`tests.diff.normalize.first_divergence` で比較する。

シナリオ (JSON 化可能な dict):
    {
      "seed": 1,
      "teams": [[MonSpec, ...], [MonSpec, ...]],
      "commands": [["MOVE_0", ...], ["MOVE_0", ...]],   # 席ごとの決定列
      "max_turns": 20,          # 省略可
      "battle_kwargs": {...},   # 省略可 (Battle の追加引数)
    }
MonSpec: {"name", "ability"?, "item"?, "moves"?, "nature"?, "level"?,
          "gender"?, "tera_type"?, "evs"?, "ivs"?}

コマンド列は「その席が方策を問われた順」に消費される (行動選択・瀕死交代・
とんぼがえり等の割り込み交代のすべて)。列が尽きたら合法手の先頭を選ぶ。
"""
from __future__ import annotations

import json
from typing import Any

from jpoke import Battle, Command, Player, Pokemon

from .normalize import Snapshot, snapshot_from_jpoke


class ScriptedPlayer(Player):
    """決定列に従って行動する Player。選出は先頭から n_selected 体。"""

    def __init__(self, name: str, script: list[str], strict: bool = True):
        super().__init__(name)
        self._script = list(script)
        self._pos = 0
        self.strict = strict

    def choose_command(self, battle: Battle) -> Command:
        available = battle.available_commands(self)
        if self._pos >= len(self._script):
            return available[0]
        name = self._script[self._pos]
        self._pos += 1
        cmd = Command[name]
        if cmd not in available:
            if self.strict:
                raise ValueError(
                    f"{self.username}: スクリプト {self._pos - 1} 番目の {name} は合法手でない "
                    f"(turn={battle.turn}, available={[c.name for c in available]})"
                )
            return available[0]
        return cmd


def build_pokemon(spec: dict[str, Any]) -> Pokemon:
    mon = Pokemon(
        spec["name"],
        gender=spec.get("gender", ""),
        nature=spec.get("nature", "まじめ"),
        level=spec.get("level", 50),
        ability_name=spec.get("ability", ""),
        item_name=spec.get("item", ""),
        move_names=spec.get("moves"),
        tera_type=spec.get("tera_type"),
    )
    if "evs" in spec:
        mon.set_evs(spec["evs"])
    if "ivs" in spec:
        mon.set_ivs(spec["ivs"])
    return mon


def build_battle(scenario: dict[str, Any], strict: bool = True) -> Battle:
    players = []
    for i, (team, script) in enumerate(zip(scenario["teams"], scenario["commands"])):
        ply = ScriptedPlayer(f"P{i}", script, strict=strict)
        for spec in team:
            ply.team.append(build_pokemon(spec))
        players.append(ply)
    return Battle(*players, seed=scenario["seed"], **scenario.get("battle_kwargs", {}))


def run_jpoke(scenario: dict[str, Any], strict: bool = True) -> list[Snapshot]:
    """シナリオを jpoke で実行し、開始直後 (turn 0) と各 step 後の正規化状態を返す。"""
    battle = build_battle(scenario, strict=strict)
    battle.start()
    snaps = [snapshot_from_jpoke(battle, 0)]
    seen = len(battle.event_logger.logs)
    max_turns = scenario.get("max_turns", 50)
    while battle.can_continue(max_turns):
        battle.step()
        snaps.append(snapshot_from_jpoke(battle, seen))
        seen = len(battle.event_logger.logs)
    return snaps


def dumps(snaps: list[Snapshot]) -> str:
    return json.dumps(snaps, ensure_ascii=False, indent=1)
