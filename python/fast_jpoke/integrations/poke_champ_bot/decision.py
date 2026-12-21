"""bot `decision.py` の探索 (`_probe`) を fast_jpoke で行う差し替え。

`probe(state, own_team, builds, *, lead, max_depth, time_limit, growth, risks_out)` は bot `decision._probe`
(decision.py:364-408、bot d5589d2 / 119e8b3 で同一) と同じ引数・戻り値 (`{Command: score}`、挿入順 = 合法手順)。
前処理 (想定選出・kwargs・同期値) は bot と同じ規則を fast_jpoke のデータで行い、探索は `fj.Battle.probe`
(反復深化・入れ子の割り込み交代 = Nested・相手の応手の集約・葉の補正) に任せる。

TUNABLE (SWITCH_OHKO_PENALTY 以外の探索系: DEFAULT_GROWTH, OPP_WORST_WEIGHT, WIN_VALUE, ACTION_MAX_DEPTH, EVAL_*, OBS_*, FV_*)
は呼び出しごとに bot の `decision` モジュールの現在値を読む (config/algorithm.json・`apply_params` が効く)。
bot が import できない環境では bot の既定値を使う。

`choose_action` / `choose_switch` は bot の同名関数 (:468-518) を `probe` で動かす版。後処理
(`penalize_risky_switches` / `_best` / `_move_values` / `_to_action` / `Action`) は bot のものをそのまま呼ぶ (bot が必要)。
"""
from __future__ import annotations

import itertools
import math
from collections.abc import Mapping, Sequence
from typing import Any

import fast_jpoke as fj
from fast_jpoke.integrations.poke_champ_bot._bot import bot_module, try_bot_module
from fast_jpoke.integrations.poke_champ_bot.mega import mega_name

__all__ = ["N_SELECTED", "DEFAULTS", "SUPPORTED", "FV_KEYS", "tunables", "search_config", "build_battle", "register_obs_estimates",
           "probe", "probe_result", "choose_action", "choose_switch"]

N_SELECTED = 3
_MAX_MOVES = 4
_FALLBACK_MOVE = "たいあたり"

# bot decision.py の TUNABLE のうち探索・後処理が使うものの既定値 (bot が import できないとき用)
DEFAULTS: dict[str, float] = {
    "SWITCH_OHKO_PENALTY": 3.0, "MEGA_BONUS": 0.15, "DEFAULT_GROWTH": 100.0, "OPP_WORST_WEIGHT": 1.0,
    "WIN_VALUE": 100.0, "ACTION_MAX_DEPTH": 2, "EVAL_BOOST_W": 0.0, "EVAL_STATUS_W": 0.0,
    "OBS_FULL_LINEUP": 0.0, "OBS_KEEP_STATS": 0.0,
    # 状態ベースの将来価値 Φ (bot future_value.py @ ffaa10f、fj_search::future_value)。FV_W = 0 で無効 (従来とビット一致)
    "FV_W": 0.0, "FV_HORIZON": 3.0, "FV_BOOST_W": 1.0, "FV_STATUS_W": 1.0, "FV_YAWN_W": 1.0, "FV_YAWN_STAY": 0.5,
    "FV_HAZARD_W": 1.0, "FV_HAZARD_SWITCHES": 1.0, "FV_SCREEN_W": 1.0, "FV_TAUNT_W": 1.0, "FV_SPEED_VALUE": 0.5,
    "FV_COUNTER_DISC": 0.5, "FV_ALIVE_W": 0.0,
    # 同時手番の均衡 (bot root_solver.py)。ROOT_INNER != 0 なら内部ノードの値を混合均衡で決める (既定 0 = 従来と同じ)
    "ROOT_INNER": 0.0, "ROOT_SIG_K": 1.5, "ROOT_WORST_W": 0.0,
    # 学習した価値関数 (fj_search::value_net)。VF_W = 0 で無効。重みは bot decision.VF_DIR / f"vf{VF_MODEL}.txt"
    "VF_W": 0.0, "VF_MODEL": 0.0,
}
FV_KEYS = ("FV_HORIZON", "FV_BOOST_W", "FV_STATUS_W", "FV_YAWN_W", "FV_YAWN_STAY", "FV_HAZARD_W", "FV_HAZARD_SWITCHES",
           "FV_SCREEN_W", "FV_TAUNT_W", "FV_SPEED_VALUE", "FV_COUNTER_DISC", "FV_ALIVE_W")
