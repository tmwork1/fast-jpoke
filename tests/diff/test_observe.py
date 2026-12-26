"""観測 (`build_observation`) の jpoke vs fast_jpoke 差分テスト (S4-OBS, PHASE4_5 §1.5)。

方策呼び出し (行動選択・瀕死交代・割り込み交代) のたびに、その席の観測の状態ダンプを両側で取って比べる:
- 観測固有の情報: 相手の mask (性格まじめ・努力値 0 + keep_ratio・テラタイプ・特性/本来の特性・道具・技と
  pre_transform_moves の公開分への絞り込み)、`selected`、`_mask_command` (予約クリア・required・
  last_available の技添字再マップ)、observer / from_observation / snapshot フラグ、seed / reseed_count、
  rng と decision_rng の状態 (decision_rng は本体と共有 = 同じ状態)。
- 観測上の `available_commands` (自席はライブ計算 = 特性・道具ハンドラの登録付替えの検証、相手は snapshot)。
  "policy" は fj の `policy_commands` (観測を省略する近道) が方策に見せた合法手で、jpoke の観測上の自席の合法手と比べる。
- 継続 ("cont"): 観測の複製を両席の合法手の先頭で 1 step 進めた結果 (相手席の代役 = 合法手の先頭、
  自席の割り込みも先頭)。from_observation の交代補完・マスク後のハンドラ登録・ターン途中 step
  (InvalidCommand) を含む。

fj 側は `fast_jpoke._native.run_observe_scenario` (crates/fj-py/src/diff.rs, ダンプ本体は
`Battle::obs_diff_dump` crates/fj-core/src/engine/observe.rs)。
ファジング件数は `FJ_FUZZ_N` (既定 5)。
"""
from __future__ import annotations

import json
import os
from typing import Any

import pytest

from tests.diff.fj_runner import is_unimplemented, native
from tests.diff.jpoke_runner import ScriptedPlayer, apply_obs_estimates, apply_setup, build_pokemon
from tests.diff.jpoke_hooks import install_recording_random
from tests.diff.normalize import _diff, snapshot_from_jpoke
from tests.diff.scenario import list_scenarios, load_scenario, normalize_scenario, to_json
from tests.diff.scenario_gen import random_scenario, random_scenario_champ, random_scenario_ext, random_scenario_state, random_scenario_types

_S = int(os.environ.get("FJ_FUZZ_START", "0"))
_FUZZ_RANGE = range(_S, _S + int(os.environ.get("FJ_FUZZ_N", "5")))


def _has_native() -> bool:
    mod = native()
    return mod is not None and hasattr(mod, "run_observe_scenario")


pytestmark = pytest.mark.skipif(not _has_native(), reason="fast_jpoke._native.run_observe_scenario が無い")


# ---------------------------------------------------------------- jpoke 側ダンプ

def _rng_fp(r) -> dict[str, int]:
    import struct
    import zlib
    st = r.getstate()[1]
    return {"index": st[-1], "crc32": zlib.crc32(struct.pack("<624I", *st[:-1]))}


def _names(cmds) -> list[str]:
    return [c.name for c in cmds]


def _slots(moves) -> list[list[Any]]:
    return [[m.base_name, m.pp, m.revealed] for m in moves]


def _mon(m) -> dict[str, Any]:
    pre = m.pre_transform_moves
    return {
        "species": m.name,
        "revealed": m.revealed,
        "hp": m.hp,
        "max_hp": m.max_hp,
        "stats": list(m._stats),
        "nature": m.nature,
        "evs": list(m._evs),
        "ivs": list(m._ivs),
        "tera_type": m.tera_type,
        "tera": m.is_terastallized,
        "ailment": m.ailment.name or None,
        "boosts": list(m.boosts.values()),
        "volatiles": list(m.volatiles.keys()),
        "ability": m.ability.base_name,
        "ability_enabled": m.ability.enabled,
        "ability_revealed": m.ability.revealed,
        "ability_activated": m.ability.activated_since_switch_in,
        "ability_count": m.ability.count,
        "times_hit": m.times_hit,
        "types": list(m.types),
        "base_ability": m.base_ability,
        "item": m.item.base_name,
        "item_revealed": m.item.revealed,
        "moves": _slots(m.moves),
        "pre_transform_moves": None if pre is None else _slots(pre),
    }


def obs_dump_jpoke(obs) -> dict[str, Any]:
    """`Battle::obs_diff_dump` と同形。最後に両席の available_commands を計算する。"""
    sides = []
    for st in obs.states:
        sides.append({
            "active": st.active_index,
            "selected": list(st.selected_indexes),
            "reserved": _names(st.reserved_commands),
            "required": st.required_command_type,
            "last_available": _names(st.last_available_commands),
            "team": [_mon(m) for m in st.team],
        })
    return {
        "turn": obs.turn,
        "phase": obs.phase,
        "observer": obs.observer_index,
        "from_observation": obs.from_observation,
        "use_command_snapshot": obs._use_command_snapshot,
        "seed": obs.seed,
        "reseed_count": obs._reseed_count,
        "rng": _rng_fp(obs.random),
        "decision_rng": _rng_fp(obs.decision_random),
        "sides": sides,
        "available": [_names(obs.available_commands(p)) for p in obs.players],
    }


