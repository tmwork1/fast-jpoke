"""TeamSpec ヘルパ: bot 形の入力 (種族・性格・能力ポイント・道具・特性・技・テラス) から
`fast_jpoke.Battle` / `PreparedTeam` / `check_team` に渡す TeamSpec (= jpoke `Player.add_pokemon` の
キーワード引数 dict の列) を作る。

- `mon_spec(...)`: 1 体分の dict を正規化して作る。
- `from_build(obj)`: bot の `PokemonBuild` / `meta.Build` (`to_kwargs()` を持つ)、kwargs 形 Mapping、
  `species`/`moves`/... 属性を持つ任意オブジェクトから 1 体分を作る。
- `team_spec(builds, megaevolved=...)`: 複数体。
- `validate_spec(spec)`: 名前の既知判定 (compat.data 基準)。評価可否の最終判定は `fast_jpoke.check_team`。
"""
from __future__ import annotations

from collections.abc import Iterable, Mapping, Sequence
from typing import Any

__all__ = [
    "STAT_KEYS", "MonSpec", "mon_spec", "from_build", "team_spec", "validate_spec", "mega_name",
    "normalize_stats",
]

#: jpoke の能力値キー (HP, 攻撃, 防御, 特攻, 特防, 素早さ)。
STAT_KEYS: tuple[str, ...] = ("hp", "atk", "def", "spa", "spd", "spe")

# 別名 → jpoke キー (bot・ツールで見かける表記)
_STAT_ALIASES: dict[str, str] = {
    **{k: k for k in STAT_KEYS},
    "H": "hp", "A": "atk", "B": "def", "C": "spa", "D": "spd", "S": "spe",
    "attack": "atk", "defense": "def", "special_attack": "spa", "special_defense": "spd", "speed": "spe",
    "spatk": "spa", "spdef": "spd",
}

MonSpec = dict[str, Any]

EV_MAX = 32


def normalize_stats(values: Mapping[str, int] | Sequence[int] | None, *, what: str = "evs",
                    lo: int = 0, hi: int | None = None) -> dict[str, int] | list[int] | None:
    """能力値指定を jpoke 形へ。Mapping は指定キーだけの dict (部分上書き)、6 要素列は list (全置換)。"""
    if values is None:
        return None
    if isinstance(values, Mapping):
        out: dict[str, int] = {}
        for k, v in values.items():
            key = _STAT_ALIASES.get(k) if isinstance(k, str) else None
            if key is None:
                raise ValueError(f"{what}: 不明な能力値キー {k!r} (使えるのは {', '.join(STAT_KEYS)})")
            out[key] = _check_int(v, what, key, lo, hi)
        return out
    if isinstance(values, (str, bytes)) or not isinstance(values, Sequence):
        raise TypeError(f"{what}: Mapping か 6 要素の列を指定してください: {values!r}")
    if len(values) != 6:
        raise ValueError(f"{what}: 列は 6 要素 (H A B C D S) が必要: {list(values)!r}")
    return [_check_int(v, what, STAT_KEYS[i], lo, hi) for i, v in enumerate(values)]


def _check_int(v: Any, what: str, key: str, lo: int, hi: int | None) -> int:
    if isinstance(v, bool) or not isinstance(v, int):
        raise TypeError(f"{what}[{key}]: 整数が必要: {v!r}")
    if v < lo or (hi is not None and v > hi):
        raise ValueError(f"{what}[{key}]={v} は範囲外 ({lo}..{'' if hi is None else hi})")
    return v


def mega_name(species: str, item: str) -> str:
    """メガストーンを持つ種族のメガ形態名 (対応しなければ species のまま。bot `decision._mega_name` と同じ)。"""
    from fast_jpoke.compat.data import MEGA_STONES
    return MEGA_STONES.get(item, {}).get(species, species)


