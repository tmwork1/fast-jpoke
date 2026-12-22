"""fj-data の生成テーブルを jpoke.data と全件突き合わせる。

`cargo run -p fj-data --example dump` の JSON 出力を読み、jpoke 側の値と比較する。
"""
from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

import pytest

from jpoke import data as D
from jpoke.data.field.global_field import GLOBAL_FIELD
from jpoke.data.field.side_field import SIDE_FIELD
from jpoke.data.field.terrain import TERRAIN
from jpoke.data.field.weather import WEATHER
from jpoke.data.learnset import LEARNSETS
from jpoke.enums import DomainEvent, Event, LethalEvent
from jpoke.model.stats import calc_hp, calc_stat, chmp_to_legacy_effort

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools" / "codegen"))
from gen import handlers_of, resolve_func  # noqa: E402


def _cargo() -> str:
    c = shutil.which("cargo") or str(Path.home() / ".cargo" / "bin" / "cargo")
    return c


@pytest.fixture(scope="module")
def dump() -> dict:
    env = dict(os.environ)
    env["PATH"] = str(Path.home() / ".cargo" / "bin") + os.pathsep + env.get("PATH", "")
    out = subprocess.run(
        [_cargo(), "run", "-q", "-p", "fj-data", "--example", "dump"],
        cwd=ROOT, env=env, check=True, capture_output=True,
    ).stdout
    return json.loads(out.decode("utf-8"))


def _handlers(d) -> list:
    out = []
    for ev, h in handlers_of(d):
        mod, name, arg = resolve_func(h.func)
        if arg is None:
            assert f"{mod}.{name}" == f"{h.func.__module__.rsplit('.', 1)[-1]}.{h.func.__name__}"
        out.append([
            "DomainEvent" if isinstance(ev, DomainEvent) else "Event", ev.name, f"{mod}.{name}", arg,
            h.source, h.subject_spec, h.priority, h.once, h.skip_subject_check, h.allow_fainted_subject,
            sorted(h.ignored_disable_reasons),
        ])
    return out


def _lethal(d) -> list:
    return [[ev.name, f"lethal.{lh.func.__name__}", lh.subject, lh.priority] for ev, lh in d.lethal_handlers.items()]


def _norm_handlers(hs: list) -> list:
    return [h[:10] + [sorted(h[10])] for h in hs]


def test_types_and_chart(dump):
    assert dump["types"] == list(D.TYPES)
    expect = [[D.TYPE_MODIFIER.get(a, {}).get(t, 1.0) for t in D.TYPES] for a in D.TYPES]
    assert dump["type_chart"] == expect


def test_natures(dump):
    assert list(dump["natures"]) == list(D.NATURES)
    assert dump["natures"] == D.NATURE_MODIFIER


def test_events(dump):
    assert dump["events"] == [e.name for e in Event]
    assert dump["domain_events"] == [e.name for e in DomainEvent]
    assert dump["lethal_events"] == [e.name for e in LethalEvent]


def test_species(dump):
    sp = dump["species"]
    assert list(sp) == list(D.POKEDEX)
    import jpoke.data.pokedex as pm
    for name, p in D.POKEDEX.items():
        r = sp[name]
        j = pm.data[name]
        assert r["base"] == p.base, name
        assert r["types"] == p.types, name
        assert r["abilities"] == p.abilities, name
        assert r["weight"] == p.weight, name
        assert r["pre_evolution"] == p.pre_evolution, name
        assert set(r["regulations"]) == p.regulations, name
        assert {k: set(v) for k, v in r["banned_moves"].items()} == {k: set(v) for k, v in p.banned_moves.items()}
        for k in ("showdown_id", "showdown_name", "num", "forme", "height", "evos"):
            assert r[k] == j[k], (name, k)
        assert r["base_forme"] == j["baseForme"]
        assert r["required_item"] == j["requiredItem"]
        assert r["gender_ratio"] == [j["genderRatio"]["M"], j["genderRatio"]["F"]]
        # learnset
        raw = [m for m in LEARNSETS.get(name, []) if m in D.MOVES]
        assert r["learnset_raw"] == raw, name
        assert set(r["learnset"]) == {m for m in raw if "no_effect_in_singles" not in D.MOVES[m].flags}
        # メガ
        base = D.get_mega_base(name)
        assert r["mega_base"] == (list(base) if base else None), name
        exact = {st: f[name] for st, f in D.MEGA_STONES.items() if name in f}
        assert r["megas"] == exact, name