# bot `decision._fast_unsupported` が見る「fast_jpoke が対応している jpoke 専用の TUNABLE」(DEFAULTS にもある)
SUPPORTED = ("OBS_FULL_LINEUP", "OBS_KEEP_STATS", "FV_W", *FV_KEYS, "ROOT_MATRIX", "ROOT_INNER", "PRUNE", "ROOT_ADJ", "VF_W", "VF_MODEL")

# 内部ノードの αβ 枝刈り (根の評価値・利得行列は枝刈りなしとビット一致。探索ノード数だけ減る)
PRUNE = False


def tunables() -> dict[str, float]:
    """bot `decision` の現在値 (無ければ DEFAULTS)。"""
    dec = try_bot_module("decision")
    if dec is None:
        return dict(DEFAULTS)
    return {k: getattr(dec, k, v) for k, v in DEFAULTS.items()}


def _command_cls():
    """scores のキーの型: bot が import できれば bot が使う jpoke `Command` (dict を bot の後処理へそのまま渡せる)、
    無ければ `fast_jpoke.compat.Command` (名前・値は同じ)。"""
    dec = try_bot_module("decision")
    if dec is not None and hasattr(dec, "Command"):
        return dec.Command
    from fast_jpoke.compat import Command
    return Command


def _vf_path(p: Mapping[str, float]) -> str | None:
    """学習した価値関数の重みファイル (VF_W = 0 なら None)。場所は bot `decision.VF_DIR`。"""
    if not p["VF_W"]:
        return None
    dec = try_bot_module("decision")
    if dec is None or not hasattr(dec, "VF_DIR"):
        raise ValueError("VF_W != 0 には bot decision.VF_DIR が必要")
    return str(dec.VF_DIR / f"vf{int(p['VF_MODEL'])}.txt")


def search_config(*, max_depth: int, time_limit: float | None, growth: float | None,
                  params: Mapping[str, float] | None = None, threads: int | None = None,
                  interrupt: str = "nested", collect_matrix: bool = False,
                  center: float = 0.0, prune: bool | None = None,
                  root_adj: Mapping[str, float] | None = None) -> Any:
    """bot `_ProbePlayer` (decision.py:125-202) の設定に相当する `fj.SearchConfig`。
    time_limit が None / inf なら締切なし (深さ固定の A/B 用)。"""
    p = tunables() if params is None else {**DEFAULTS, **params}
    tl = None if time_limit is None or math.isinf(time_limit) else float(time_limit)
    return fj.SearchConfig(
        max_depth=int(max_depth), time_limit=tl,
        growth=float(p["DEFAULT_GROWTH"] if growth is None else growth),
        damage_roll="average", accuracy_fix_threshold=1,
        opp_worst_weight=float(p["OPP_WORST_WEIGHT"]), win_value=float(p["WIN_VALUE"]),
        eval_boost_w=float(p["EVAL_BOOST_W"]), eval_status_w=float(p["EVAL_STATUS_W"]),
        interrupt=interrupt, threads=threads,
        fv_w=float(p["FV_W"]), fv_params={k: float(p[k]) for k in FV_KEYS},
        inner_nash_k=float(p["ROOT_SIG_K"]) if p["ROOT_INNER"] else None, inner_center=center, inner_worst_w=float(p["ROOT_WORST_W"]),
        collect_matrix=collect_matrix, prune=PRUNE if prune is None else prune,
        vf_w=float(p["VF_W"]), vf_path=_vf_path(p), root_adj=None if root_adj is None else dict(root_adj))


# --------------------------------------------------------------------------- 盤面の再構築 (bot と同じ規則)

def _kwargs(species: str, moves: Sequence[str], item: str, ability: str, nature: str,
            evs: Mapping[str, int] | None) -> dict:
    """bot `PokemonBuild.to_kwargs` (battle_state.py) と同じ形。"""
    kw: dict = dict(name=species, nature=nature, ability=ability, item=item, moves=list(moves))
    if evs:
        kw["evs"] = dict(evs)
    return kw


def _own_kwargs(build: Any, st: Any) -> dict:
    """bot `decision._own_kwargs` (:254-258)。"""
    kw = build.to_kwargs()
    if st.megaevolved:
        kw["name"] = mega_name(build.species, build.item)
    return kw


def _opponent_kwargs(st: Any, build: Any | None) -> dict:
    """bot `decision._opponent_kwargs` (:261-278)。build が None なら種族だけの型 (技なし → たいあたり)。"""
    b_moves = list(build.moves) if build is not None else []
    moves = list(dict.fromkeys(st.known_moves))[:_MAX_MOVES]
    for m in b_moves:
        if len(moves) >= _MAX_MOVES:
            break
        if m not in moves:
            moves.append(m)
    kw = _kwargs(
        fj.data.resolve_species(st.species), moves or [_FALLBACK_MOVE],
        st.item if st.item is not None else (build.item if build is not None else ""),
        st.ability if st.ability is not None else (build.ability if build is not None else ""),
        build.nature if build is not None else "まじめ",
        build.evs if build is not None else {},
    )
    if st.megaevolved:
        kw["name"] = mega_name(kw["name"], kw["item"])
    return kw


