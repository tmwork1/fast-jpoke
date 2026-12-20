import pytest

from fast_jpoke.compat import Command, commands_to_enum

PREFIXES = ("SWITCH", "MOVE", "TERASTAL", "MEGAEVOL", "GIGAMAX", "ZMOVE")


def test_members_and_values():
    names = Command.names()
    assert names[:2] == ["STRUGGLE", "FORCED"]
    assert names[2:] == [f"{p}_{i}" for p in PREFIXES for i in range(10)]
    assert [c.value for c in Command] == list(range(1, len(names) + 1))


def test_properties_small():
    assert Command.MOVE_3.index == 3 and Command.STRUGGLE.index == 0
    assert Command.MOVE_3.change_index(1) is Command.MOVE_1
    assert Command.FORCED.change_index(5) is Command.FORCED
    assert Command.SWITCH_2.is_switch and not Command.SWITCH_2.is_move
    assert Command.MEGAEVOL_0.is_move and Command.MEGAEVOL_0.is_megaevol
    assert Command.STRUGGLE.is_move  # jpoke と同じく "move" 扱い
    assert Command.get_switch_command(4) is Command.SWITCH_4
    assert len(Command.switch_commands()) == 10 and len(Command.regular_move_commands()) == 10
    assert str(Command.MOVE_0) == "MOVE_0"
    with pytest.raises(ValueError):
        Command.MOVE_0.is_type("bogus")  # type: ignore[arg-type]


def test_of_and_dict_keys():
    assert Command.of("SWITCH_1") is Command.SWITCH_1
    assert Command.of(Command.MOVE_2) is Command.MOVE_2
    d = commands_to_enum({"MOVE_1": 0.5, "SWITCH_0": -1.0})
    assert list(d) == [Command.MOVE_1, Command.SWITCH_0] and d[Command.MOVE_1] == 0.5
    assert hash(Command.MOVE_1) == object.__hash__(Command.MOVE_1)


def test_matches_jpoke():
    J = pytest.importorskip("jpoke.enums").Command
    assert [(c.name, c.value) for c in Command] == [(c.name, c.value) for c in J]
    props = ("index", "is_move", "is_switch", "is_regular_move", "is_terastal", "is_megaevol",
             "is_gigamax", "is_zmove")
    for c in Command:
        j = J[c.name]
        assert Command.of(j) is c
        assert [getattr(c, p) for p in props] == [getattr(j, p) for p in props], c
        assert c.change_index(7).name == j.change_index(7).name
    for m in ("switch_commands", "all_move_commands", "regular_move_commands", "terastal_commands",
              "megaevol_commands", "gigamax_commands", "zmove_commands"):
        assert [c.name for c in getattr(Command, m)()] == [c.name for c in getattr(J, m)()]
