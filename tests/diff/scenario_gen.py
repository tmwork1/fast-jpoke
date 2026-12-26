"""ファジング用のランダムシナリオ生成 (seed 固定で決定的)。

技・特性・道具は `supported.json` に列挙された「移植済み」のものだけを使う
(移植が進んだらリストに追記する)。種族は `species` が空なら全種族 (メガ・特性データ欠損を除く)。

jpoke の learnset 等は frozenset で反復順が PYTHONHASHSEED 依存のため、必ず sorted してから選ぶ。

CLI:
    python -m tests.diff.scenario_gen SEED [OUT.json]     # 1 件生成して表示/保存
    python -m tests.diff.scenario_gen --handlerless-moves  # ハンドラ宣言の無い技 (初期リスト候補)
"""
from __future__ import annotations

import json
import random
import sys
from functools import lru_cache
from pathlib import Path
from typing import Any

SUPPORTED_PATH = Path(__file__).parent / "supported.json"
# Phase 3: ストリーム別の追記先 (競合回避)。`supported/<stream>.json` を supported.json に和集合でマージする。
SUPPORTED_DIR = Path(__file__).parent / "supported"
_KEYS = ("species", "moves", "abilities", "items")


def load_supported(path: str | Path | None = None) -> dict[str, list[str]]:
    """supported.json (+ `path` 未指定なら supported/*.json をファイル名順にマージ)。重複は除き初出順。"""
    paths = [Path(path)] if path is not None else [SUPPORTED_PATH, *sorted(SUPPORTED_DIR.glob("*.json"))]
    out: dict[str, list[str]] = {k: [] for k in _KEYS}
    for p in paths:
        with open(p, encoding="utf-8") as f:
            d = json.load(f)
        for k in _KEYS:
            out[k] += [x for x in d.get(k, []) if x not in out[k]]
    return out


def handlerless_moves() -> list[str]:
    """ハンドラ (lethal 含む) を一切宣言していない実在技 (jpoke の dict 順)。"""
    from jpoke.data import MOVES
    return [k for k, d in MOVES.items() if d.exist and not d.handlers and not d.lethal_handlers]


@lru_cache(maxsize=None)
def _all_species() -> tuple[str, ...]:
    from jpoke.data import POKEDEX
    return tuple(sorted(k for k, d in POKEDEX.items() if "メガ" not in k and d.base))


def _species_pool(supported: dict[str, list[str]]) -> list[str]:
    return sorted(supported["species"]) if supported["species"] else list(_all_species())


def random_mon(rng: random.Random, supported: dict[str, list[str]]) -> dict[str, Any]:
    from jpoke.data import POKEDEX
    name = rng.choice(_species_pool(supported))
    moves_ok = sorted(set(supported["moves"]))
    learn = sorted(set(POKEDEX[name].learnset) & set(moves_ok))
    pool = learn if len(learn) >= 2 else moves_ok
    n = min(len(pool), rng.randint(1, 4))
    spec: dict[str, Any] = {
        "name": name,
        "moves": rng.sample(pool, n),
        "ability": rng.choice(sorted(supported["abilities"]) or [""]),
        "item": rng.choice(sorted(supported["items"]) or [""]),
        "nature": rng.choice(_natures()),
    }
    if rng.random() < 0.5:
        spec["evs"] = [rng.choice([0, 0, 2, 32]) for _ in range(6)]
    return spec


@lru_cache(maxsize=None)
def _natures() -> list[str]:
    from jpoke.data import NATURES
    return sorted(NATURES)


def random_commands(rng: random.Random, n_moves: int, team_size: int, length: int,
                    switch_rate: float = 0.15) -> list[str]:
    """行動列 (非合法なら strict=False で合法手の先頭に置き換わる)。"""
    out = []
    for _ in range(length):
        if team_size > 1 and rng.random() < switch_rate:
            out.append(f"SWITCH_{rng.randrange(team_size)}")
        else:
            out.append(f"MOVE_{rng.randrange(max(1, n_moves))}")
    return out


def random_scenario(seed: int, supported: dict[str, list[str]] | None = None,
                    team_size: int | None = None, max_turns: int = 20) -> dict[str, Any]:
    """seed から決定的にシナリオを作る (battle seed も派生)。"""
    supported = supported or load_supported()
    if not supported["moves"]:
        raise ValueError("supported.json の moves が空")
    rng = random.Random(seed)
    size = team_size or rng.randint(1, 3)
    teams = [[random_mon(rng, supported) for _ in range(size)] for _ in range(2)]
    commands = [
        random_commands(rng, max(len(m["moves"]) for m in team), size, max_turns * 2)
        for team in teams
    ]
    return {
        "name": f"fuzz-{seed}",
        "seed": rng.getrandbits(32),
        "teams": teams,
        "commands": commands,
        "max_turns": max_turns,
        "strict": False,
    }


