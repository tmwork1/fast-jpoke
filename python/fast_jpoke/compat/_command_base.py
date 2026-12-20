"""jpoke `Command` のメソッド群 (jpoke `enums/command.py` と同じ挙動)。メンバーは生成物 `command.py`。"""
from __future__ import annotations

from enum import Enum
from typing import Literal

CommandType = Literal["any", "move", "switch"]


class CommandBase(Enum):
    """jpoke `IdentityHashEnum` + `Command` のメソッド。

    `.name` は fast_jpoke の `available_commands()` / `ProbeResult.scores` のキー文字列と同じ。
    """

    __hash__ = object.__hash__

    @classmethod
    def names(cls) -> list[str]:
        return [x.name for x in cls]

    @classmethod
    def of(cls, x):
        """`Command`・名前文字列 (fast_jpoke API のキー)・jpoke `Command` を `Command` に。"""
        if isinstance(x, cls):
            return x
        return cls[x if isinstance(x, str) else x.name]

    def __str__(self) -> str:
        return self.name

    @property
    def index(self) -> int:
        if "_" in self.name:
            return int(self.name.split("_")[-1])
        return 0

    def change_index(self, new_index: int):
        if "_" in self.name:
            prefix = self.name.split("_")[0]
            return type(self)[f"{prefix}_{new_index}"]
        return self

    def is_type(self, command_type: CommandType | None) -> bool:
        # jpoke と同じ判定 (STRUGGLE/FORCED も "move" 扱いになる点まで同じ)
        match command_type:
            case None:
                return False
            case "any":
                return True
            case "move":
                return self.name[:-2] not in {"SELECT", "SWITCH"}
            case "switch":
                return self.name[:-2] == "SWITCH"
        raise ValueError(f"Invalid command type: {command_type}")

    @property
    def is_move(self) -> bool:
        return self.is_type("move")

    @property
    def is_switch(self) -> bool:
        return self.is_type("switch")

    @property
    def is_regular_move(self) -> bool:
        return self.name[:-2] == "MOVE"

    @property
    def is_terastal(self) -> bool:
        return self.name[:-2] == "TERASTAL"

    @property
    def is_megaevol(self) -> bool:
        return self.name[:-2] == "MEGAEVOL"

    @property
    def is_gigamax(self) -> bool:
        return self.name[:-2] == "GIGAMAX"

    @property
    def is_zmove(self) -> bool:
        return self.name[:-2] == "ZMOVE"

    @classmethod
    def get_switch_command(cls, index: int):
        return cls[f"SWITCH_{index}"]

    @classmethod
    def get_move_command(cls, index: int):
        return cls[f"MOVE_{index}"]

    @classmethod
    def get_terastal_command(cls, index: int):
        return cls[f"TERASTAL_{index}"]

    @classmethod
    def get_megaevol_command(cls, index: int):
        return cls[f"MEGAEVOL_{index}"]

    @classmethod
    def get_gigamax_command(cls, index: int):
        return cls[f"GIGAMAX_{index}"]

    @classmethod
    def get_zmove_command(cls, index: int):
        return cls[f"ZMOVE_{index}"]

    @classmethod
    def switch_commands(cls) -> list:
        return [x for x in cls if x.is_switch]

    @classmethod
    def all_move_commands(cls) -> list:
        return [x for x in cls if x.is_move]

    @classmethod
    def regular_move_commands(cls) -> list:
        return [x for x in cls if x.is_regular_move]

    @classmethod
    def terastal_commands(cls) -> list:
        return [x for x in cls if x.is_terastal]

    @classmethod
    def megaevol_commands(cls) -> list:
        return [x for x in cls if x.is_megaevol]

    @classmethod
    def gigamax_commands(cls) -> list:
        return [x for x in cls if x.is_gigamax]

    @classmethod
    def zmove_commands(cls) -> list:
        return [x for x in cls if x.is_zmove]