def mon_spec(species: str, moves: Iterable[str] | None = None, *, item: str | None = "",
             ability: str | None = "", nature: str | None = "まじめ",
             evs: Mapping[str, int] | Sequence[int] | None = None,
             ivs: Mapping[str, int] | Sequence[int] | None = None,
             tera_type: str | None = None, level: int = 50, gender: str = "",
             megaevolved: bool = False, resolve: bool = False) -> MonSpec:
    """1 体分の TeamSpec 要素 (jpoke `add_pokemon` の kwargs 形)。

    - item/ability/nature の None は jpoke 既定 ("" / "" / "まじめ") に読み替える (bot `meta.Build` の None)。
    - evs は能力ポイント 0..32 (Champions 形式)。Mapping は指定キーのみ上書き、6 要素列は全置換 (jpoke と同じ)。
    - megaevolved=True: name をメガ形態名にする (bot `decision._own_kwargs` と同じ)。
    - resolve=True: name を `fast_jpoke.data.resolve_species` で POKEDEX の名前へ寄せる (ネイティブが必要)。
    """
    if not isinstance(species, str) or not species:
        raise ValueError(f"species が空: {species!r}")
    name = species
    if resolve:
        from fast_jpoke import data as fj_data
        name = fj_data.resolve_species(name)
    item = item or ""
    if megaevolved:
        name = mega_name(name, item)
    if moves is None:
        move_list: list[str] = []
    elif isinstance(moves, str):
        raise TypeError(f"moves は技名の列: {moves!r}")
    else:
        move_list = list(moves)
    if isinstance(level, bool) or not isinstance(level, int) or not 1 <= level <= 100:
        raise ValueError(f"level は 1..100: {level!r}")
    spec: MonSpec = {
        "name": name,
        "gender": gender or "",
        "nature": nature or "まじめ",
        "level": level,
        "ability": ability or "",
        "item": item,
        "moves": move_list,
        "tera_type": tera_type or None,
    }
    ev = normalize_stats(evs, what="evs", hi=EV_MAX)
    if ev is not None:
        spec["evs"] = ev
    iv = normalize_stats(ivs, what="ivs")
    if iv is not None:
        spec["ivs"] = iv
    return spec


_KW_KEYS = ("name", "gender", "nature", "level", "ability", "item", "moves", "tera_type", "evs", "ivs")


def from_build(obj: Any, *, megaevolved: bool = False, resolve: bool = False) -> MonSpec:
    """bot の型 (`PokemonBuild`/`meta.Build` 等)・kwargs 形 Mapping・属性オブジェクトから 1 体分。"""
    if hasattr(obj, "to_kwargs") and callable(obj.to_kwargs):
        kw = dict(obj.to_kwargs())
    elif isinstance(obj, Mapping):
        kw = dict(obj)
    else:
        kw = {k: getattr(obj, k) for k in ("species", "moves", "item", "ability", "nature", "evs", "ivs",
                                          "tera_type", "level", "gender") if hasattr(obj, k)}
    if "species" in kw:
        if "name" in kw:
            raise ValueError("name と species の両方が指定されています")
        kw["name"] = kw.pop("species")
    unknown = set(kw) - set(_KW_KEYS)
    if unknown:
        raise ValueError(f"不明なキー: {sorted(unknown)}")
    if "name" not in kw:
        raise ValueError(f"種族名 (name/species) がありません: {obj!r}")
    name = kw.pop("name")
    evs = kw.pop("evs", None) or None    # bot は空 dict = 指定なし
    level = kw.pop("level", None)
    return mon_spec(name, kw.pop("moves", None), evs=evs,
                    level=50 if level is None else level,
                    megaevolved=megaevolved, resolve=resolve,
                    **{k: v for k, v in kw.items()})


def team_spec(builds: Iterable[Any], *, megaevolved: Iterable[bool] | None = None,
              resolve: bool = False) -> list[MonSpec]:
    """複数体の TeamSpec。megaevolved は各個体のメガシンカ済みフラグ (bot `OwnMonState.megaevolved`)。"""
    items = list(builds)
    flags = [False] * len(items) if megaevolved is None else list(megaevolved)
    if len(flags) != len(items):
        raise ValueError(f"megaevolved の長さ {len(flags)} != 体数 {len(items)}")
    return [from_build(b, megaevolved=m, resolve=resolve) for b, m in zip(items, flags)]


def validate_spec(spec: Mapping[str, Any]) -> list[str]:
    """名前が jpoke のデータに無い等の問題点 (空 = 問題なし)。未移植効果の判定は `fast_jpoke.check_team`。"""
    from fast_jpoke.compat.data import ABILITIES, ITEMS, MEGA_STONES, MOVES, NATURE_MODIFIER, POKEDEX, TYPES
    errs: list[str] = []
    name = spec.get("name", "")
    if name not in POKEDEX:
        errs.append(f"種族名が不明: {name!r}")
    moves = list(spec.get("moves") or [])
    for m in moves:
        if m not in MOVES:
            errs.append(f"{name}: 技名が不明: {m!r}")
    if len(moves) > 4:
        errs.append(f"{name}: 技が 4 個超 ({len(moves)})")
    item = spec.get("item") or ""
    if item and item not in ITEMS and item not in MEGA_STONES:
        errs.append(f"{name}: 道具名が不明: {item!r}")
    ability = spec.get("ability") or ""
    if ability and ability not in ABILITIES:
        errs.append(f"{name}: 特性名が不明: {ability!r}")
    nature = spec.get("nature") or "まじめ"
    if nature not in NATURE_MODIFIER:
        errs.append(f"{name}: 性格が不明: {nature!r}")
    tera = spec.get("tera_type")
    if tera and tera not in TYPES:
        errs.append(f"{name}: テラスタイプが不明: {tera!r}")
    return errs
