"""例外の階層と送出経路 (PHASE4_5 §3.2-3.3)。"""
from __future__ import annotations

import pytest

from .conftest import PIKA, n


def test_hierarchy():
    assert issubclass(n.UnknownNameError, n.FastJpokeError) and issubclass(n.UnknownNameError, ValueError)
    assert issubclass(n.InvalidCommandError, n.FastJpokeError) and issubclass(n.InvalidCommandError, ValueError)
    assert issubclass(n.EngineError, n.FastJpokeError) and issubclass(n.EngineError, RuntimeError)
    assert not issubclass(n.EngineError, ValueError)
    assert issubclass(n.MoveIndexError, n.EngineError) and issubclass(n.MoveIndexError, IndexError)
    assert n.FastJpokeError.__module__ == "fast_jpoke"


@pytest.mark.parametrize("spec", [
    dict(name="ないポケモン"),
    dict(name="ピカチュウ", moves=["ないわざ"]),
    dict(name="ピカチュウ", item="ないどうぐ"),
    dict(name="ピカチュウ", ability="ないとくせい"),
    dict(name="ピカチュウ", nature="ないせいかく"),
    dict(name="ピカチュウ", tera_type="ないタイプ"),
    dict(name="ピカチュウ", evs={"xyz": 1}),
])
def test_unknown_name(spec):
    with pytest.raises(n.UnknownNameError):
        n.PreparedTeam([spec])
    with pytest.raises(ValueError):
        n.Battle([spec], [PIKA])


def test_unknown_name_data():
    with pytest.raises(n.UnknownNameError, match="ないポケモン"):
        n.data.species("ないポケモン")
    with pytest.raises(n.UnknownNameError):
        n.data.move("ないわざ")


def test_bad_team_values():
    with pytest.raises(ValueError):
        n.PreparedTeam([])
    with pytest.raises(ValueError):
        n.PreparedTeam([dict(moves=["はねる"])])  # name なし
    with pytest.raises(ValueError):
        n.PreparedTeam([dict(name="ピカチュウ", level=0)])
    with pytest.raises(TypeError):
        n.PreparedTeam("ピカチュウ")


def _started():
    b = n.Battle([PIKA], [PIKA], n_selected=1)
    b.start(([0], [0]))
    return b


def test_invalid_command():
    b = _started()
    with pytest.raises(n.InvalidCommandError):
        b.step("MOVE_3", "MOVE_0")  # 存在しないスロット
    with pytest.raises(n.InvalidCommandError):
        b.step("MOVE_0", "SWITCH_1")  # 選出外
    with pytest.raises(n.UnknownNameError):
        b.step("FOO", "MOVE_0")
    assert b.turn == 0  # 盤面は変わらない
    b.step("MOVE_0", "MOVE_0")
    assert b.turn == 1
    fresh = _started()
    fresh.step("MOVE_0", "MOVE_0")
    assert b.team(0) == fresh.team(0) and b.team(1) == fresh.team(1)  # 不正コマンドで状態が壊れていない


def test_calc_damages_benched_attacker_is_value_error():
    team = [PIKA, dict(name="カビゴン", moves=["のしかかり"])]
    b = n.Battle(team, team, n_selected=2, seed=5)
    b.start(([0, 1], [0, 1]))
    before = (b.team(0), b.team(1))
    with pytest.raises(ValueError, match="場に出ていない"):  # jpoke foe() の ValueError
        b.calc_damages((0, 1), (1, 0), "のしかかり")
    assert (b.team(0), b.team(1)) == before
    assert b.calc_damages((0, 0), (1, 1), "10まんボルト")[0] > 0  # 防御側は控えでも可
    b.step("MOVE_0", "MOVE_0")
    assert b.turn == 1


def test_engine_error_not_started_and_restart():
    b = n.Battle([PIKA], [PIKA], n_selected=1)
    with pytest.raises(n.EngineError, match="not started"):
        b.step("MOVE_0", "MOVE_0")
    with pytest.raises(n.EngineError):
        b.available_commands(0)
    b.start(([0], [0]))
    with pytest.raises(n.EngineError, match="already started"):
        b.start(([0], [0]))


def test_panic_becomes_engine_error():
    # 未開始の盤面で直接 play_out 相当のエンジン assert に当てる経路は事前検査で塞いでいるため、
    # S4 未実装の todo!() (= Rust panic) を使って catch_unwind → EngineError を確認する。
    b = _started()
    try:
        b.switch_risks(0, [0])
    except n.EngineError as e:
        assert "seed=" in str(e) and "turn=" in str(e)
    except BaseException as e:  # PanicException (BaseException) を外に出さない
        pytest.fail(f"EngineError 以外: {type(e)}")
