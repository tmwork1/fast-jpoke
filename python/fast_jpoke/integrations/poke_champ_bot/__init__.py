"""poke-champ-bot 用の fast_jpoke バックエンド (bot リポジトリは変更しない。組み込み手順は docs/BOT_INTEGRATION.md)。

| bot 側 | 差し替え |
|---|---|
| `decision._probe` | `decision.probe` (同じ引数・戻り値 `{Command: score}`) |
| `decision.choose_action` / `choose_switch` | `decision.choose_action` / `choose_switch` (後処理は bot のもの) |
| `party.sim_eval.JpokeSimulator` | `sim_eval.FastSimulator` (+ `play_batch` / `prefetch_into` で並列) |
| `team_preview.mega_base_of` / `mega_forms` | `mega.mega_base_of` / `mega.mega_forms` |
| `jpoke.data.megaevol.MEGA_STONES` | `mega.MEGA_STONES` |

bot の型 (`PokemonBuild`, `BattleState`, `Command`, `SimError` ...) は bot を読み取り専用で import して使う
(`_bot.py`)。このパッケージの import 自体は bot を要求しない (各関数の呼び出し時に import する)。
"""
from __future__ import annotations

from fast_jpoke.integrations.poke_champ_bot.decision import choose_action, choose_switch, probe, probe_result
from fast_jpoke.integrations.poke_champ_bot.mega import (
    MEGA_STONES,
    build_mega_index,
    can_mega,
    is_mega,
    mega_base_of,
    mega_forms,
    mega_name,
)
from fast_jpoke.integrations.poke_champ_bot.sim_eval import FastSimulator

ENGINES = ("jpoke", "fast_jpoke")

__all__ = [
    "probe", "probe_result", "choose_action", "choose_switch", "FastSimulator",
    "MEGA_STONES", "mega_name", "can_mega", "is_mega", "mega_base_of", "mega_forms", "build_mega_index",
    "ENGINES", "engine_from_config",
]


def engine_from_config(path=None, default: str = "jpoke") -> str:
    """使うエンジン名。環境変数 `POKE_CHAMP_ENGINE` > JSON (`{"engine": "fast_jpoke"}`、bot の config/algorithm.json 想定) > default。"""
    import json
    import os
    from pathlib import Path

    v = os.environ.get("POKE_CHAMP_ENGINE")
    if not v and path is not None:
        try:
            d = json.loads(Path(path).read_text(encoding="utf-8"))
            v = d.get("engine") if isinstance(d, dict) else None
        except (OSError, ValueError):
            v = None
    v = v or default
    if v not in ENGINES:
        raise ValueError(f"engine は {' / '.join(ENGINES)}: {v!r}")
    return v