class ObservingPlayer(ScriptedPlayer):
    """ScriptedPlayer + 方策呼び出しごとに観測ダンプ・継続 step を記録。"""

    def __init__(self, name: str, script: list[str], strict: bool, records: list):
        super().__init__(name, script, strict)
        self.records = records
        self._frozen = False

    def choose_command(self, battle):
        if self._frozen:
            # 継続 step 内の自席の割り込み: 合法手の先頭 (スクリプトを消費しない)
            return battle.available_commands(self)[0]
        seat = battle.index_of(self)
        cont = battle.copy()
        dump = obs_dump_jpoke(battle)
        self.records.append({"seat": seat, "policy": dump["available"][seat], "obs": dump,
                             "cont": self._cont(cont, seat, dump)})
        return super().choose_command(battle)

    def _cont(self, b, seat: int, dump: dict[str, Any]):
        a0, a1 = dump["available"]
        if not a0 or not a1:
            return None
        from jpoke import Command
        cmds = {b.players[0]: Command[a0[0]], b.players[1]: Command[a1[0]]}
        # 割り込み交代待ちからの再開 step は先に絞り込み、捨てたコマンドは検証しない (Battle.step と同じ)
        kept = cmds if b.is_new_turn() else b._filter_resume_commands(cmds)
        for i, p in enumerate(b.players):
            if not b.command_manager.validate_command_at(i, kept.get(p)):
                return {"invalid": i}
        n = len(b.event_logger.logs)
        self._frozen = True
        try:
            b.step(cmds)
        finally:
            self._frozen = False
        snap = snapshot_from_jpoke(b, n)
        return {"snap": snap, "dump": obs_dump_jpoke(b)}


def run_observe_jpoke(scenario: dict[str, Any]) -> list[dict[str, Any]]:
    from jpoke import Battle
    scenario = normalize_scenario(scenario)
    records: list = []
    players = []
    for i, (team, script) in enumerate(zip(scenario["teams"], scenario["commands"])):
        ply = ObservingPlayer(f"P{i}", script, scenario["strict"], records)
        for spec in team:
            ply.team.append(build_pokemon(spec))
        players.append(ply)
    battle = Battle(*players, seed=scenario["seed"], **scenario["options"])
    apply_obs_estimates(battle, scenario)
    install_recording_random(battle)
    battle.start()
    apply_setup(battle, scenario)
    max_turns = scenario["max_turns"]
    while battle.can_continue(max_turns):
        battle.step()
    return records


def run_observe_fj(scenario: dict[str, Any]) -> list[dict[str, Any]]:
    return json.loads(native().run_observe_scenario(to_json(scenario)))


def first_obs_divergence(a: list, b: list) -> str | None:
    for i, (x, y) in enumerate(zip(a, b)):
        d = _diff(x, y, "")
        if d:
            return f"record[{i}] seat={x.get('seat')} turn={x['obs']['turn']} phase={x['obs']['phase']}: {d}"
    if len(a) != len(b):
        return f"レコード数が異なる: jpoke={len(a)}, fj={len(b)}"
    return None


def _check(scenario):
    expected = run_observe_jpoke(scenario)
    try:
        actual = run_observe_fj(scenario)
    except BaseException as e:  # PanicException は BaseException 派生
        if is_unimplemented(e):
            pytest.xfail(f"fj-core 未実装: {str(e).splitlines()[0][:200]}")
        raise
    assert expected, "方策呼び出しが 1 回も無い"
    d = first_obs_divergence(expected, actual)
    assert d is None, f"{scenario.get('name', '')}: {d}"


# ---------------------------------------------------------------- テスト

@pytest.mark.parametrize("path", list_scenarios(), ids=lambda p: p.stem)
def test_observe_fixed(path):
    _check(load_scenario(path))


@pytest.mark.parametrize("seed", _FUZZ_RANGE)
def test_observe_fuzz(seed):
    _check(random_scenario(seed, max_turns=10))


@pytest.mark.parametrize("seed", _FUZZ_RANGE)
def test_observe_fuzz_ext(seed):
    _check(random_scenario_ext(seed, max_turns=15))


@pytest.mark.parametrize("seed", _FUZZ_RANGE)
def test_observe_fuzz_champ(seed):
    _check(random_scenario_champ(seed, max_turns=20))


@pytest.mark.parametrize("seed", _FUZZ_RANGE)
def test_observe_fuzz_types(seed):
    _check(random_scenario_types(seed))


@pytest.mark.slow
@pytest.mark.parametrize("seed", range(2000, 2100))
def test_observe_fuzz_many(seed):
    _check(random_scenario_ext(seed))
    _check(random_scenario_champ(seed))


@pytest.mark.parametrize("seed", _FUZZ_RANGE)
def test_observe_fuzz_state(seed):
    _check(random_scenario_state(seed))
