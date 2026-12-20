"""P2-D シナリオの jpoke 側検査 (Rust 側との比較は統合時)。

- 使う技・特性・道具にハンドラが無い (素のターン進行だけで決まる) こと
- jpoke で最後まで実行でき、`expect` の LogCode が現れること
"""
import pytest
from jpoke.data.ability import ABILITIES
from jpoke.data.item import ITEMS
from jpoke.data.move import MOVES

from tests.diff.jpoke_runner import run_jpoke
from tests.diff.scenarios_p2d import SCENARIOS, scenario


@pytest.mark.parametrize("name", list(SCENARIOS))
def test_handler_free(name):
    for team in SCENARIOS[name]["teams"]:
        for spec in team:
            assert not ABILITIES[spec.get("ability", "")].handlers
            assert not ITEMS[spec.get("item", "")].handlers
            for m in spec["moves"]:
                d = MOVES[m]
                assert not d.handlers, f"{m} はハンドラを持つ"
                assert d.category in ("physical", "special")


@pytest.mark.parametrize("name", list(SCENARIOS))
def test_runs_on_jpoke(name):
    snaps = run_jpoke(scenario(name))
    codes = {line.split("|")[1] for s in snaps for line in s["logs"]}
    missing = [c for c in SCENARIOS[name]["expect"] if c not in codes]
    assert not missing, f"{name}: {missing} が出ない (codes={sorted(codes)})"
