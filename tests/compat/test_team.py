from dataclasses import dataclass, field

import pytest

import fast_jpoke as fj
from fast_jpoke.compat import from_build, mega_name, mon_spec, team_spec, validate_spec

from .conftest import needs_native


@dataclass
class BotBuild:  # bot `battle_state.PokemonBuild` の縮約
    species: str
    moves: list = field(default_factory=list)
    item: str = ""
    ability: str = ""
    nature: str = "まじめ"
    evs: dict = field(default_factory=dict)

    def to_kwargs(self):
        kw = dict(name=self.species, nature=self.nature, ability=self.ability, item=self.item,
                  moves=list(self.moves))
        if self.evs:
            kw["evs"] = dict(self.evs)
        return kw


@dataclass
class MetaBuild:  # bot `meta.Build` の縮約 (None = 未推定)
    species: str
    moves: list
    item: str | None = None
    ability: str | None = None
    nature: str | None = None
    evs: dict = field(default_factory=dict)

    def to_kwargs(self):
        kw = {"name": self.species, "moves": list(self.moves), "evs": dict(self.evs)}
        for k in ("item", "ability", "nature"):
            if getattr(self, k) is not None:
                kw[k] = getattr(self, k)
        return kw


class Attrs:  # to_kwargs を持たない属性オブジェクト
    species = "ガブリアス"
    moves = ("じしん",)
    item = None
    tera_type = "ほのお"


def test_mon_spec_defaults_and_normalize():
    s = mon_spec("ルカリオ", ["はどうだん"], item=None, ability=None, nature=None, evs={"S": 32, "atk": 2})
    assert s == {"name": "ルカリオ", "gender": "", "nature": "まじめ", "level": 50, "ability": "", "item": "",
                 "moves": ["はどうだん"], "tera_type": None, "evs": {"spe": 32, "atk": 2}}
    assert mon_spec("ルカリオ", evs=[0, 32, 0, 0, 0, 32], ivs={"spe": 0})["evs"] == [0, 32, 0, 0, 0, 32]
    assert "evs" not in mon_spec("ルカリオ")


@pytest.mark.parametrize("kw, exc", [
    ({"evs": {"spe": 33}}, ValueError),
    ({"evs": {"speed!": 1}}, ValueError),
    ({"evs": [1, 2, 3]}, ValueError),
    ({"evs": {"hp": 1.5}}, TypeError),
    ({"moves": "じしん"}, TypeError),
    ({"level": 0}, ValueError),
])
def test_mon_spec_errors(kw, exc):
    with pytest.raises(exc):
        mon_spec("ルカリオ", **kw)


def test_from_build_variants():
    a = from_build(BotBuild("ルカリオ", ["はどうだん"], "ルカリオナイト", "せいしんりょく", "ようき", {"spe": 32}))
    assert (a["name"], a["item"], a["nature"], a["evs"]) == ("ルカリオ", "ルカリオナイト", "ようき", {"spe": 32})
    b = from_build(MetaBuild("ガブリアス", ["じしん"]))
    assert (b["item"], b["ability"], b["nature"], "evs" in b) == ("", "", "まじめ", False)
    c = from_build({"species": "ガブリアス", "moves": ["じしん"], "level": 51})
    assert c["name"] == "ガブリアス" and c["level"] == 51
    d = from_build(Attrs())
    assert d["tera_type"] == "ほのお" and d["moves"] == ["じしん"]
    with pytest.raises(ValueError):
        from_build({"name": "ガブリアス", "hp": 3})


def test_team_spec_megaevolved():
    t = team_spec([BotBuild("ルカリオ", item="ルカリオナイト"), BotBuild("ガブリアス")], megaevolved=[True, True])
    assert [m["name"] for m in t] == ["メガルカリオ", "ガブリアス"]
    assert mega_name("ルカリオ", "たべのこし") == "ルカリオ"
    with pytest.raises(ValueError):
        team_spec([BotBuild("ルカリオ")], megaevolved=[True, False])


def test_validate_spec():
    assert validate_spec(mon_spec("ルカリオ", ["はどうだん"], item="ルカリオナイト", ability="せいしんりょく")) == []
    errs = validate_spec(mon_spec("ルカリオX", ["はどうだん", "なぞ", "a", "b", "c"], item="なぞのみ",
                                  ability="なぞ", nature="なぞ", tera_type="なぞ"))
    assert len(errs) == 10  # 種族1 + 技4 + 技数1 + 道具・特性・性格・テラス


def test_spec_accepted_by_jpoke():
    jp = pytest.importorskip("jpoke")
    spec = mon_spec("ルカリオ", ["はどうだん"], nature="ようき", evs={"spe": 32, "atk": 32}, ivs=[31] * 5 + [0])
    ref = jp.Player("ref").add_pokemon(name="ルカリオ", moves=["はどうだん"], nature="ようき",
                                       evs={"spe": 32, "atk": 32}, ivs=[31] * 5 + [0])
    mon = jp.Player("p").add_pokemon(**spec)
    assert mon.stats == ref.stats and mon.name == "ルカリオ"


@needs_native("check_team", "PreparedTeam")
def test_spec_accepted_by_native():
    team = team_spec([BotBuild("ルカリオ", ["はどうだん"], evs={"spe": 32}), BotBuild("ガブリアス", ["じしん"])])
    assert fj.check_team(team) == []
    assert len(fj.PreparedTeam(team)) == 2


@needs_native("data.resolve_species")
def test_resolve():
    assert mon_spec("ルカリオ(なにか)", resolve=True)["name"] == "ルカリオ"
