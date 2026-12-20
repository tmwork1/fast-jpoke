"""bot 方策 (sim_eval の BotPolicyPlayer) の縮約参照実装 — jpoke 上で動かす A/B のオラクル。

由来: poke-champ-bot `src/poke_champ_bot/` @ d5589d2 (8caf032 でも該当部分は同一)。bot を import せず、
該当部分を縮約コピーする (bot の venv・設定に依存させないため)。変えた点は各関数の docstring に書く。

- `fill_from_belief`            ← party/sim_eval.py:379-430 (索引 `by` を引数で受ける)
- `RefBotPlayer`                ← party/sim_eval.py:440-503 (BotPolicyPlayer。トレース記録を追加)
- `switch_risks`                ← decision.py:331-354 (`_switch_risks`)
- `penalize`                    ← decision.py:416-424 (`penalize_risky_switches`。減点を引数に)
- `best`                        ← decision.py:427-456 (`_best`。MEGA_BONUS を引数に)
- `move_value`, ABILITY_IMMUNE  ← decision.py:541-561 (`_move_value`, `_ABILITY_IMMUNE`)
- `types_of`                    ← decision.py:644-648 + battle_state.py:131 (`_types` / `resolve_species`)
- `play_ref`                    ← party/sim_eval.py:553-586 (`JpokeSimulator.play`。選出・信念は引数)

fast-jpoke 側は `fj_search::policy` / `fj_search::sim_eval` (PHASE4_5 §1.3-1.4, §2.6)。
"""
from __future__ import annotations

import re
from collections.abc import Mapping, Sequence
from typing import Any

from jpoke import POKEDEX, Ability, Battle, Item, Move, get_type_effectiveness
from jpoke.data.megaevol import MEGA_STONES
from jpoke.data.move import MOVES
from jpoke.players import MinimaxPlayer

SWITCH_OHKO_PENALTY = 3.0   # decision.py:51
MEGA_BONUS = 0.15           # decision.py:52
ABILITY_IMMUNE = {"ふゆう": "じめん", "もらいび": "ほのお", "ちょすい": "みず", "かんそうはだ": "みず",
                  "ひらいしん": "でんき", "ちくでん": "でんき", "でんきエンジン": "でんき",
                  "そうしょく": "くさ", "よびみず": "みず"}
BOT_KINDS = ("MOVE", "MEGAEVOL", "SWITCH", "STRUGGLE", "FORCED")   # party/sim_eval.py:500

Spec = Mapping[str, Any]   # bot PokemonBuild.to_kwargs() 形: name, nature, ability, item, moves, evs


def mega_name(species: str, item: str) -> str:
    """decision.py:243-244 `_mega_name`。"""
    return MEGA_STONES.get(item, {}).get(species, species)


def build_by(belief: Sequence[Spec]) -> dict[str, Spec]:
    """party/sim_eval.py:389-393: 信念の索引 (メガ名でも引ける)。"""
    by: dict[str, Spec] = {}
    for b in belief:
        by[b["name"]] = b
        if b.get("item"):
            by.setdefault(mega_name(b["name"], b["item"]), b)
    return by


def fill_from_belief(battle, opponent, by: Mapping[str, Spec]) -> None:
    """party/sim_eval.py:379-430。縮約: `by` を構築済みで受け取る。b.species → b["name"] 等の dict 参照。"""
    try:
        active = battle.get_active(opponent)
    except Exception:   # noqa: BLE001
        active = None
    for mon in battle.get_team(opponent):
        b = by.get(mon.name)
        if b is None:
            continue
        is_active = mon is active
        have = {mv.name for mv in mon.moves}
        for name in b.get("moves") or []:
            if len(mon.moves) >= 4:
                break
            if name not in have:
                mv = Move(name)
                mv.revealed = False
                mon.moves.append(mv)
                have.add(name)
        item, ability = b.get("item") or "", b.get("ability") or ""
        if item and not mon.item.revealed and mon.item.name != item:
            if is_active:
                mon.item.unregister_handlers(battle.events, mon)
            mon.item = Item(item)
            mon.item.revealed = False
            if is_active:
                mon.item.register_handlers(battle.events, mon)
        if ability and not mon.ability.revealed and mon.ability.name != ability:
            if is_active:
                mon.ability.unregister_handlers(battle.events, mon)
            mon.ability = Ability(ability)
            mon.ability.revealed = False
            if is_active:
                mon.ability.register_handlers(battle.events, mon)
            if not mon.base_ability:
                mon.base_ability = ability
        mon.set_nature(b.get("nature") or "まじめ", hp_policy="keep_ratio")
        if b.get("evs"):
            mon.set_evs(dict(b["evs"]), hp_policy="keep_ratio")


