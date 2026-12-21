"""T7: FV_W > 0 の probe パリティ用の局面 (bot `battle_state` 形の dict) と、bot 無しで組み立てる写しの型。

`STATES` は bot の `BattleState` / `PokemonBuild` を dict にしたもの。`fv_probe_gen.py` は bot の型で、
`test_fv_probe.py` はここの写し (フィールド名・既定値は bot `battle_state.py` @ ffaa10f と同じ) で組み立てる。
"""
from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any


@dataclass
class PokemonBuild:
    species: str
    moves: list[str] = field(default_factory=list)
    item: str = ""
    ability: str = ""
    nature: str = "まじめ"
    evs: dict[str, int] = field(default_factory=dict)

    def to_kwargs(self) -> dict:
        kw: dict = dict(name=self.species, nature=self.nature, ability=self.ability,
                        item=self.item, moves=list(self.moves))
        if self.evs:
            kw["evs"] = dict(self.evs)
        return kw


@dataclass
class OwnMonState:
    hp: int
    max_hp: int | None = None
    pp: list[int | None] = field(default_factory=list)
    ailment: str = ""
    boosts: dict[str, int] = field(default_factory=dict)
    megaevolved: bool = False

    @property
    def fainted(self) -> bool:
        return self.hp <= 0


@dataclass
class OwnSideState:
    mons: list[OwnMonState]
    selected: list[int]
    active: int


@dataclass
class OpponentMonState:
    species: str
    hp_ratio: float = 1.0
    known_moves: list[str] = field(default_factory=list)
    item: str | None = None
    ability: str | None = None
    ailment: str = ""
    boosts: dict[str, int] = field(default_factory=dict)
    megaevolved: bool = False

    @property
    def fainted(self) -> bool:
        return self.hp_ratio <= 0


@dataclass
class OpponentSideState:
    seen: list[OpponentMonState]
    active: int = 0
    team_species: list[str] = field(default_factory=list)


@dataclass
class FieldState:
    weather: str = ""
    weather_turns: int = 5
    terrain: str = ""
    terrain_turns: int = 5
    own_side: dict[str, int] = field(default_factory=dict)
    opponent_side: dict[str, int] = field(default_factory=dict)
    global_fields: dict[str, int] = field(default_factory=dict)


@dataclass
class BattleState:
    own: OwnSideState
    opponent: OpponentSideState
    field: FieldState = field(default_factory=FieldState)
    turn: int = 1


def build(d: dict[str, Any], ns: Any) -> tuple[Any, list, dict]:
    """dict → (state, own_team, builds)。ns は型の名前空間 (bot `battle_state` かこのモジュール)。"""
    own = ns.OwnSideState([ns.OwnMonState(**m) for m in d["own"]["mons"]], list(d["own"]["selected"]),
                          d["own"]["active"])
    opp = ns.OpponentSideState([ns.OpponentMonState(**m) for m in d["opp"]["seen"]], d["opp"]["active"],
                               list(d["opp"]["team_species"]))
    st = ns.BattleState(own, opp, ns.FieldState(**d.get("field", {})), d.get("turn", 1))
    team = [ns.PokemonBuild(**b) for b in d["team"]]
    builds = {k: ns.PokemonBuild(**b) for k, b in d["builds"].items()}
    return st, team, builds


def _b(species, moves, item="", ability="", nature="まじめ", evs=None):
    return {"species": species, "moves": moves, "item": item, "ability": ability, "nature": nature,
            "evs": evs or {}}


TEAM = [
    _b("ガブリアス", ["じしん", "ドラゴンクロー", "つるぎのまい", "ステルスロック"], "きあいのタスキ", "さめはだ", "ようき",
       {"atk": 32, "spe": 32, "hp": 2}),
    _b("サーフゴー", ["ゴールドラッシュ", "シャドーボール", "わるだくみ", "リフレクター"], "たべのこし", "おうごんのからだ", "ひかえめ",
       {"spa": 32, "hp": 32}),
    _b("ラッキー", ["ちきゅうなげ", "タマゴうみ", "でんじは", "あくび"], "しんかのきせき", "しぜんかいふく", "ずぶとい",
       {"hp": 32, "def": 32}),
    _b("カイリュー", ["しんそく", "りゅうのまい", "じしん", "ほえる"], "あつぞこブーツ", "マルチスケイル", "いじっぱり",
       {"atk": 32, "hp": 32}),
    _b("ドヒドイデ", ["どくどく", "ねっとう", "どくびし", "くろいきり"], "くろいヘドロ", "さいせいりょく", "ずぶとい",
       {"hp": 32, "def": 32}),
    _b("ゲンガー", ["シャドーボール", "ヘドロばくだん", "ちょうはつ", "まきびし"], "こだわりスカーフ", "のろわれボディ", "おくびょう",
       {"spa": 32, "spe": 32}),
]
BUILDS = {
    "ウインディ": _b("ウインディ", ["フレアドライブ", "しんそく", "インファイト", "おにび"], "こだわりハチマキ", "いかく", "いじっぱり",
                 {"atk": 32, "hp": 32}),
    "サザンドラ": _b("サザンドラ", ["あくのはどう", "りゅうせいぐん", "わるだくみ", "とんぼがえり"], "いのちのたま", "ふゆう", "おくびょう",
                 {"spa": 32, "spe": 32}),
    "ハッサム": _b("ハッサム", ["バレットパンチ", "つるぎのまい", "とんぼがえり", "かわらわり"], "たべのこし", "テクニシャン", "いじっぱり",
                {"atk": 32, "hp": 32}),
    "キョジオーン": _b("キョジオーン", ["しおづけ", "ステルスロック", "じこさいせい", "てっぺき"], "たべのこし", "きよめのしお", "わんぱく",
                   {"hp": 32, "def": 32}),
}