def test_moves(dump):
    mv = dump["moves"]
    assert list(mv) == list(D.MOVES)
    for name, d in D.MOVES.items():
        r = mv[name]
        for k in ("type", "category", "pp", "power", "accuracy", "priority", "crit_ratio", "target", "exist"):
            assert r[k] == getattr(d, k), (name, k)
        mh = None if d.multi_hit is None else {**d.multi_hit, "power_sequence": list(d.multi_hit["power_sequence"])}
        assert r["multi_hit"] == mh, name
        assert set(r["flags"]) == d.flags, name
        assert _norm_handlers(r["handlers"]) == _handlers(d), name
        assert r["lethal_handlers"] == _lethal(d), name


def test_abilities(dump):
    ab = dump["abilities"]
    keys = list(ab)
    assert keys[:len(D.ABILITIES)] == list(D.ABILITIES)
    extra = keys[len(D.ABILITIES):]
    assert set(extra) == {a for p in D.POKEDEX.values() for a in p.abilities} - set(D.ABILITIES)
    for name in extra:
        assert ab[name]["implemented"] is False
    for name, d in D.ABILITIES.items():
        r = ab[name]
        assert r["implemented"] is True
        assert set(r["flags"]) == d.flags, name
        assert _norm_handlers(r["handlers"]) == _handlers(d), name
        assert r["lethal_handlers"] == _lethal(d), name


def test_items(dump):
    it = dump["items"]
    assert list(it) == list(D.ITEMS)
    for name, d in D.ITEMS.items():
        r = it[name]
        for k in ("removable", "fling_power", "no_fling", "power_modifier_by_type", "damage_modifier_by_type",
                  "mega_evolve"):
            assert r[k] == getattr(d, k), (name, k)
        assert set(r["regulations"]) == d.regulations, name
        assert _norm_handlers(r["handlers"]) == _handlers(d), name
        assert r["lethal_handlers"] == _lethal(d), name
    assert dump["mega_stones"] == D.MEGA_STONES
    assert dump["plate_to_type"] == D.PLATE_TO_TYPE
    assert dump["memory_to_type"] == D.MEMORY_TO_TYPE


def test_effects(dump):
    ef = dump["effects"]
    assert list(ef["fields"]) == list(D.FIELDS)
    for name, d in D.FIELDS.items():
        r = ef["fields"][name]
        assert r["max_count"] == d.max_count
        assert _norm_handlers(r["handlers"]) == _handlers(d), name
        assert r["lethal_handlers"] == _lethal(d), name
    assert list(ef["ailments"]) == list(D.AILMENTS)
    for name, d in D.AILMENTS.items():
        r = ef["ailments"][name]
        assert (r["is_sleep"], r["uncurable"]) == (d.is_sleep, d.uncurable)
        assert _norm_handlers(r["handlers"]) == _handlers(d), name
        assert r["lethal_handlers"] == _lethal(d), name
    assert list(ef["volatiles"]) == list(D.VOLATILES)
    for name, d in D.VOLATILES.items():
        r = ef["volatiles"][name]
        assert r["forced"] == d.forced
        assert _norm_handlers(r["handlers"]) == _handlers(d), name
        assert r["lethal_handlers"] == _lethal(d), name
    assert ef["weather_priority"] == D.WEATHER_PRIORITY
    g = ef["field_groups"]
    assert g["weather"] == [""] + list(WEATHER)
    assert g["terrain"] == [""] + list(TERRAIN)
    assert g["global"] == list(GLOBAL_FIELD)
    assert g["side"] == list(SIDE_FIELD)


def test_handler_count(dump):
    """jpoke の Handler 登録総数と一致すること。"""
    n = 0
    for table in ("moves", "abilities", "items"):
        n += sum(len(r["handlers"]) for r in dump[table].values())
    for table in ("fields", "ailments", "volatiles"):
        n += sum(len(r["handlers"]) for r in dump["effects"][table].values())
    expect = sum(len(handlers_of(d)) for t in (D.ABILITIES, D.ITEMS, D.MOVES, D.FIELDS, D.AILMENTS, D.VOLATILES)
                 for d in t.values())
    assert n == expect


def test_stats_grid(dump):
    for level, base, iv, ev, nc, hp, stat in dump["stats_grid"]:
        e = chmp_to_legacy_effort(ev)
        assert hp == calc_hp(level, base, iv, e)
        assert stat == calc_stat(level, base, iv, e, nc)