def switch_risks(battle, me, opp, sel: Sequence[int]) -> dict[int, float]:
    """decision.py:331-354 (ログ出力のみ削除)。"""
    risks: dict[int, float] = {}
    attacker = battle.get_active(opp)
    my_active = battle.get_active(me)
    for i in sel:
        mon = battle.get_team(me)[i]
        if mon is my_active or mon.hp <= 0:
            continue
        try:
            dmg = 0
            for mv in attacker.moves:
                if mv.data.category == "status" or not mv.data.power:
                    continue
                dmg = max(dmg, max(battle.calc_damages(attacker, mon, mv)))
            r = dmg / mon.hp
            if r >= 1.0 and mon.hp >= mon.max_hp and (getattr(mon.item, "name", mon.item) == "きあいのタスキ"
                                                  or getattr(mon.ability, "name", mon.ability) == "がんじょう"):
                r = 0.99
            risks[i] = r
        except Exception:   # noqa: BLE001
            pass
    return risks


def penalize(scores: dict, risks: Mapping[int, float], penalty: float = SWITCH_OHKO_PENALTY) -> dict:
    """decision.py:416-424 (SWITCH_OHKO_PENALTY を引数に)。"""
    out = {}
    for cmd, sc in scores.items():
        kind, _, idx = cmd.name.partition("_")
        if kind == "SWITCH" and idx.isdigit() and risks.get(int(idx), 0.0) >= 1.0 \
                and sc not in (float("inf"), float("-inf")):
            sc -= penalty
        out[cmd] = sc
    return out


def best(scores: dict, kinds: tuple[str, ...], tiebreak: Mapping[str, float] | None = None,
         mega_bonus: float = MEGA_BONUS):
    """decision.py:427-456 (MEGA_BONUS を引数に)。"""
    def heur_of(kind: str, idx: str) -> float:
        return (tiebreak or {}).get(idx, 0.0) if kind in ("MOVE", "MEGAEVOL") else -1.0

    def invalid(kind: str, idx: str) -> bool:
        return (kind in ("MOVE", "MEGAEVOL") and bool(tiebreak) and idx in tiebreak
                and tiebreak[idx] == 0.0)

    cands = [(cmd, sc) for cmd, sc in scores.items() if cmd.name.partition("_")[0] in kinds]
    ok = [(c, sc) for c, sc in cands if not invalid(c.name.partition("_")[0], c.name.partition("_")[2])]
    pool = ok or cands
    if pool and all(sc == float("-inf") for _, sc in pool):
        atk = [(c, sc) for c, sc in pool if c.name.partition("_")[0] in ("MOVE", "MEGAEVOL")
               and heur_of("MOVE", c.name.partition("_")[2]) > 0.05]
        pool = atk or pool
    best_, best_key = None, None
    for cmd, sc in pool:
        kind, _, idx = cmd.name.partition("_")
        mega = kind == "MEGAEVOL"
        key = (sc + (mega_bonus if mega else 0.0), heur_of(kind, idx), mega)
        if best_ is None or key > best_key:
            best_, best_key = (cmd, sc), key
    return best_


def resolve_species(name: str) -> str:
    """battle_state.py:131-150 の縮約 (完全一致 → 括弧除去 → `base(` 前方一致 → そのまま。警告なし)。"""
    if name in POKEDEX:
        return name
    base = re.sub(r"\(.*\)$", "", name)
    if base in POKEDEX:
        return base
    for key in POKEDEX:
        if key.startswith(base + "("):
            return key
    return name


def types_of(species: str) -> list[str]:
    """decision.py:644-648 `_types`。"""
    try:
        return list(POKEDEX[resolve_species(species)].types)
    except KeyError:
        return []


def move_value(build: Spec, slot: int, target_types: list[str], pp: int | None = None,
               target_ability: str | None = None) -> float:
    """decision.py:546-561 `_move_value` (build は to_kwargs 形の dict)。"""
    moves = list(build.get("moves") or [])
    if slot >= len(moves):
        return -1.0
    mv = MOVES.get(moves[slot])
    if mv is None or (pp is not None and pp <= 0):
        return -1.0
    if not mv.power or mv.category == "status":
        return 0.01
    eff = get_type_effectiveness(mv.type, target_types) if target_types else 1.0
    if target_ability and ABILITY_IMMUNE.get(target_ability) == mv.type:
        return 0.0
    stab = 1.5 if mv.type in types_of(build["name"]) else 1.0
    acc = (mv.accuracy or 100) / 100 if isinstance(getattr(mv, "accuracy", None), (int, float)) else 1.0
    return mv.power * stab * eff * acc / 90.0


