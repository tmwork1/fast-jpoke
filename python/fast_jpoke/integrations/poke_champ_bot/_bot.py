"""poke-champ-bot の読み取り専用 import。

bot が import できればそれを使う (bot の venv に wheel を入れた場合)。できなければ環境変数 `FJ_POKE_CHAMP_BOT_SRC`、
次にこのファイルの親ディレクトリを遡って見つかった `poke-champ-bot/src` を `sys.path` に足す (fast-jpoke の開発環境用)。
bot のファイルは一切書き換えない (`sys.dont_write_bytecode` は呼び出し側の責任。scripts/ab_engine.py は立てる)。
"""
from __future__ import annotations

import importlib
import os
import sys
from pathlib import Path
from types import ModuleType

ENV_SRC = "FJ_POKE_CHAMP_BOT_SRC"
PACKAGE = "poke_champ_bot"


def find_bot_src() -> Path | None:
    """`poke_champ_bot` パッケージを含む src ディレクトリ (見つからなければ None)。"""
    env = os.environ.get(ENV_SRC)
    if env:
        p = Path(env)
        return p if (p / PACKAGE).is_dir() else None
    for parent in Path(__file__).resolve().parents:
        p = parent / "poke-champ-bot" / "src"
        if (p / PACKAGE).is_dir():
            return p
    return None


def ensure_importable() -> bool:
    """bot を import できる状態にする。できたら True。"""
    try:
        importlib.import_module(PACKAGE)
        return True
    except ImportError:
        pass
    src = find_bot_src()
    if src is None:
        return False
    if str(src) not in sys.path:
        sys.path.insert(0, str(src))
    try:
        importlib.import_module(PACKAGE)
        return True
    except ImportError:
        return False


def bot_module(name: str) -> ModuleType:
    """`poke_champ_bot.<name>` (例 "decision", "party.sim_eval")。bot が無ければ ImportError。"""
    if not ensure_importable():
        raise ImportError(f"{PACKAGE} が見つかりません (bot の venv で使うか {ENV_SRC} に bot の src を指定)")
    return importlib.import_module(f"{PACKAGE}.{name}")


def try_bot_module(name: str) -> ModuleType | None:
    try:
        return bot_module(name)
    except ImportError:
        return None
