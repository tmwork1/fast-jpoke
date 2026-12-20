"""ファジング用のランダムシナリオ生成 (seed 固定で決定的)。

技・特性・道具は `supported.json` に列挙された「移植済み」のものだけを使う
(移植が進んだらリストに追記する)。種族は `species` が空なら全種族 (メガ・特性データ欠損を除く)。

jpoke の learnset 等は frozenset で反復順が PYTHONHASHSEED 依存のため、必ず sorted してから選ぶ。

CLI:
    python -m tests.diff.scenario_gen SEED [OUT.json]     # 1 件生成して表示/保存
    python -m tests.diff.scenario_gen --handlerless-moves  # ハンドラ宣言の無い技 (初期リスト候補)
"""
from __future__ import annotations

import json
import random
import sys
from functools import lru_cache
from pathlib import Path
from typing import Any

SUPPORTED_PATH = Path(__file__).parent / "supported.json"


def load_supported(path: str | Path = SUPPORTED_PATH) -> dict[str, list[str]]:
    with open(path, encoding="utf-8") as f:
        d = json.load(f)
    return {k: list(d.get(k, [])) for k in ("species", "moves", "abilities", "items")}


def handlerless_moves() -> list[str]:
    """ハンドラ (lethal 含む) を一切宣言していない実在技 (jpoke の dict 順)。"""
    from jpoke.data import MOVES
    return [k for k, d in MOVES.items() if d.exist and not d.handlers and not d.lethal_handlers]


@lru_cache(maxsize=None)
def _all_species() -> tuple[str, ...]:
    from jpoke.data import POKEDEX
    return tuple(sorted(k for k, d in POKEDEX.items() if "メガ" not in k and d.base))


def _species_pool(supported: dict[str, list[str]]) -> list[str]:
    return sorted(supported["species"]) if supported["species"] else list(_all_species())


def random_mon(rng: random.Random, supported: dict[str, list[str]]) -> dict[str, Any]:
    from jpoke.data import POKEDEX
    name = rng.choice(_species_pool(supported))
    moves_ok = sorted(set(supported["moves"]))
    learn = sorted(set(POKEDEX[name].learnset) & set(moves_ok))
    pool = learn if len(learn) >= 2 else moves_ok
    n = min(len(pool), rng.randint(1, 4))
    spec: dict[str, Any] = {
        "name": name,
        "moves": rng.sample(pool, n),
        "ability": rng.choice(sorted(supported["abilities"]) or [""]),
        "item": rng.choice(sorted(supported["items"]) or [""]),
        "nature": rng.choice(_natures()),
    }
    if rng.random() < 0.5:
        spec["evs"] = [rng.choice([0, 0, 2, 32]) for _ in range(6)]
    return spec


@lru_cache(maxsize=None)
def _natures() -> list[str]:
    from jpoke.data import NATURES
    return sorted(NATURES)


def random_commands(rng: random.Random, n_moves: int, team_size: int, length: int,
                    switch_rate: float = 0.15) -> list[str]:
    """行動列 (非合法なら strict=False で合法手の先頭に置き換わる)。"""
    out = []
    for _ in range(length):
        if team_size > 1 and rng.random() < switch_rate:
            out.append(f"SWITCH_{rng.randrange(team_size)}")
        else:
            out.append(f"MOVE_{rng.randrange(max(1, n_moves))}")
    return out


def random_scenario(seed: int, supported: dict[str, list[str]] | None = None,
                    team_size: int | None = None, max_turns: int = 20) -> dict[str, Any]:
    """seed から決定的にシナリオを作る (battle seed も派生)。"""
    supported = supported or load_supported()
    if not supported["moves"]:
        raise ValueError("supported.json の moves が空")
    rng = random.Random(seed)
    size = team_size or rng.randint(1, 3)
    teams = [[random_mon(rng, supported) for _ in range(size)] for _ in range(2)]
    commands = [
        random_commands(rng, max(len(m["moves"]) for m in team), size, max_turns * 2)
        for team in teams
    ]
    return {
        "name": f"fuzz-{seed}",
        "seed": rng.getrandbits(32),
        "teams": teams,
        "commands": commands,
        "max_turns": max_turns,
        "strict": False,
    }


def main(argv: list[str]) -> int:
    if argv and argv[0] == "--handlerless-moves":
        print(json.dumps(handlerless_moves(), ensure_ascii=False, indent=1))
        return 0
    if not argv:
        print(__doc__)
        return 2
    sc = random_scenario(int(argv[0]))
    text = json.dumps(sc, ensure_ascii=False, indent=1)
    if len(argv) > 1:
        Path(argv[1]).write_text(text + "\n", encoding="utf-8")
    else:
        print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
