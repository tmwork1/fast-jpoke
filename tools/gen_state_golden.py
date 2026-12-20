"""fj-core state (P2-A) 単体テスト用ゴールデン値を jpoke から生成する。

使い方: .venv/Scripts/python.exe tools/gen_state_golden.py
出力: crates/fj-core/src/state/state_golden.rs

- STATS: (種族, 性格, レベル, 個体値, 努力値) → 実数値 (jpoke `Pokemon` の `_stats`)。
  種族・性格は全件から擬似乱数で抽出 (固定 seed)。ヌケニンを必ず含める。
- WEIGHTS: (種族, 特性, 道具) → `Pokemon.weight`。
- HP_POLICY: (種族, 被ダメ, 新努力値, policy) → (hp, max_hp)。
"""
from pathlib import Path
from random import Random

from jpoke.data.nature import NATURE_MODIFIER
from jpoke.data.pokedex import POKEDEX
from jpoke.model import Pokemon

OUT = Path(__file__).resolve().parent.parent / "crates" / "fj-core" / "src" / "state" / "state_golden.rs"

rng = Random(20261220)
species = list(POKEDEX)
natures = list(NATURE_MODIFIER)


def stats_cases(n: int):
    picks = [rng.choice(species) for _ in range(n)]
    picks[0] = "ヌケニン"
    for name in picks:
        nature = rng.choice(natures)
        level = rng.choice([1, 50, 50, 50, 100, rng.randint(1, 100)])
        ivs = [rng.choice([0, 31, rng.randint(0, 31)]) for _ in range(6)]
        evs = [rng.choice([0, 32, rng.randint(0, 32)]) for _ in range(6)]
        p = Pokemon(name, nature=nature, level=level)
        p.set_ivs(ivs)
        p.set_evs(evs)
        yield name, nature, level, ivs, evs, list(p._stats), p.hp


def weight_cases(n: int):
    combos = [("", ""), ("ライトメタル", ""), ("ヘヴィメタル", ""), ("", "かるいし"),
              ("ライトメタル", "かるいし"), ("ヘヴィメタル", "かるいし")]
    for _ in range(n):
        name = rng.choice(species)
        ab, it = rng.choice(combos)
        p = Pokemon(name, ability_name=ab, item_name=it)
        yield name, ab, it, p.weight


def hp_policy_cases(n: int):
    for _ in range(n):
        name = rng.choice(species)
        p = Pokemon(name)
        dmg = rng.randint(0, p.max_hp)
        p.hp = p.max_hp - dmg
        evs = [rng.randint(0, 32) for _ in range(6)]
        policy = rng.choice(["keep_absolute", "keep_ratio", "reset"])
        p.set_evs(evs, hp_policy=policy)
        yield name, dmg, evs, policy, p.hp, p.max_hp


def rs_str(s: str) -> str:
    return '"' + s + '"'


def main() -> None:
    lines = [
        "//! 生成物: tools/gen_state_golden.py (手編集禁止)。jpoke の実数値・体重・HP 追従。",
        "",
        "/// (種族, 性格, レベル, 個体値, 努力値, 実数値, hp)。",
        "#[rustfmt::skip]",
        "pub const STATS: &[(&str, &str, u8, [u8; 6], [u8; 6], [u16; 6], u16)] = &[",
    ]
    for name, nature, level, ivs, evs, stats, hp in stats_cases(600):
        lines.append(f"({rs_str(name)},{rs_str(nature)},{level},{ivs},{evs},{stats},{hp}),")
    lines += ["];", "", "/// (種族, 特性, 道具, 体重)。", "#[rustfmt::skip]",
              "pub const WEIGHTS: &[(&str, &str, &str, f64)] = &["]
    for name, ab, it, w in weight_cases(200):
        lines.append(f"({rs_str(name)},{rs_str(ab)},{rs_str(it)},{float(w)!r}),")
    lines += ["];", "", "/// (種族, 被ダメ, 新努力値, policy, hp, max_hp)。", "#[rustfmt::skip]",
              "pub const HP_POLICY: &[(&str, u16, [u8; 6], &str, u16, u16)] = &["]
    for name, dmg, evs, policy, hp, mx in hp_policy_cases(120):
        lines.append(f"({rs_str(name)},{dmg},{evs},{rs_str(policy)},{hp},{mx}),")
    lines += ["];", ""]
    lines = [ln if ln.startswith("//") else ln.replace(", ", ",") for ln in lines]
    OUT.write_text("\n".join(lines), encoding="utf-8", newline="\n")
    print(f"wrote {OUT}")


if __name__ == "__main__":
    main()
