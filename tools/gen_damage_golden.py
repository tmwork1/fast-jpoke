"""calc_damages のゴールデンケースを jpoke から生成する (P2-C)。

ハンドラが一切登録されない状況 (特性なし・持ち物なし・ハンドラを持たない攻撃技) で、
種族・レベル・性格・個体値・努力値・ランク・テラスタル・急所をランダムに振り、
`Battle.calc_damages` の 16 段階ダメージ列を記録する。

使い方: .venv/Scripts/python.exe tools/gen_damage_golden.py [N]
出力: crates/fj-core/src/engine/damage_golden.txt

行形式 (タブ区切り 4 列):
  攻撃側 \t 防御側 \t 技 急所(0/1) \t ダメージ列
  ポケモン = "種族 レベル 性格 個体値 努力値 ランク(atk,def,spa,spd) テラ(-=なし) ステラ消費済み(0/1)"
    個体値は全 31 なら "-"、ランクは全 0 なら "-"、それ以外はカンマ区切り。
  ダメージ列 = "先頭値:差分15桁" (差分が全て 0..9 のとき) または 16 個のカンマ区切り。
  実数値は Rust 側で fj_data::stats から再計算する (jpoke と一致することは Phase 1 で全件検証済み)。
"""
import random
import sys
from pathlib import Path

from jpoke import Pokemon
from jpoke.data.move import MOVES
from jpoke.data.pokedex import POKEDEX
from jpoke.testing import start_battle

OUT = Path(__file__).resolve().parent.parent / "crates" / "fj-core" / "src" / "engine" / "damage_golden.txt"
NATURES = ["まじめ", "いじっぱり", "ひかえめ", "ずぶとい", "おだやか", "おくびょう", "ようき",
           "さみしがり", "むじゃき", "れいせい", "なまいき", "わんぱく", "しんちょう", "うっかりや"]
TYPES = ["ノーマル", "ほのお", "みず", "でんき", "くさ", "こおり", "かくとう", "どく", "じめん", "ひこう",
         "エスパー", "むし", "いわ", "ゴースト", "ドラゴン", "あく", "はがね", "フェアリー", "ステラ"]
BOOSTS = ("atk", "def", "spa", "spd")


def attack_moves() -> list[str]:
    out = []
    for name, d in MOVES.items():
        if name.startswith("_") or d.category == "status" or not d.power or d.handlers:
            continue
        out.append(name)
    return out


def rand_evs(rng: random.Random) -> list[int]:
    evs = [0] * 6
    budget = 66
    for i in rng.sample(range(6), 6):
        v = min(budget, rng.randint(0, 32))
        evs[i] = v
        budget -= v
    return evs


def make_mon(rng: random.Random, species: str, move: str | None) -> tuple[Pokemon, dict]:
    level = rng.choice([50, 50, 50, rng.randint(1, 100)])
    nature = rng.choice(NATURES)
    mon = Pokemon(species, nature=nature, level=level, move_names=[move] if move else None)
    ivs = [31] * 6 if rng.random() < 0.7 else [rng.choice([31, rng.randint(0, 31)]) for _ in range(6)]
    evs = rand_evs(rng)
    mon.set_ivs(ivs)
    mon.set_evs(evs)
    boosts = [rng.choice([0, 0, rng.randint(-6, 6)]) for _ in BOOSTS]
    tera = rng.choice(TYPES) if rng.random() < 0.25 else None
    stellar = 1 if tera == "ステラ" and rng.random() < 0.5 else 0
    spec = dict(species=species, level=level, nature=nature, ivs=ivs, evs=evs, boosts=boosts,
                tera=tera, stellar=stellar)
    return mon, spec


def apply_spec(battle, mon, spec, move_type: str):
    for s, v in zip(BOOSTS, spec["boosts"]):
        mon.boosts[s] = v
    if spec["tera"]:
        mon.tera_type = spec["tera"]
        mon.is_terastallized = True
        if spec["stellar"]:
            mon.stellar_boosted_types.add(move_type)


def fmt(mon, spec) -> str:
    j = lambda xs: ",".join(str(x) for x in xs)  # noqa: E731
    ivs = "-" if all(v == 31 for v in spec["ivs"]) else j(spec["ivs"])
    boosts = "-" if not any(spec["boosts"]) else j(spec["boosts"])
    return " ".join([spec["species"], str(spec["level"]), spec["nature"], ivs, j(spec["evs"]),
                     boosts, spec["tera"] or "-", str(spec["stellar"])])


def fmt_rolls(dmg: list[int]) -> str:
    diffs = [b - a for a, b in zip(dmg, dmg[1:])]
    if all(0 <= x <= 9 for x in diffs):
        return f"{dmg[0]}:" + "".join(map(str, diffs))
    return ",".join(map(str, dmg))


def main(n: int):
    rng = random.Random(20261220)
    moves = attack_moves()
    # イカサマ・ボディプレス・サイコショック系 (physical_damage) を確実に含める
    specials = [m for m in moves if m in ("イカサマ", "ボディプレス") or MOVES[m].flags and "physical_damage" in MOVES[m].flags]
    species = [s for s in POKEDEX if s]
    lines = []
    while len(lines) < n:
        move = rng.choice(specials) if rng.random() < 0.1 else rng.choice(moves)
        att, aspec = make_mon(rng, rng.choice(species), move)
        dfn, dspec = make_mon(rng, rng.choice(species), None)
        battle = start_battle([att], [dfn], terastal=True)
        a, d = battle.actives
        mv = a.moves[0]
        apply_spec(battle, a, aspec, mv.type)
        apply_spec(battle, d, dspec, mv.type)
        if battle.events.handlers:
            continue  # ハンドラが登録される状況は対象外
        crit = rng.random() < 0.2
        dmg = battle.calc_damages(a, d, mv, critical=crit)
        assert len(dmg) == 16
        lines.append(f"{fmt(a, aspec)}\t{fmt(d, dspec)}\t{move} {int(crit)}\t{fmt_rolls(dmg)}")
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print(f"wrote {len(lines)} cases -> {OUT} (moves={len(moves)}, specials={specials})")


if __name__ == "__main__":
    main(int(sys.argv[1]) if len(sys.argv) > 1 else 1200)