def _opponent_lineup(state: Any, builds: Mapping[str, Any]) -> list[tuple[Any, bool]]:
    """bot `decision._opponent_lineup` (:281-300)。補った個体は `OpponentMonState(sp)` (bot の型)。"""
    seen = list(state.opponent.seen)
    active = state.opponent.active
    if not seen:
        raise ValueError("opponent.seen が空です (場に出ている相手が必要)")
    order = [seen[active]] + [m for i, m in enumerate(seen) if i != active]
    lineup = [(m, False) for m in order[:N_SELECTED]]
    names = {m.species for m, _ in lineup}
    opp_cls = type(seen[0])
    for sp in itertools.chain(state.opponent.team_species, builds):
        if len(lineup) >= N_SELECTED:
            break
        if sp not in names and sp in builds:
            lineup.append((opp_cls(sp), True))
            names.add(sp)
    return lineup


def _scaled_hp(st: Any, max_hp: int) -> int:
    """bot `decision._scaled_hp` (:313-318)。"""
    if st.hp <= 0:
        return 0
    if st.max_hp and st.max_hp != max_hp:
        return max(1, round(st.hp * max_hp / st.max_hp))
    return st.hp


def _sync_mon(battle: Any, seat: int, idx: int, max_hp: int, hp: int, ailment: str) -> None:
    """bot `decision._sync_mon`: hp 直接代入 → 状態異常 (特性・持ち物・タイプの判定なしでそのまま)。"""
    hp = max(0, min(max_hp, hp))
    battle.set_hp(seat, idx, hp)
    if hp > 0 and ailment:
        battle.set_ailment(seat, idx, ailment, force=True)


def _sync_boosts(battle: Any, seat: int, states: Sequence[Any]) -> None:
    """bot `decision._sync_boosts`: 場の個体のランクを観測値そのものにする (観測に無い能力は 0)。
    start() の登場時特性や場の効果 (シード等) で動いた分を消すため、同期の最後に呼ぶ。"""
    idx = battle.active_index(seat)
    if idx is not None:
        battle.set_boosts(seat, idx, states[idx].boosts)


def _apply_field(battle: Any, state: Any) -> None:
    """bot `decision._apply_field` (:321-335)。各要素の失敗は握りつぶす (bot は warning ログ)。"""
    f = state.field
    steps = []
    if f.weather:
        steps.append(lambda: battle.set_weather(f.weather, f.weather_turns, overwrite=True))
    if f.terrain:
        steps.append(lambda: battle.set_terrain(f.terrain, f.terrain_turns, overwrite=True))
    steps += [(lambda n=n, c=c: battle.activate_side_field(0, n, c)) for n, c in f.own_side.items()]
    steps += [(lambda n=n, c=c: battle.activate_side_field(1, n, c)) for n, c in f.opponent_side.items()]
    steps += [(lambda n=n, c=c: battle.activate_global_field(n, c)) for n, c in f.global_fields.items()]
    for step in steps:
        try:
            step()
        except Exception:   # noqa: BLE001
            pass


def register_obs_estimates(battle: Any, opp_mons: Sequence[tuple[Any, Any | None]], *,
                           full_lineup: bool, keep_stats: bool) -> None:
    """bot `decision._register_obs_estimates` (bot 5f6f94b) と同じ規則で、席 0 の観測の推定値を登録する。
    ``opp_mons`` は相手チームの並び (`battle.team(1)` と同順、先頭 = 場) の (OpponentMonState, PokemonBuild | None)。
    - keep_stats: 推定型の性格・努力値を観測に残す (jpoke の観測は まじめ・努力値0 に隠す)。
    - full_lineup: HP が残る相手 (未登場の補った個体を含む) を観測の選出に残す (偽の確定勝ちを防ぐ)。"""
    if not (full_lineup or keep_stats):
        return
    est = {}
    for j, (st, b) in enumerate(opp_mons):
        kw: dict = {}
        if keep_stats and b is not None:
            kw.update(nature=b.nature, evs=dict(b.evs) if b.evs else None)
        if full_lineup and st.hp_ratio > 0:
            kw["selected"] = True
        if kw:
            est[j] = fj.ObservationEstimate(**kw)
    if est:
        battle.set_observation_estimates(0, est)