def random_scenario_ext(seed: int, supported: dict[str, list[str]] | None = None,
                        max_turns: int = 30) -> dict[str, Any]:
    """拡張版: チーム 1〜6 体 (選出 1〜3)、レベル・個体値・テラタイプ・性別、テラスタル指示、
    バトルオプション (急所・乱数・命中固定・テラ可否) もランダムにする。"""
    supported = supported or load_supported()
    rng = random.Random(seed ^ 0x5EED)
    size = rng.randint(1, 6)
    n_sel = rng.randint(1, min(3, size))
    types = _tera_types()
    teams = []
    for _ in range(2):
        team = []
        for _ in range(size):
            m = random_mon(rng, supported)
            if rng.random() < 0.3:
                m["level"] = rng.randint(1, 100)
            if rng.random() < 0.3:
                m["ivs"] = [rng.randint(0, 31) for _ in range(6)]
            if rng.random() < 0.7:
                m["tera_type"] = rng.choice(types)
            m["gender"] = rng.choice(["", "male", "female"])
            team.append(m)
        teams.append(team)
    commands = []
    for team in teams:
        n_moves = max(len(m["moves"]) for m in team)
        cmds = random_commands(rng, n_moves, n_sel, max_turns * 2, switch_rate=0.2)
        cmds = [f"TERASTAL_{rng.randrange(n_moves)}" if rng.random() < 0.08 else c for c in cmds]
        commands.append(cmds)
    options: dict[str, Any] = {"n_selected": n_sel, "mega_evolution": False}
    if rng.random() < 0.3:
        options["terastal"] = False
    if rng.random() < 0.2:
        options["critical_mode"] = rng.choice(["normal", "always"])
    if rng.random() < 0.3:
        options["damage_roll"] = rng.choice(["normal", "average", "max", "min"])
    if rng.random() < 0.2:
        options["accuracy_fix_threshold"] = rng.choice([1, 50, 90, 100])
    return {
        "name": f"fuzzx-{seed}",
        "seed": rng.getrandbits(32),
        "teams": teams,
        "commands": commands,
        "max_turns": max_turns,
        "options": options,
        "strict": False,
    }


@lru_cache(maxsize=None)
def _champ_pool() -> tuple[tuple[str, ...], tuple[str, ...]]:
    """champions 合法 (jpoke `POKEDEX/ITEMS[x].regulations` 非空) の種族 (メガ形態除く)・道具。"""
    from jpoke.data import ITEMS, POKEDEX
    species = tuple(sorted(k for k, d in POKEDEX.items() if d.regulations and "メガ" not in k))
    items = tuple(sorted(k for k, d in ITEMS.items() if getattr(d, "regulations", None)))
    return species, items


def _champ_mon(rng: random.Random, name: str, items: tuple[str, ...]) -> dict[str, Any]:
    from jpoke.data import MOVES, POKEDEX
    d = POKEDEX[name]
    reg = rng.choice(sorted(d.regulations))
    banned = d.banned_moves.get(reg, frozenset())
    pool = sorted(m for m in set(d.learnset) if m in MOVES and MOVES[m].exist and m not in banned)
    return {
        "name": name,
        "moves": rng.sample(pool, min(4, len(pool))),
        "ability": rng.choice(sorted(a for a in d.abilities if a)),
        "item": rng.choice(items),
        "nature": rng.choice(_natures()),
        "evs": [rng.choice([0, 2, 32]) for _ in range(6)],
        "tera_type": rng.choice(_tera_types()),
    }


def random_scenario_champ(seed: int, max_turns: int = 30, team_size: int = 6,
                          n_selected: int = 3) -> dict[str, Any]:
    """champions 合法の種族・特性・道具・技 (レギュレーションの禁止技を除く) だけで組む 6 体見せ合い 3 体選出。
    supported リストは使わない (全ハンドラ移植済みが前提)。メガシンカ・テラスタル指示も混ぜる。"""
    species, items = _champ_pool()
    rng = random.Random(seed ^ 0xC4A3)
    teams = []
    for _ in range(2):
        names = rng.sample(species, team_size)
        teams.append([_champ_mon(rng, n, items) for n in names])
    commands = []
    for team in teams:
        cmds = random_commands(rng, 4, n_selected, max_turns * 2, switch_rate=0.15)
        out = []
        for c in cmds:
            r = rng.random()
            if c.startswith("MOVE_") and r < 0.05:
                c = "TERASTAL_" + c[5:]
            elif c.startswith("MOVE_") and r < 0.10:
                c = "MEGAEVOL_" + c[5:]
            out.append(c)
        commands.append(out)
    return {
        "name": f"fuzzc-{seed}",
        "seed": rng.getrandbits(32),
        "teams": teams,
        "commands": commands,
        "max_turns": max_turns,
        "options": {"n_selected": n_selected},
        "strict": False,
    }


