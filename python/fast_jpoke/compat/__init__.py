"""jpoke 互換層 (bot 移行用)。

- `Command`: jpoke `Command` と同じ名前・値・順序の Enum (`.name` が fast_jpoke API の文字列キー)。
- TeamSpec ヘルパ: `mon_spec`, `from_build`, `team_spec`, `validate_spec`, `mega_name`。
- `compat.data`: jpoke.data 互換の読み取り Mapping (`MOVES`, `POKEDEX`, ...、`get_type_effectiveness`)。
- `get_mega_base` / `get_mega_forms`: jpoke 同名 API と同値 (ネイティブ優先)。
"""
from fast_jpoke.compat import data
from fast_jpoke.compat.command import Command
from fast_jpoke.compat.mega import get_mega_base, get_mega_forms, strip_form
from fast_jpoke.compat.team import STAT_KEYS, from_build, mega_name, mon_spec, team_spec, validate_spec


def commands_to_enum(scores):
    """`{"MOVE_0": x, ...}` (fast_jpoke の scores) → `{Command.MOVE_0: x, ...}` (挿入順保持)。"""
    return {Command[k]: v for k, v in scores.items()}


__all__ = [
    "Command", "data", "get_mega_base", "get_mega_forms", "strip_form",
    "STAT_KEYS", "mon_spec", "from_build", "team_spec", "validate_spec", "mega_name", "commands_to_enum",
]