def build_battle(state: Any, own_team: Sequence[Any], builds: Mapping[str, Any], *,
                 lead: int | None, params: Mapping[str, float] | None = None,
                 estimates: Mapping[int, Any] | None = None) -> tuple[Any, list[int]]:
    """bot `_probe` の 1〜3 (:369-400): 同期済みの `fj.Battle` と自分の選出 `sel` (手持ち添字、先頭 = 場)。

    観測の推定値: ``estimates`` (`{相手 team の添字: ObservationEstimate}`。jpoke / fast_jpoke どちらの型でも可) を
    渡せばそれを登録する。None なら bot の `OBS_FULL_LINEUP` / `OBS_KEEP_STATS` (``params`` か bot の現在値。既定 0 = 登録
    しない) に従って `register_obs_estimates` で作る (bot `_register_obs_estimates` と同じ)。"""
    own = state.own
    lead = own.active if lead is None else lead
    sel = [lead] + [i for i in own.selected if i != lead]

    lineup = _opponent_lineup(state, builds)
    n_sel = min(N_SELECTED, len(sel), len(lineup))
    if len(sel) > n_sel:
        rest = sorted(sel[1:], key=lambda i: own.mons[i].fainted)
        sel = [sel[0]] + rest[: n_sel - 1]

    team0 = [_own_kwargs(b, st) for b, st in zip(own_team, own.mons)]
    team1 = [_opponent_kwargs(st, builds.get(st.species)) for st, _ in lineup[:n_sel]]
    battle = fj.Battle(team0, team1, seed=0, terastal=False, mega_evolution=True, open_sheet=True,
                       n_selected=n_sel)
    battle.start((sel, list(range(n_sel))))

    mons0 = battle.team(0)
    for i in sel:
        m, st = mons0[i], own.mons[i]
        _sync_mon(battle, 0, i, m["max_hp"], _scaled_hp(st, m["max_hp"]), st.ailment)
        for slot, (_mv, pp) in enumerate(zip(m["moves"], st.pp)):
            if pp is not None:
                battle.set_pp(0, i, slot, pp)
    mons1 = battle.team(1)
    for j, (m, (st, _)) in enumerate(zip(mons1, lineup[:n_sel])):
        hp = 0 if st.hp_ratio <= 0 else max(1, round(m["max_hp"] * min(1.0, st.hp_ratio)))
        _sync_mon(battle, 1, j, m["max_hp"], hp, st.ailment)
    _apply_field(battle, state)
    _sync_boosts(battle, 0, own.mons)
    _sync_boosts(battle, 1, [st for st, _ in lineup])
    if estimates is not None:
        battle.set_observation_estimates(0, estimates)
    else:
        p = tunables() if params is None else {**DEFAULTS, **params}
        register_obs_estimates(battle, [(st, builds.get(st.species)) for st, _ in lineup[:n_sel]],
                               full_lineup=bool(p["OBS_FULL_LINEUP"]), keep_stats=bool(p["OBS_KEEP_STATS"]))
    return battle, sel


def probe_result(state: Any, own_team: Sequence[Any], builds: Mapping[str, Any], *, lead: int | None,
                 max_depth: int, time_limit: float | None, growth: float | None,
                 risks_out: dict[int, float] | None = None, params: Mapping[str, float] | None = None,
                 threads: int | None = None, interrupt: str = "nested",
                 estimates: Mapping[int, Any] | None = None, collect_matrix: bool = False,
                 prune: bool | None = None, root_adj: Any = None) -> Any:
    """`probe` の `fj.ProbeResult` 版 (到達深さ・ノード数・深さごとの秒を見る用)。``collect_matrix`` で根の利得行列
    (`ProbeResult.matrix`) も残す。``root_adj`` は根の枝刈りの加点 (`{Command 名: 値}` か、risks を受けて作る関数)。``prune`` は内部ノードの αβ (結果は不変。None = `PRUNE`)。"""
    battle, sel = build_battle(state, own_team, builds, lead=lead, params=params, estimates=estimates)
    if risks_out is not None:
        risks_out.update(battle.switch_risks(0, sel))
    if callable(root_adj):
        root_adj = root_adj(risks_out if risks_out is not None else {})
    # 互角の評価値: HP 割合の合計は自分の選出外の個体も数えるので、その分だけ 0 からずれている (ROOT_INNER で使う)
    center = sum(m["hp"] / m["max_hp"] for i, m in enumerate(battle.team(0)) if i not in sel and m["max_hp"])
    cfg = search_config(max_depth=max_depth, time_limit=time_limit, growth=growth, params=params,
                        threads=threads, interrupt=interrupt, collect_matrix=collect_matrix, center=center,
                        prune=prune, root_adj=root_adj)
    return battle.probe(0, cfg)