_TYPE_SPECIES = ["ゲッコウガ", "エースバーン", "カクレオン", "マッギョ(ガラル)", "ギルガルド(シールド)", "ポワルン",
                 "フシギバナ", "メタモン", "カビゴン", "ゲンガー"]
_TYPE_ABILITIES = ["へんげんじざい", "リベロ", "へんしょく", "ぎたい", "かがくへんかガス", "じょおうのいげん", "しめりけ"]
_TYPE_ITEMS = ["", "ゲッコウガナイト", "フシギバナイト", "パワフルハーブ", "たべのこし", "だっしゅつボタン"]
_TYPE_CHANGERS = ["みずびたし", "まほうのこな", "もりののろい", "ハロウィン", "ミラータイプ", "テクスチャー", "テクスチャー２",
                  "もえつきる", "はねやすめ", "へんしん", "スキルスワップ", "なりきり"]
_TYPE_OTHERS = ["ふいうち", "ねこだまし", "まもる", "かえんのまもり", "みちづれ", "カウンター", "とっておき", "ねむる",
                "ねごと", "まねっこ", "ゆびをふる", "なげつける", "じばく", "でんこうせっか", "みらいよち", "ソーラービーム",
                "そらをとぶ", "あなをほる", "れいとうビーム", "かえんほうしゃ", "とんぼがえり", "グラスフィールド", "にほんばれ",
                "あまごい", "サイコフィールド", "のろい", "ソウルビート", "ポルターガイスト", "こらえる", "キングシールド",
                "わるあがき"]


def random_scenario_types(seed: int, max_turns: int = 15) -> dict[str, Any]:
    """タイプの変化と登場時 1 回の特性に絞った組み合わせ。開始直後に `setup` で状態を設定することもある。"""
    from jpoke.data import ABILITIES, ITEMS, MOVES, POKEDEX
    rng = random.Random(seed ^ 0x7E57)
    species = [s for s in _TYPE_SPECIES if s in POKEDEX]
    abilities = [a for a in _TYPE_ABILITIES if a in ABILITIES]
    items = [i for i in _TYPE_ITEMS if i in ITEMS]
    changers = [m for m in _TYPE_CHANGERS if m in MOVES]
    others = [m for m in _TYPE_OTHERS if m in MOVES and m != "わるあがき"]
    teams = []
    for _ in range(2):
        teams.append([{
            "name": n,
            "ability": abilities[rng.randrange(2)] if rng.random() < 0.6 else rng.choice(abilities),
            "item": rng.choice(items),
            "moves": rng.sample(changers, 2) + rng.sample(others, 2),
            "evs": [32, 0, 32, 0, 32, rng.choice([0, 32])],
        } for n in rng.sample(species, 2)])
    commands = []
    for _ in range(2):
        cmds = random_commands(rng, 4, 2, max_turns * 2, switch_rate=0.1)
        commands.append(["MEGAEVOL_" + c[5:] if c.startswith("MOVE_") and rng.random() < 0.15 else c for c in cmds])
    types = [t for t in _tera_types() if t != "ステラ"]
    setup = []
    for _ in range(2):
        s: dict[str, Any] = {}
        if rng.random() < 0.6:
            s["types"] = rng.choice([None, [], rng.sample(types, 1), rng.sample(types, rng.randint(2, 4))])
        if rng.random() < 0.6:
            s["ability_activated"] = rng.random() < 0.7
        setup.append(s or None)
    return {
        "name": f"fuzzt-{seed}",
        "seed": rng.getrandbits(32),
        "teams": teams,
        "commands": commands,
        "max_turns": max_turns,
        "setup": setup,
        "options": {"n_selected": 2},
        "strict": False,
    }


_STATE_SPECIES = ["カビゴン", "ゲッコウガ", "ミミッキュ", "ヘラクロス", "サーナイト", "ニンフィア"]
_STATE_ABILITIES = ["はやおき", "マジックガード", "ふみん", "てんのめぐみ", "ポイズンヒール", "アナライズ", "こんじょう", "あついしぼう"]
_STATE_ITEMS = ["", "たべのこし", "しめつけバンド", "カゴのみ", "フォーカスレンズ", "オボンのみ", "きれいなぬけがら"]
_STATE_MOVES = ["まもる", "みきり", "こらえる", "みちづれ", "れんぞくぎり", "アンコール", "かなしばり", "いちゃもん", "うらみ", "テクスチャー２",
                "じだんだ", "やけっぱち", "であいがしら", "ねこだまし", "ねごと", "いびき", "ねむる", "ねがいごと", "みらいよち", "はめつのねがい",
                "のしかかり", "でんこうせっか", "とんぼがえり", "まとわりつく", "こうそくスピン", "とっておき", "あくび", "どくどく", "みがわり",
                "さいはい", "まねっこ", "リフレッシュ"]