def _own(sel, active, mons):
    return {"mons": mons, "selected": sel, "active": active}


STATES: dict[str, dict[str, Any]] = {
    # 補助技 (つるぎのまい・ステルスロック) を持つ先頭、相手 2 体判明
    "setup-lead": {
        "team": TEAM, "builds": BUILDS,
        "own": _own([0, 1, 2], 0, [{"hp": 150}, {"hp": 180}, {"hp": 300}, {"hp": 100}, {"hp": 100}, {"hp": 100}]),
        "opp": {"seen": [{"species": "キョジオーン", "hp_ratio": 0.9, "known_moves": ["しおづけ"]},
                         {"species": "ウインディ", "hp_ratio": 0.6, "ability": "いかく"}],
                "active": 0, "team_species": ["キョジオーン", "ウインディ", "サザンドラ", "ハッサム"]},
        "field": {"opponent_side": {"ステルスロック": 1}},
    },
    # 状態異常・壁・ランク付き (あくび/でんじは 持ち)
    "status-support": {
        "team": TEAM, "builds": BUILDS,
        "own": _own([2, 1, 3], 2, [{"hp": 150}, {"hp": 120, "ailment": "まひ"}, {"hp": 250, "boosts": {"def": 1}},
                                   {"hp": 160}, {"hp": 100}, {"hp": 100}]),
        "opp": {"seen": [{"species": "ハッサム", "hp_ratio": 0.75, "boosts": {"atk": 2}, "known_moves": ["つるぎのまい"]},
                         {"species": "サザンドラ", "hp_ratio": 1.0, "ailment": "やけど"}],
                "active": 0, "team_species": ["ハッサム", "サザンドラ", "ウインディ", "キョジオーン"]},
        "field": {"own_side": {"リフレクター": 3}, "opponent_side": {"まきびし": 1}},
    },
    # 先頭が瀕死寸前 (入れ子の割り込み交代)、相手 1 体だけ判明
    "low-hp-nested": {
        "team": TEAM, "builds": BUILDS,
        "own": _own([5, 4, 3], 5, [{"hp": 100}, {"hp": 100}, {"hp": 100}, {"hp": 90, "ailment": "やけど"},
                                   {"hp": 200}, {"hp": 1}]),
        "opp": {"seen": [{"species": "ウインディ", "hp_ratio": 0.5, "known_moves": ["しんそく", "フレアドライブ"]}],
                "active": 0, "team_species": ["ウインディ", "サザンドラ", "ハッサム", "キョジオーン"]},
        "field": {"own_side": {"ステルスロック": 1, "どくびし": 1}},
    },
    # 毒・挑発持ち、相手は控え 1 体瀕死
    "toxic-taunt": {
        "team": TEAM, "builds": BUILDS,
        "own": _own([4, 5, 0], 4, [{"hp": 140}, {"hp": 100}, {"hp": 100}, {"hp": 100}, {"hp": 190}, {"hp": 120}]),
        "opp": {"seen": [{"species": "キョジオーン", "hp_ratio": 0.4, "ailment": "もうどく"},
                         {"species": "サザンドラ", "hp_ratio": 0.0}],
                "active": 0, "team_species": ["キョジオーン", "サザンドラ", "ハッサム", "ウインディ"]},
        "field": {"opponent_side": {"どくびし": 1, "ステルスロック": 1}},
    },
}

# (状態名, max_depth, params)。params は bot の TUNABLE (fv_probe_gen が bot に当て、test が fast_jpoke に渡す)
BASE_PARAMS = {"DEFAULT_GROWTH": 100.0, "OPP_WORST_WEIGHT": 1.0, "WIN_VALUE": 100.0, "EVAL_BOOST_W": 0.0,
               "EVAL_STATUS_W": 0.0, "OBS_FULL_LINEUP": 0.0, "OBS_KEEP_STATS": 0.0,
               "FV_W": 1.0, "FV_HORIZON": 3.0, "FV_BOOST_W": 1.0, "FV_STATUS_W": 1.0, "FV_YAWN_W": 1.0,
               "FV_YAWN_STAY": 0.5, "FV_HAZARD_W": 1.0, "FV_HAZARD_SWITCHES": 1.0, "FV_SCREEN_W": 1.0,
               "FV_TAUNT_W": 1.0, "FV_SPEED_VALUE": 0.5, "FV_COUNTER_DISC": 0.5, "FV_ALIVE_W": 0.0}
RUNS: list[tuple[str, int, dict[str, float]]] = []
for _name in STATES:
    RUNS.append((_name, 1, {}))
    RUNS.append((_name, 1, {"FV_W": 0.5, "OPP_WORST_WEIGHT": 0.6, "WIN_VALUE": 2.0, "FV_HORIZON": 2.0}))
    RUNS.append((_name, 1, {"OBS_FULL_LINEUP": 1.0, "OBS_KEEP_STATS": 1.0, "EVAL_BOOST_W": 0.05, "FV_ALIVE_W": 0.1}))
RUNS.append(("setup-lead", 2, {}))
RUNS.append(("status-support", 2, {"FV_W": 2.0, "OPP_WORST_WEIGHT": 0.7, "WIN_VALUE": 1.5}))
RUNS.append(("low-hp-nested", 2, {"OBS_FULL_LINEUP": 1.0}))