class RefBotPlayer(MinimaxPlayer):
    """party/sim_eval.py:445-503 BotPolicyPlayer の縮約。

    変更点: builds は to_kwargs 形 dict、信念は索引 `by` (None = 信念なし)、`trace` に毎判断
    `(turn, seat, scores, cmd)` を追記 (scores は `_best` に渡した値。fallback は空 dict)。
    """

    def __init__(self, name: str, builds: Sequence[Spec], sel: list[int],
                 by: Mapping[str, Spec] | None, bot_policy: bool = True,
                 trace: list | None = None):
        super().__init__(name, max_plies=1)
        self.builds, self.sel, self.by, self.bot_policy = list(builds), sel, by, bot_policy
        self.top_calls = 0
        self.blind_calls = 0
        self.trace = trace
        for b in self.builds:
            self.add_pokemon(**b)

    def choose_selection(self, battle) -> list[int]:
        return self.sel

    def configure_sim(self, sim) -> None:
        sim.option.damage_roll = "average"
        sim.option.accuracy_fix_threshold = 1

    def _has_estimate_opponent(self) -> bool:
        return self.by is not None

    def estimate_opponent_team(self, battle) -> None:
        if self.by is not None:
            fill_from_belief(battle, battle.opponent(self), self.by)

    def _tiebreak(self, battle, opp) -> dict[str, float]:
        try:
            me = battle.get_active(self)
            build = self.builds[battle.get_team(self).index(me)]
            target = battle.get_active(opp)
            ab = target.ability.name if target.ability.revealed and target.ability.name else None
            types = types_of(target.name)
            return {str(k): move_value(build, k, types, mv.pp, ab) for k, mv in enumerate(me.moves)}
        except Exception:   # noqa: BLE001
            return {}

    def _record(self, battle, scores: dict, cmd) -> None:
        if self.trace is not None:
            self.trace.append((battle.turn, battle.index_of(self), dict(scores), cmd))

    def choose_command(self, battle):
        if self._searching:
            return self.fallback(battle)
        self.top_calls += 1
        if not self.bot_policy:
            # TreeSearchPlayer.choose_command → _best_command のトップ経路 (トレースのため展開)
            self._searching = True
            self.nodes_expanded = 0
            try:
                my, opp_cmds = self._toplevel_commands(battle)
                if not my or not opp_cmds:
                    cmd = self.fallback(battle)
                    self._record(battle, {}, cmd)
                    return cmd
                scores = self._score_commands(battle, my, battle.opponent(self), opp_cmds,
                                              self.max_plies, respect_node_limit=True)
                cmd, best_score = my[0], float("-inf")
                for c, s in scores.items():
                    if s > best_score:
                        cmd, best_score = c, s
                self._record(battle, scores, cmd)
                return cmd
            finally:
                self._searching = False
        self._searching = True
        try:
            scores = self.evaluate_commands(battle)
            if not scores:
                self.blind_calls += 1
                cmd = self.fallback(battle)
                self._record(battle, {}, cmd)
                return cmd
            opp = battle.opponent(self)
            if battle.phase == "action":
                risks = switch_risks(battle, self, opp, list(battle.player_states[self].selected_indexes))
                scores = penalize(scores, risks)
            b = best(scores, BOT_KINDS, self._tiebreak(battle, opp))
            cmd = b[0] if b else self.fallback(battle)
            self._record(battle, scores, cmd)
            return cmd
        finally:
            self._searching = False


def play_ref(team0: Sequence[Spec], team1: Sequence[Spec], sel0: list[int], sel1: list[int],
             by0: Mapping[str, Spec] | None, by1: Mapping[str, Spec] | None, seed: int,
             *, kind0: str = "bot", kind1: str = "bot", max_turns: int = 100) -> dict:
    """party/sim_eval.py:553-586 の 1 戦 (席順。選出・信念は引数)。"""
    trace: list = []
    p0 = RefBotPlayer("p0", team0, sel0, by0, kind0 == "bot", trace)
    p1 = RefBotPlayer("p1", team1, sel1, by1, kind1 == "bot", trace)
    battle = Battle(p0, p1, seed=seed, n_selected=3, terastal=False, mega_evolution=True)
    battle.play_out(max_turns=max_turns)
    winner = None if battle.winner is None else (0 if battle.winner is p0 else 1)
    return {
        "winner": winner,
        "turns": battle.turn,
        "top_calls": (p0.top_calls, p1.top_calls),
        "blind_calls": (p0.blind_calls, p1.blind_calls),
        "trace": [(t, s, [(c.name, v) for c, v in sc.items()], c.name) for t, s, sc, c in trace],
    }
