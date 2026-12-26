"""差分テストのシナリオ形式と読み込み。

シナリオ (JSON):
    {
      "seed": 1,                                   # 必須 (0..2^32-1)
      "teams": [[MonSpec, ...], [MonSpec, ...]],   # 必須。各 1〜6 体
      "commands": [["MOVE_0", ...], [...]],        # 席ごとの決定列 (省略時は空 = 常に合法手の先頭)
      "max_turns": 50,                             # 省略可
      "options": {...},                            # 省略可: Battle のキーワード引数
                                                   #   n_selected / mega_evolution / terastal / critical_mode /
                                                   #   damage_roll / accuracy_fix_threshold /
                                                   #   effect_chance_threshold / double_battle / open_sheet
      "strict": true,                              # 省略可: 非合法コマンドでエラー
      "obs_estimates": [{"1": Est}, null],         # 省略可: 席ごとの観測の推定値 (Battle.set_observation_estimates)
                                                   #   Est = {nature?, evs? ([6] | {stat: v}), item?, ability?, moves?, selected?}
      "setup": [{"types": [...] | null, "ability_activated": bool}, null],
                                                   # 省略可: 開始直後に席ごとの場の個体へ適用
                                                   #   (Battle.set_type_override / set_ability_activated)。ほかに
                                                   #   "ability_count" / "fainted_count": int
                                                   #   (Battle.set_ability_count / set_fainted_count)、"times_hit": int (set_times_hit)、
                                                   #   "ailment": {"name", "count"?, "elapsed_turns"?} (force=True)、
                                                   #   "side": [[名前, count, amount | null], ...]、
                                                   #   "last_move": {"name": 技名 | null, "succeeded"?}、
                                                   #   "volatiles": [{"name", "count"?, "move_name"?, "hp"?, "bind_band"?}, ...]
      "name": "...", "note": "..."                 # 任意 (実行には使わない)
    }
MonSpec: {"name", "ability"?, "item"?, "moves"? (≤4), "nature"?, "level"?,
          "gender"? ("" / "male" / "female"), "tera_type"?, "evs"? [6], "ivs"? [6]}

コマンド列は「その席が方策を問われた順」に消費される (行動選択・瀕死交代・割り込み交代の全て)。
列が尽きたら合法手の先頭。選出は先頭から n_selected 体。

jpoke 側 (`jpoke_runner.run_jpoke`) と fast_jpoke 側 (`fj_runner.run_fast_jpoke` →
`fast_jpoke._native.run_diff_scenario`) は同じ正規化済み dict を受け取る。
"""
from __future__ import annotations

import json
from pathlib import Path
from typing import Any

OPTION_KEYS = {
    "n_selected", "mega_evolution", "terastal", "critical_mode", "damage_roll",
    "accuracy_fix_threshold", "effect_chance_threshold", "double_battle", "open_sheet",
}
MON_KEYS = {"name", "ability", "item", "moves", "nature", "level", "gender", "tera_type", "evs", "ivs"}
TOP_KEYS = {"seed", "teams", "commands", "max_turns", "options", "strict", "name", "note",
            "battle_kwargs", "obs_estimates", "setup"}

SETUP_KEYS = {"types", "ability_activated", "ability_count", "fainted_count", "times_hit", "ailment", "side", "last_move",
              "volatiles"}

SCENARIO_DIR = Path(__file__).parent / "scenarios"


class ScenarioError(ValueError):
    pass


def _check_mon(spec: Any, where: str) -> dict[str, Any]:
    if not isinstance(spec, dict) or "name" not in spec:
        raise ScenarioError(f"{where}: MonSpec は name を持つ dict")
    extra = set(spec) - MON_KEYS
    if extra:
        raise ScenarioError(f"{where}: 未知のキー {sorted(extra)}")
    if "moves" in spec and spec["moves"] is not None and not (1 <= len(spec["moves"]) <= 4):
        raise ScenarioError(f"{where}: moves は 1〜4 個")
    for k in ("evs", "ivs"):
        if k in spec and (not isinstance(spec[k], list) or len(spec[k]) != 6):
            raise ScenarioError(f"{where}: {k} は 6 要素のリスト")
    return dict(spec)