def random_scenario_state(seed: int, max_turns: int = 12) -> dict[str, Any]:
    """途中の盤面の再現 (経過ターン・直前の技・遅れて働く効果・拘束) に絞った組み合わせ。開始直後に `setup` で設定する。"""
    from jpoke.data import ABILITIES, ITEMS, MOVES, POKEDEX
    rng = random.Random(seed ^ 0x57A7E)
    species = [s for s in _STATE_SPECIES if s in POKEDEX]
    abilities = [a for a in _STATE_ABILITIES if a in ABILITIES]
    items = [i for i in _STATE_ITEMS if i in ITEMS]
    moves = [m for m in _STATE_MOVES if m in MOVES]
    teams = [[{
        "name": n, "ability": rng.choice(abilities), "item": rng.choice(items), "moves": rng.sample(moves, 4),
        "evs": [32, 0, 32, 0, 32, rng.choice([0, 32])],
    } for n in rng.sample(species, 2)] for _ in range(2)]
    setup = []
    for team in teams:
        known, s = team[0]["moves"], {}
        if rng.random() < 0.6:
            name, top = rng.choice([("ねむり", 2), ("もうどく", 14), ("こおり", 2), ("まひ", 0)])
            s["ailment"] = {"name": name, "elapsed_turns": rng.randint(0, top)}
            if name == "ねむり" and rng.random() < 0.3:
                s["ailment"]["count"] = rng.randint(1, 3)
        if rng.random() < 0.7:
            s["last_move"] = {"name": rng.choice([*known, *known, "たいあたり", None]), "succeeded": rng.random() < 0.7}
        if rng.random() < 0.6:
            s["side"] = [[n, rng.randint(1, 3), rng.choice([None, rng.randint(0, 120)])]
                         for n in rng.sample(["ねがいごと", "みらいよち", "はめつのねがい"], rng.randint(1, 2))]
        vols: list[dict[str, Any]] = []
        if rng.random() < 0.4:
            vols.append({"name": "バインド", "count": rng.randint(1, 5), "bind_band": rng.random() < 0.5})
        if rng.random() < 0.2:
            vols.append({"name": rng.choice(["アンコール", "かなしばり"]), "count": rng.randint(1, 3), "move_name": rng.choice(known)})
        if rng.random() < 0.2:
            vols.append({"name": "みがわり", "hp": rng.randint(1, 50)})
        if vols:
            s["volatiles"] = vols
        setup.append(s or None)
    # 特性のカウントとひんしの回数 (乱数を分けて、上の抽選の列は変えない)
    extra = random.Random(seed ^ 0xC0417)
    for k, team in enumerate(teams):
        if extra.random() < 0.5:
            team[extra.randrange(2)]["ability"] = extra.choice(["スロースタート", "そうだいしょう"])
            setup[k] = {**(setup[k] or {}), "ability_count": extra.randint(0, 6), "fainted_count": extra.randint(0, 6)}
    # 攻撃を受けた回数と、それ・ひんしの延べ回数で威力が決まる技 (同上)
    extra = random.Random(seed ^ 0x41751)
    for k, team in enumerate(teams):
        if extra.random() < 0.5:
            mon = team[0 if extra.random() < 0.7 else 1]
            mon["moves"] = [extra.choice(["ふんどのこぶし", "おはかまいり"]), *mon["moves"][1:]]
            setup[k] = {**(setup[k] or {}), "times_hit": extra.randint(0, 7), "fainted_count": extra.randint(0, 6)}
    return {
        "name": f"fuzzs-{seed}",
        "seed": rng.getrandbits(32),
        "teams": teams,
        "commands": [random_commands(rng, 4, 2, max_turns * 2, switch_rate=0.12) for _ in range(2)],
        "max_turns": max_turns,
        "setup": setup,
        "options": {"n_selected": 2},
        "strict": False,
    }


@lru_cache(maxsize=None)
def _tera_types() -> list[str]:
    from jpoke.data import TYPES
    return [t for t in TYPES if t]


def main(argv: list[str]) -> int:
    if argv and argv[0] == "--handlerless-moves":
        print(json.dumps(handlerless_moves(), ensure_ascii=False, indent=1))
        return 0
    if not argv:
        print(__doc__)
        return 2
    sc = random_scenario(int(argv[0]))
    text = json.dumps(sc, ensure_ascii=False, indent=1)
    if len(argv) > 1:
        Path(argv[1]).write_text(text + "\n", encoding="utf-8")
    else:
        print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