def probe(state: Any, own_team: Sequence[Any], builds: Mapping[str, Any], *, lead: int | None,
          max_depth: int, time_limit: float, growth: float | None,
          risks_out: dict[int, float] | None = None, params: Mapping[str, float] | None = None,
          threads: int | None = None, interrupt: str = "nested",
          estimates: Mapping[int, Any] | None = None, fv_out: dict[str, float] | None = None,
          prune: bool | None = None, root_adj: Any = None) -> dict:
    """bot `decision._probe` の差し替え (同じ引数・戻り値)。``threads`` は根の並列数 (None = 逐次。結果は同じ)。
    ``estimates`` は `build_battle` 参照 (None = bot の OBS_* に従う)。``fv_out`` には FV_W > 0 のとき
    depth 1 の根の子での Φ の増分 (Command 名 -> 値、bot jpoke 経路の ``fv_out`` と同じ) を入れる。"""
    res = probe_result(state, own_team, builds, lead=lead, max_depth=max_depth, time_limit=time_limit,
                       growth=growth, risks_out=risks_out, params=params, threads=threads, interrupt=interrupt,
                       estimates=estimates, prune=prune, root_adj=root_adj)
    if fv_out is not None:
        fv_out.update(res.fv_delta)
    cmd = _command_cls()
    return {cmd[k]: v for k, v in res.scores.items()}


# --------------------------------------------------------------------------- 公開 API (bot の choose_* と同じ形)

def choose_action(state: Any, own_team: Sequence[Any], opponent_builds: Mapping[str, Any], *,
                  max_depth: int | None = None, time_limit: float = 1.0, growth: float | None = None,
                  threads: int | None = None) -> Any:
    """bot `decision.choose_action` (:468-491) を `probe` で動かす版 (bot が必要)。"""
    dec = bot_module("decision")
    max_depth = int(dec.ACTION_MAX_DEPTH) if max_depth is None else max_depth
    if state.own.mons[state.own.active].fainted:
        return choose_switch(state, own_team, opponent_builds, max_depth=max_depth, time_limit=time_limit,
                             growth=growth, threads=threads)
    risks: dict[int, float] = {}
    fv: dict[str, float] = {}
    scores = probe(state, own_team, opponent_builds, lead=None, max_depth=max_depth, time_limit=time_limit,
                   growth=growth, risks_out=risks, threads=threads, fv_out=fv)
    scores = dec.penalize_risky_switches(scores, risks)
    tb = dec._move_values(state, own_team)
    extra: tuple = ()
    if getattr(dec, "FV_W", 0) and fv and hasattr(dec, "fv_tiebreak"):   # bot ffaa10f: 同点の決め手 (E)
        i = state.own.active
        tb, status = dec.fv_tiebreak(tb, fv, own_team[i].moves if i < len(own_team) else [])
        extra = (status,)
    best = dec._best(scores, ("MOVE", "MEGAEVOL", "SWITCH", "STRUGGLE", "FORCED"), tb, *extra)
    if best is None:
        return dec.Action("move", 0)
    act = dec._to_action(*best)
    cands = tuple((a.kind, a.index, a.mega, a.score) for a in (dec._to_action(c, sc) for c, sc in scores.items()))
    return dec.Action(act.kind, act.index, act.mega, act.score, cands)


def choose_switch(state: Any, own_team: Sequence[Any], opponent_builds: Mapping[str, Any], *,
                  max_depth: int = 1, time_limit: float = 1.0, growth: float | None = None,
                  threads: int | None = None) -> Any:
    """bot `decision.choose_switch` (:494-518) を `probe` で動かす版 (bot が必要)。"""
    dec = bot_module("decision")
    own = state.own
    cands = [i for i in own.selected if i != own.active and not own.mons[i].fainted]
    if not cands:
        raise ValueError("交代できる個体がいない")
    if len(cands) == 1:
        return dec.Action("switch", cands[0])
    best: tuple[int, float] | None = None
    evals: list[tuple] = []
    for i in cands:
        scores = probe(state, own_team, opponent_builds, lead=i, max_depth=max_depth,
                       time_limit=time_limit / len(cands), growth=growth, threads=threads)
        finite = list(scores.values())
        sc = max(finite) if finite else float("-inf")
        evals.append(("switch", i, False, sc))
        if best is None or sc > best[1]:
            best = (i, sc)
    return dec.Action("switch", best[0], False, best[1], tuple(evals))