def normalize_scenario(raw: dict[str, Any]) -> dict[str, Any]:
    """検証して既定値を埋めた新しい dict を返す (`battle_kwargs` は `options` の旧名)。"""
    if not isinstance(raw, dict):
        raise ScenarioError("シナリオは dict")
    extra = set(raw) - TOP_KEYS
    if extra:
        raise ScenarioError(f"未知のキー {sorted(extra)}")
    seed = raw.get("seed")
    if not isinstance(seed, int) or not (0 <= seed < 2**32):
        raise ScenarioError("seed は 0..2^32-1 の int (必須)")
    teams = raw.get("teams")
    if not isinstance(teams, list) or len(teams) != 2:
        raise ScenarioError("teams は 2 チームのリスト")
    norm_teams = []
    for i, team in enumerate(teams):
        if not isinstance(team, list) or not (1 <= len(team) <= 6):
            raise ScenarioError(f"teams[{i}] は 1〜6 体")
        norm_teams.append([_check_mon(m, f"teams[{i}][{j}]") for j, m in enumerate(team)])
    commands = raw.get("commands", [[], []])
    if not isinstance(commands, list) or len(commands) != 2:
        raise ScenarioError("commands は 2 席分のリスト")
    commands = [[str(c) for c in seq] for seq in commands]
    options = dict(raw.get("battle_kwargs", {}))
    options.update(raw.get("options", {}))
    extra = set(options) - OPTION_KEYS
    if extra:
        raise ScenarioError(f"options: 未知のキー {sorted(extra)}")
    out = {
        "seed": seed,
        "teams": norm_teams,
        "commands": commands,
        "max_turns": int(raw.get("max_turns", 50)),
        "options": options,
        "strict": bool(raw.get("strict", True)),
    }
    est = raw.get("obs_estimates")
    if est is not None:
        if not isinstance(est, list) or len(est) != 2:
            raise ScenarioError("obs_estimates は 2 席分のリスト")
        out["obs_estimates"] = [None if e is None else {str(k): dict(v) for k, v in e.items()} for e in est]
    setup = raw.get("setup")
    if setup is not None:
        if not isinstance(setup, list) or len(setup) != 2:
            raise ScenarioError("setup は 2 席分のリスト")
        for s in setup:
            if s is not None and set(s) - SETUP_KEYS:
                raise ScenarioError(f"setup: 未知のキー {sorted(s)}")
        out["setup"] = [None if s is None else dict(s) for s in setup]
    for k in ("name", "note"):
        if k in raw:
            out[k] = raw[k]
    return out


def load_scenario(src: str | Path | dict[str, Any]) -> dict[str, Any]:
    """パス (JSON) / dict からシナリオを読む。相対パスで見つからなければ `scenarios/` 下を探す。"""
    if isinstance(src, dict):
        return normalize_scenario(src)
    p = Path(src)
    if not p.exists() and (SCENARIO_DIR / p).exists():
        p = SCENARIO_DIR / p
    with open(p, encoding="utf-8") as f:
        raw = json.load(f)
    raw.setdefault("name", p.stem)
    return normalize_scenario(raw)


def dump_scenario(scenario: dict[str, Any], path: str | Path) -> None:
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(normalize_scenario(scenario), f, ensure_ascii=False, indent=1)
        f.write("\n")


def to_json(scenario: dict[str, Any]) -> str:
    """fast_jpoke ネイティブへ渡す JSON 文字列 (name/note は落とす)。"""
    s = {k: v for k, v in normalize_scenario(scenario).items() if k not in ("name", "note")}
    return json.dumps(s, ensure_ascii=False)


def list_scenarios() -> list[Path]:
    return sorted(SCENARIO_DIR.glob("*.json"))
