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
CANDIDATES = ("pokebot", "poke_champ_bot")  # 改名後の pokebot を優先、無ければ従来名
PACKAGE = CANDIDATES[0]  # 見つかったパッケージ名で上書きされる


def find_bot_src() -> Path | None:
    """bot パッケージ (pokebot / poke_champ_bot) を含む src ディレクトリ (見つからなければ None)。"""
    env = os.environ.get(ENV_SRC)
    if env:
        p = Path(env)
        return p if any((p / c / "__init__.py").is_file() for c in CANDIDATES) else None
    for parent in Path(__file__).resolve().parents:
        p = parent / "poke-champ-bot" / "src"
        if any((p / c / "__init__.py").is_file() for c in CANDIDATES):
            return p
    return None


def _try_import() -> bool:
    global PACKAGE
    for c in CANDIDATES:
        try:
            importlib.import_module(c)
        except ImportError:
            continue
        PACKAGE = c
        return True
    return False


def ensure_importable() -> bool:
    """bot を import できる状態にする。できたら True。"""
    if _try_import():
        return True
    src = find_bot_src()
    if src is None:
        return False
    if str(src) not in sys.path:
        sys.path.insert(0, str(src))
    return _try_import()


def bot_module(name: str) -> ModuleType:
    """`<bot>.<name>` (例 "decision", "party.sim_eval")。bot が無ければ ImportError。"""
    if not ensure_importable():
        raise ImportError(f"{'/'.join(CANDIDATES)} が見つかりません (bot の venv で使うか {ENV_SRC} に bot の src を指定)")
    return importlib.import_module(f"{PACKAGE}.{name}")


def try_bot_module(name: str) -> ModuleType | None:
    try:
        return bot_module(name)
    except ImportError:
        return None
