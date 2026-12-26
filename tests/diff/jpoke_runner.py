"""差分テスト用: jpoke (オラクル) 側の対戦実行と正規化状態ダンプ。

jpoke 本体は変更せず、公開 API (`Battle.start/step`, `Player`) と `battle.random` の
差し替え (`jpoke_hooks.RecordingRandom`) だけで動かす。シナリオ形式は `scenario.py`。
fast_jpoke 側は `fj_runner.run_fast_jpoke`、比較は `normalize.find_divergence`。
"""
from __future__ import annotations

import json
from typing import Any

from jpoke import Battle, Command, Player, Pokemon

from .jpoke_hooks import install_recording_random, rng_fingerprint
from .normalize import Snapshot, snapshot_from_jpoke
from .scenario import normalize_scenario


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


def build_battle(scenario: dict[str, Any], strict: bool | None = None) -> Battle:
    scenario = normalize_scenario(scenario)
    if strict is None:
        strict = scenario["strict"]
    players = []
    for i, (team, script) in enumerate(zip(scenario["teams"], scenario["commands"])):
        ply = ScriptedPlayer(f"P{i}", script, strict=strict)
        for spec in team:
            ply.team.append(build_pokemon(spec))
        players.append(ply)
    battle = Battle(*players, seed=scenario["seed"], **scenario["options"])
    apply_obs_estimates(battle, scenario)
    return battle


def apply_obs_estimates(battle: Battle, scenario: dict[str, Any]) -> None:
    """シナリオの `obs_estimates` を `Battle.set_observation_estimates` で登録する。"""
    from jpoke import ObservationEstimate
    for seat, est in enumerate(scenario.get("obs_estimates") or [None, None]):
        if est:
            battle.set_observation_estimates(
                battle.players[seat], {int(k): ObservationEstimate(**v) for k, v in est.items()})


def apply_setup(battle: Battle, scenario: dict[str, Any]) -> None:
    """シナリオの `setup` (開始直後の盤面設定) を場の個体に適用する。"""
    for seat, s in enumerate(scenario.get("setup") or [None, None]):
        if not s:
            continue
        mon = battle.states[seat].active
        if "ailment" in s:
            battle.set_ailment(mon, force=True, **s["ailment"])
        for name, count, amount in s.get("side", ()):
            battle.activate_side_field(battle.players[seat], name, count, amount=amount)
        if "last_move" in s:
            battle.set_last_move(mon, s["last_move"]["name"], succeeded=s["last_move"].get("succeeded", True))
        for v in s.get("volatiles", ()):
            kw = {k: x for k, x in v.items() if k != "bind_band"}
            battle.set_volatile(mon, source=battle.foe(mon), bind_damage_ratio=1/6 if v.get("bind_band") else 1/8, **kw)
        if "types" in s:
            battle.set_type_override(mon, s["types"])
        if "ability_activated" in s:
            battle.set_ability_activated(mon, s["ability_activated"])
        if "fainted_count" in s:
            battle.set_fainted_count(battle.players[seat], s["fainted_count"])
        if "ability_count" in s:
            battle.set_ability_count(mon, s["ability_count"])
        if "times_hit" in s:
            battle.set_times_hit(mon, s["times_hit"])


def run_jpoke(scenario: dict[str, Any], strict: bool | None = None,
              rng_trace: list | None = None) -> list[Snapshot]:
    """シナリオを jpoke で実行し、開始直後 (turn 0) と各 step 後の正規化状態を返す。

    各スナップショットに `battle.random` の指紋 ("rng") を付ける。`rng_trace` にリストを渡すと
    RNG 呼び出しトレース `(snap添字, method, args, result, draws_before)` を追記する。
    """
    scenario = normalize_scenario(scenario)
    battle = build_battle(scenario, strict=strict)
    rr = install_recording_random(battle, trace=rng_trace is not None)

    def flush_trace(i: int) -> None:
        if rng_trace is not None:
            rng_trace.extend((i, *t) for t in rr.trace)
            rr.trace.clear()

    battle.start()
    apply_setup(battle, scenario)
    flush_trace(0)
    snaps = [snapshot_from_jpoke(battle, 0, rng_fingerprint(rr))]
    seen = len(battle.event_logger.logs)
    max_turns = scenario["max_turns"]
    while battle.can_continue(max_turns):
        battle.step()
        flush_trace(len(snaps))
        snaps.append(snapshot_from_jpoke(battle, seen, rng_fingerprint(rr)))
        seen = len(battle.event_logger.logs)
    return snaps


def dumps(snaps: list[Snapshot]) -> str:
    return json.dumps(snaps, ensure_ascii=False, indent=1)
