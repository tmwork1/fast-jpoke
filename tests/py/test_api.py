"""fj-py の PyO3 面 (データ・Battle・設定クラス)。最小の手作りチームで検証する。"""
from __future__ import annotations

import pytest

from .conftest import GARCHOMP, PIKA, SNORLAX, n

d = n.data


# ---------------------------------------------------------------- data

def test_species_move_dicts():
    s = d.species("ピカチュウ")
    assert s["types"] == ["でんき"] and s["base"] == [35, 55, 40, 50, 50, 90] and s["weight"] == 6.0
    m = d.move("10まんボルト")
    assert (m["type"], m["category"], m["power"], m["accuracy"], m["priority"]) == ("でんき", "special", 90, 100, 0)
    assert d.move("つるぎのまい")["power"] is None
    assert d.move("つるぎのまい")["category"] == "status"


def test_data_matches_jpoke_samples():
    jd = pytest.importorskip("jpoke.data")
    for name in ("ピカチュウ", "ガブリアス", "メガリザードンX"):
        p = jd.POKEDEX[name]
        s = d.species(name)
        assert s["types"] == list(p.types) and s["base"] == list(p.base) and s["weight"] == p.weight
        assert s["abilities"] == list(p.abilities)
    for name in ("10まんボルト", "じしん", "でんこうせっか"):
        mv = jd.MOVES[name]
        m = d.move(name)
        assert (m["type"], m["category"], m["power"], m["accuracy"], m["pp"], m["priority"]) == (
            mv.type, mv.category, mv.power, mv.accuracy, mv.pp, mv.priority)
    assert d.nature("いじっぱり") == list(jd.NATURE_MODIFIER["いじっぱり"])


def test_type_effectiveness():
    assert d.type_effectiveness("でんき", ["みず", "ひこう"]) == 4.0
    assert d.type_effectiveness("じめん", ["ひこう"]) == 0.0
    assert d.type_chart()["ほのお"]["くさ"] == 2.0
    with pytest.raises(n.UnknownNameError):
        d.type_effectiveness("ないタイプ", ["みず"])


def test_type_effectiveness_vs_jpoke():
    jd = pytest.importorskip("jpoke.data")
    get = jd.get_type_effectiveness
    types = d.all_names("type")
    assert types == [t for t in jd.TYPES if t]
    for a in types:
        for x in types:
            assert d.type_effectiveness(a, [x]) == get(a, [x]), (a, x)


def test_is_known_and_names():
    assert d.is_known("species", "ピカチュウ") and not d.is_known("species", "ピカチュ")
    assert d.is_known("item", "こだわりスカーフ") and d.is_known("item", "")  # jpoke ITEMS は "" を持つ
    assert not d.is_known("species", "")
    assert d.is_known("nature", "ようき") and d.is_known("ability", "いかく") and d.is_known("type", "でんき")
    with pytest.raises(ValueError):
        d.is_known("foo", "x")
    names = d.all_names("species")
    assert names[0] == next(iter(pytest.importorskip("jpoke.data").POKEDEX))
    assert "" not in d.all_names("item")


def test_resolve_species():
    assert d.resolve_species("ピカチュウ") == "ピカチュウ"
    assert d.resolve_species("ピカチュウ(なにか)") == "ピカチュウ"
    assert d.resolve_species("まったく無い名前") == "まったく無い名前"
    # 括弧なしの種族名が無いフォルム違い (POKEDEX 順で最初のフォルム)
    forms = [s for s in d.all_names("species") if "(" in s]
    base = forms[0].split("(")[0]
    if not d.is_known("species", base):
        assert d.resolve_species(base) == forms[0]


# ---------------------------------------------------------------- PreparedTeam / check_team

def test_prepared_team_same_as_spec(team):
    pt = n.PreparedTeam(team)
    assert len(pt) == 3 and pt.names == ["ピカチュウ", "カビゴン", "ガブリアス"]
    a = n.Battle(team, team, seed=3)
    b = n.Battle(pt, pt, seed=3)
    for x in (a, b):
        x.start(([0, 1, 2], [0, 1, 2]))
        x.play_out(30)
    assert a.team(0) == b.team(0) and a.team(1) == b.team(1) and a.turn == b.turn


def test_evs_ivs_forms():
    base = n.Battle([dict(name="ピカチュウ")], [dict(name="ピカチュウ")], n_selected=1).team(0)[0]["stats"]
    for evs in ({"spe": 32}, {"S": 32}, [0, 0, 0, 0, 0, 32]):
        st = n.Battle([dict(name="ピカチュウ", evs=evs)], [dict(name="ピカチュウ")], n_selected=1).team(0)[0]["stats"]
        assert st[5] > base[5] and st[:5] == base[:5]
    st = n.Battle([dict(name="ピカチュウ", ivs={"atk": 0})], [dict(name="ピカチュウ")], n_selected=1).team(0)[0]
    assert st["stats"][1] < base[1] and st["hp"] == st["max_hp"]


def test_stats_match_jpoke():
    jpoke = pytest.importorskip("jpoke")
    spec = dict(name="ガブリアス", nature="ようき", level=50, evs={"atk": 32, "spe": 32}, ivs={"spa": 0},
                moves=["じしん"], ability="さめはだ", item="こだわりスカーフ")
    p = jpoke.Player("a")
    mon = p.add_pokemon(**spec)
    t = n.Battle([spec], [spec], n_selected=1).team(0)[0]
    stats = list(mon.stats.values()) if isinstance(mon.stats, dict) else list(mon.stats)
    assert t["stats"] == stats and t["max_hp"] == mon.max_hp


def test_check_team():
    assert n.check_team([PIKA, SNORLAX]) == []
    errs = n.check_team([dict(name="ピカチュウ", moves=["はねる"] * 5), dict(name="x"), dict(name="ピカチュウ", foo=1)])
    assert len(errs) == 3 and errs[0].startswith("0:") and "4 個まで" in errs[0]
    assert "不明な種族名" in errs[1] and "未知のキー" in errs[2]
    assert n.check_team([]) == ["team: 1〜6 体 (0 体)"]


# ---------------------------------------------------------------- Battle

def test_start_step_state(battle):
    assert battle.turn == 0 and battle.phase == "" and not battle.finished and battle.winner is None
    assert battle.selected(0) == [0, 1, 2] and battle.active_index(0) == 0
    assert battle.available_commands(0) == ["MOVE_0", "MOVE_1", "SWITCH_1", "SWITCH_2"]
    hp0 = battle.team(1)[0]["hp"]
    battle.step("MOVE_0", "MOVE_1")
    assert battle.turn == 1 and battle.team(1)[0]["hp"] < hp0
    logs = battle.event_logs()
    assert logs and all(e["turn"] == 1 for e in logs) and {"seq", "idx", "log", "payload", "pokemon"} <= set(logs[0])
    mon = battle.team(0)[0]
    assert set(mon) >= {"name", "hp", "max_hp", "ailment", "boosts", "moves", "item", "ability",
                        "megaevolved", "revealed", "stats"}
    assert mon["moves"][0]["name"] == "10まんボルト" and mon["moves"][0]["pp"] < d.move("10まんボルト")["pp"]


def test_step_matches_jpoke(team):
    jpoke = pytest.importorskip("jpoke")
    players = []
    for nm in ("a", "b"):
        p = jpoke.Player(nm)
        for spec in team:
            p.add_pokemon(**spec)
        players.append(p)
    jb = jpoke.Battle(*players, seed=11, n_selected=3, terastal=False)
    jb.start()
    fb = n.Battle(team, team, seed=11)
    fb.start(([0, 1, 2], [0, 1, 2]))
    for c0, c1 in (("MOVE_0", "MOVE_0"), ("MOVE_1", "SWITCH_2"), ("SWITCH_1", "MOVE_0")):
        jb.step({players[0]: jpoke.Command[c0], players[1]: jpoke.Command[c1]})
        fb.step(c0, c1)
        for seat, p in enumerate(players):
            assert [m.hp for m in jb.get_team(p)] == [m["hp"] for m in fb.team(seat)]
    att, dfn = jb.get_active(players[0]), jb.get_active(players[1])
    ai = jb.get_team(players[0]).index(att)
    di = jb.get_team(players[1]).index(dfn)
    for mv in att.moves:
        assert fb.calc_damages((0, ai), (1, di), mv.name) == jb.calc_damages(att, dfn, mv.name)


def test_calc_damages_slot_and_name(battle):
    assert battle.calc_damages((0, 0), (1, 0), 0) == battle.calc_damages((0, 0), (1, 0), "10まんボルト")
    assert battle.calc_damages((0, 0), (1, 0), "10まんボルト", critical=True)[0] > \
        battle.calc_damages((0, 0), (1, 0), "10まんボルト")[0]
    # 控え (防御側) への問い合わせ (bot _switch_risks の用途)
    assert battle.calc_damages((1, 0), (0, 2), "でんこうせっか")[0] > 0
    with pytest.raises(IndexError):
        battle.calc_damages((0, 0), (1, 0), 7)


def test_sync_setters(battle):
    battle.set_hp(0, 1, 10)
    assert battle.team(0)[1]["hp"] == 10
    battle.set_hp(0, 1, 10**6)
    assert battle.team(0)[1]["hp"] == battle.team(0)[1]["max_hp"]
    battle.set_pp(0, 0, 0, 3)
    assert battle.team(0)[0]["moves"][0]["pp"] == 3
    assert battle.set_ailment(0, 1, "まひ") and battle.team(0)[1]["ailment"] == "まひ"
    assert battle.set_ailment(0, 1, "") and battle.team(0)[1]["ailment"] == ""
    assert battle.modify_stats(0, 0, {"atk": 2, "spe": -1, "def": 0})
    assert battle.team(0)[0]["boosts"]["atk"] == 2 and battle.team(0)[0]["boosts"]["spe"] == -1
    assert not battle.modify_stats(0, 0, {})
    assert battle.set_weather("あめ", 3) and battle.set_terrain("エレキフィールド", 4)
    assert battle.activate_side_field(1, "リフレクター", 5) and battle.activate_global_field("トリックルーム", 5)
    f = battle.field()
    assert f["weather"] == ("あめ", 3) and f["terrain"] == ("エレキフィールド", 4)
    assert f["sides"] == [{}, {"リフレクター": 5}] and f["global"] == {"トリックルーム": 5}
    with pytest.raises(IndexError):
        battle.set_hp(2, 0, 1)
    with pytest.raises(IndexError):
        battle.set_hp(0, 5, 1)


def test_modify_stats_mirror_armor_without_source():
    """ミラーアーマーの個体に能力ランク低下を同期しても例外にならず、そのまま下がる。"""
    armor = {"name": "アーマーガア", "ability": "ミラーアーマー", "moves": ["てっぺき"]}
    b = n.Battle([armor], [SNORLAX], n_selected=1)
    b.start(([0], [0]))
    assert b.modify_stats(0, 0, {"def": -1})
    assert b.team(0)[0]["boosts"]["def"] == -1 and not any(b.team(1)[0]["boosts"].values())


@pytest.mark.parametrize("ability, item", [
    ("まけんき", ""), ("かちき", ""), ("あまのじゃく", ""), ("たんじゅん", ""), ("クリアボディ", ""), ("ミラーアーマー", ""),
    ("", "しろいハーブ"), ("", "だっしゅつパック"), ("", "クリアチャーム")])
def test_set_boosts_is_absolute_and_silent(ability, item):
    """特性・持ち物・しろいきりを働かせず、指定値がそのまま入る。無い能力は 0 に戻る。"""
    me = {"name": "カビゴン", "ability": ability, "item": item, "moves": ["てっぺき"]}
    b = n.Battle([me, PIKA], [{**SNORLAX, "ability": "びんじょう"}], n_selected=1)
    b.start(([0], [0]))
    b.activate_side_field(0, "しろいきり", 5)
    n_logs = len(b.event_logs(None))
    b.set_boosts(0, 0, {"spe": 3})
    b.set_boosts(0, 0, {"def": -1, "atk": 2, "accuracy": -6, "evasion": 6})
    m = b.team(0)[0]
    assert m["boosts"] == {"atk": 2, "def": -1, "spa": 0, "spd": 0, "spe": 0, "accuracy": -6, "evasion": 6}
    assert m["item"] == item and b.active_index(0) == 0 and len(b.event_logs(None)) == n_logs
    assert not any(b.team(1)[0]["boosts"].values())


@pytest.mark.parametrize("bad", [{"atk": 7}, {"atk": -7}, {"hp": 1}, {"xxx": 1}])
def test_set_boosts_rejects_invalid(battle, bad):
    battle.set_boosts(0, 0, {"def": 1})
    with pytest.raises(ValueError):
        battle.set_boosts(0, 0, {"spe": 1, **bad})
    assert battle.team(0)[0]["boosts"]["def"] == 1 and battle.team(0)[0]["boosts"]["spe"] == 0


def _protean_battle():
    me = {"name": "ゲッコウガ", "ability": "へんげんじざい", "moves": ["れいとうビーム"]}
    b = n.Battle([me, SNORLAX], [{**SNORLAX, "moves": ["てっぺき"]}], n_selected=1)
    b.start(([0], [0]))
    return b


@pytest.mark.parametrize("types", [["こおり"], ["みず", "あく", "くさ"], []])
def test_set_type_override_is_silent_and_kept_by_copy_and_step(types):
    b = _protean_battle()
    n_logs = len(b.event_logs(None))
    b.set_type_override(0, 0, types)
    b.set_ability_activated(0, 0)
    assert b.get_type_override(0, 0) == types == b.team(0)[0]["types"] and len(b.event_logs(None)) == n_logs
    c = b.copy()
    c.step("MOVE_0", "MOVE_0")        # 使用済みなので、こおり技を使っても変わらない
    assert c.get_type_override(0, 0) == types and c.get_ability_activated(0, 0)
    b.set_ability_activated(0, 0, False)
    b.step("MOVE_0", "MOVE_0")        # 未使用なら変わる (既に こおり なら発動しない)
    assert b.get_type_override(0, 0) == ["こおり"] and b.get_ability_activated(0, 0) == (types != ["こおり"])


def _count_battle(ability):
    me = {"name": "カビゴン", "ability": ability, "moves": ["のしかかり"]}
    b = n.Battle([me, SNORLAX], [{**SNORLAX, "moves": ["てっぺき"]}] * 2, n_selected=2, open_sheet=True)
    b.start(([0, 1], [0, 1]))
    return b


def test_set_ability_count_and_fainted_count():
    b = _count_battle("そうだいしょう")
    base, n_logs = b.calc_damages((0, 0), (1, 0), "のしかかり")[0], len(b.event_logs(None))
    b.set_ability_count(0, 0, 2)
    b.set_fainted_count(0, 1)
    assert (b.get_ability_count(0, 0), b.get_fainted_count(0), len(b.event_logs(None))) == (2, 1, n_logs)
    assert 1.15 < b.calc_damages((0, 0), (1, 0), "のしかかり")[0] / base < 1.25
    b.step("SWITCH_1", "MOVE_0")
    with pytest.raises(ValueError):
        b.set_ability_count(0, 0, 1)
    b.step("SWITCH_0", "MOVE_0")
    assert b.get_ability_count(0, 0) == 1       # 登場し直すと、延べ回数から決め直す
    b.set_ability_count(0, 0, 9)
    assert b.get_ability_count(0, 0) == 5
    for bad in (lambda: b.set_ability_count(0, 0, -1), lambda: b.set_fainted_count(0, -1)):
        with pytest.raises(ValueError):
            bad()


def test_slow_start_count_ends_after_remaining_turn():
    b = _count_battle("スロースタート")
    slow = b.calc_damages((0, 0), (1, 0), "のしかかり")[0]
    b.set_ability_count(0, 0, 4)
    assert b.copy().calc_damages((0, 0), (1, 0), "のしかかり")[0] == slow
    b.step("MOVE_0", "SWITCH_1")
    assert b.get_ability_count(0, 0) == 5 and b.calc_damages((0, 0), (1, 1), "のしかかり")[0] > slow * 1.8


def test_set_times_hit_decides_rage_fist_power():
    b = n.Battle([{"name": "コノヨザル", "moves": ["ふんどのこぶし"]}, SNORLAX],
                 [{"name": "ピカチュウ", "moves": ["ダブルアタック"]}] * 2, n_selected=2, open_sheet=True)
    b.start(([0, 1], [0, 1]))
    base, n_logs = b.calc_damages((0, 0), (1, 0), "ふんどのこぶし")[0], len(b.event_logs(None))
    b.set_times_hit(0, 0, 3)
    assert (b.get_times_hit(0, 0), len(b.event_logs(None))) == (3, n_logs)
    assert 3.7 < b.calc_damages((0, 0), (1, 0), "ふんどのこぶし")[0] / base < 4.3      # 50 → 200
    b.step("SWITCH_1", "MOVE_0")
    assert (b.get_times_hit(0, 0), b.get_times_hit(0, 1)) == (0, 2)                     # 退場で 0、連続技は 2 回
    for bad in (lambda: b.set_times_hit(0, 0, 1), lambda: b.set_times_hit(0, 1, -1)):
        with pytest.raises(ValueError):
            bad()


def test_set_type_override_none_restores_original():
    b = _protean_battle()
    b.set_volatile(0, 0, "みずびたし")
    b.set_type_override(0, 0, None)
    assert b.get_type_override(0, 0) is None and b.team(0)[0]["types"] == ["みず", "あく"]


def test_type_override_and_activated_reset_on_switch():
    b = n.Battle([{"name": "ゲッコウガ", "ability": "へんげんじざい", "moves": ["れいとうビーム"]}, SNORLAX],
                 [{**SNORLAX, "moves": ["てっぺき"]}] * 2, n_selected=2)
    b.start(([0, 1], [0, 1]))
    b.set_type_override(0, 0, ["こおり"])
    b.set_ability_activated(0, 0)
    b.step("SWITCH_1", "MOVE_0")
    assert b.get_type_override(0, 0) is None and not b.get_ability_activated(0, 0)
    with pytest.raises(ValueError):
        b.set_type_override(0, 0, ["こおり"])
    with pytest.raises(ValueError):
        b.set_ability_activated(0, 0)


@pytest.mark.parametrize("bad", [["ない"], [""], ["ステラ"], ["みず", "みず"], ["みず", "あく", "くさ", "むし", "こおり"]])
def test_set_type_override_rejects_invalid(bad):
    b = _protean_battle()
    b.set_type_override(0, 0, ["くさ"])
    with pytest.raises(ValueError):
        b.set_type_override(0, 0, bad)
    assert b.get_type_override(0, 0) == ["くさ"]


def test_probe_uses_type_override_and_activated():
    """探索も設定した盤面から始まる: 使用済みなら、こおり技のタイプ一致が付かない。"""
    cfg = n.SearchConfig(max_depth=1, time_limit=None)
    b = _protean_battle()
    b.step("MOVE_0", "MOVE_0")        # 相手の技を公開させる (未公開だと探索できない)
    b.set_type_override(0, 0, None)
    b.set_ability_activated(0, 0, False)
    before = b.probe(0, cfg).scores["MOVE_0"]
    b.set_type_override(0, 0, ["くさ"])
    b.set_ability_activated(0, 0)
    assert b.probe(0, cfg).scores["MOVE_0"] < before and b.get_type_override(0, 0) == ["くさ"]


@pytest.mark.parametrize("species, ability, item, ailment", [
    ("カビゴン", "", "ラムのみ", "まひ"), ("カビゴン", "めんえき", "", "もうどく"), ("ハガネール", "", "", "どく")])
def test_set_ailment_force(species, ability, item, ailment):
    b = n.Battle([{"name": species, "ability": ability, "item": item, "moves": ["てっぺき"]}], [SNORLAX], n_selected=1)
    b.start(([0], [0]))
    c = b.copy()
    n_logs = len(b.event_logs(None))
    assert b.set_ailment(0, 0, ailment, force=True)
    assert (b.team(0)[0]["ailment"], b.team(0)[0]["item"]) == (ailment, item) and len(b.event_logs(None)) == n_logs
    assert not b.set_ailment(0, 0, ailment, force=True)
    assert b.set_ailment(0, 0, "", force=True) and b.team(0)[0]["ailment"] == ""
    c.set_ailment(0, 0, ailment)          # 既定は従来どおり: 無効化されるか、ラムのみで治る
    assert c.team(0)[0]["ailment"] == ""


def test_forced_ailment_works_at_turn_end():
    b = n.Battle([{**SNORLAX, "item": "", "ability": ""}], [{**SNORLAX, "moves": ["てっぺき"]}], n_selected=1)
    b.start(([0], [0]))
    b.set_ailment(0, 0, "まひ", force=True)
    b.set_ailment(0, 0, "どく", force=True)
    hp = b.team(0)[0]["hp"]
    b.step("MOVE_0", "MOVE_0")
    assert b.team(0)[0]["hp"] == hp - hp // 8


def _snorlax_battle(**kw):
    m = {"name": "カビゴン", "ability": "", "item": "", "moves": ["てっぺき", "まもる", "のしかかり"]}
    b = n.Battle([{**m, **kw}], [m], n_selected=1)
    b.start(([0], [0]))
    return b


def test_toxic_elapsed_turns():
    b = _snorlax_battle()
    b.set_ailment(0, 0, "もうどく", force=True)
    assert b.set_ailment(0, 0, "もうどく", force=True, elapsed_turns=2)      # 同じ状態異常でも値を入れ直す
    hp = b.team(0)[0]["hp"]
    b.step("MOVE_0", "MOVE_0")
    assert b.team(0)[0]["hp"] == hp - hp * 3 // 16


@pytest.mark.parametrize("kw, wakes", [({"count": 1}, True), ({"count": 3}, False), ({"elapsed_turns": 2}, True)])
def test_sleep_count_and_elapsed(kw, wakes):
    b = _snorlax_battle()
    assert b.set_ailment(0, 0, "ねむり", force=True, **kw)
    b.step("MOVE_0", "MOVE_0")
    assert (b.team(0)[0]["ailment"] == "") == wakes


@pytest.mark.parametrize("name, kw", [("ねむり", {"elapsed_turns": 3}), ("もうどく", {"elapsed_turns": -1}), ("ねむり", {"count": 1000})])
def test_set_ailment_rejects_invalid_turns(name, kw):
    b = _snorlax_battle()
    with pytest.raises(ValueError):
        b.set_ailment(0, 0, name, force=True, **kw)
    assert b.team(0)[0]["ailment"] == ""


@pytest.mark.parametrize("last, works", [(("まもる", True), False), (("まもる", False), True), (("てっぺき", True), True), ((None, True), True)])
def test_set_last_move_controls_consecutive_protect(last, works):
    b = _snorlax_battle()
    b.set_last_move(0, 0, *last)
    assert b.get_last_move(0, 0) == last[0]
    m = b.team(0)[0]
    b.step("MOVE_1", "MOVE_2")
    assert (b.team(0)[0]["hp"] == m["max_hp"]) == works


def test_set_last_move_rejects_invalid(battle):
    with pytest.raises(ValueError):
        battle.set_last_move(0, 0, "ない技")
    with pytest.raises(ValueError):
        battle.set_last_move(0, 1, "まもる")          # 控え


def test_delayed_side_fields_take_amount():
    b = _snorlax_battle()
    b.set_hp(0, 0, 50)
    assert b.activate_side_field(0, "ねがいごと", 1, 40) and b.activate_side_field(1, "みらいよち", 1, amount=30)
    assert not b.activate_side_field(0, "ねがいごと", 1, 99)
    top = b.team(1)[0]["hp"]
    b.step("MOVE_0", "MOVE_0")
    assert (b.team(0)[0]["hp"], b.team(1)[0]["hp"]) == (90, top - 30)
    for bad in (("リフレクター", 5, 10), ("ねがいごと", 1, -1)):
        with pytest.raises(ValueError):
            b.activate_side_field(0, *bad)


@pytest.mark.parametrize("ratio", [1 / 8, 1 / 6])
def test_bind_damage_ratio(ratio):
    b = _snorlax_battle()
    b.set_volatile(0, 0, "バインド", count=3, bind_damage_ratio=ratio, source=(1, 0))
    hp = b.team(0)[0]["hp"]
    b.step("MOVE_0", "MOVE_0")
    assert b.team(0)[0]["hp"] == hp - int(hp * ratio)


def test_set_weather_terrain_overwrite_refreshes_count(battle):
    battle.set_weather("あめ", 5)
    battle.set_terrain("エレキフィールド", 5)
    assert not battle.set_weather("あめ", 2) and not battle.set_terrain("エレキフィールド", 2)
    assert battle.set_weather("あめ", 2, overwrite=True) and battle.set_terrain("エレキフィールド", 2, overwrite=True)
    f = battle.field()
    assert f["weather"] == ("あめ", 2) and f["terrain"] == ("エレキフィールド", 2)
    assert battle.set_weather("はれ", 3, overwrite=True) and battle.field()["weather"] == ("はれ", 3)


def test_copy_is_independent_and_deterministic(battle):
    c = battle.copy()
    battle.play_out(50)
    c.play_out(50)
    assert c.team(0) == battle.team(0) and c.winner == battle.winner and c.turn == battle.turn
    c2 = n.Battle([PIKA], [GARCHOMP], n_selected=1)
    c2.start(([0], [0]))
    c3 = c2.copy()
    c3.step("MOVE_0", "MOVE_0")
    assert c2.turn == 0 and c3.turn == 1


def test_play_out_policies(team):
    res = []
    for _ in range(2):
        b = n.Battle(team, team, seed=5)
        b.start(([0, 1, 2], [0, 1, 2]))
        b.play_out(100, policies=("random", "first"))
        res.append((b.turn, b.winner, b.team(0)))
    assert res[0] == res[1] and res[0][1] is not None
    b = n.Battle(team, team, seed=5)
    b.start(([0, 1, 2], [0, 1, 2]))
    with pytest.raises(ValueError):
        b.play_out(10, policies=("first",))
    with pytest.raises(ValueError):
        b.play_out(10, policies=("first", "best"))
    with pytest.raises(TypeError):
        b.play_out(10, policies=("first", 3))


def test_options_and_repr(team):
    b = n.Battle(team, team, seed=9, n_selected=2, open_sheet=True)
    assert b.seed == 9 and b.n_selected == 2 and "seed=9" in repr(b)
    b.start(([0, 1], [1, 2]))
    assert b.team(1)[2]["item_revealed"] is True
    assert not n.Battle(team, team).unsupported
    with pytest.raises(ValueError):
        n.Battle(team, team, n_selected=0)
    with pytest.raises(ValueError):
        b2 = n.Battle(team, team)
        b2.start(([0, 0], [1]))


# ---------------------------------------------------------------- 設定クラス

def test_search_config():
    c = n.SearchConfig()
    assert (c.max_depth, c.time_limit, c.growth, c.interrupt, c.threads) == (2, 1.5, 100.0, "nested", None)
    c = n.SearchConfig(max_depth=1, time_limit=None, interrupt="fallback", threads=4)
    assert c.time_limit is None and c.threads == 4 and c.interrupt == "fallback"
    for kw in (dict(max_depth=0), dict(interrupt="x"), dict(damage_roll="x"), dict(threads=0),
               dict(threads=2, max_nodes=10), dict(time_limit=-1.0)):
        with pytest.raises(ValueError):
            n.SearchConfig(**kw)
    with pytest.raises(TypeError):
        n.SearchConfig(2)  # キーワード専用


def test_bot_policy_construction(team):
    p = n.BotParams(switch_ohko_penalty=0.5, mega_bonus=0.1, ability_immune={"ふゆう": "じめん", "ちょすい": "みず"})
    assert p.switch_ohko_penalty == 0.5
    pol = n.BotPolicy(team, {"カビゴン": {"moves": ["のしかかり"], "item": "たべのこし", "nature": "", "evs": {"hp": 32}}}, p)
    assert pol.kind == "bot"
    pol2 = n.BotPolicy(n.PreparedTeam(team), None, p, n.SearchConfig(max_depth=1), kind="minimax")
    assert pol2.kind == "minimax"
    with pytest.raises(ValueError):
        n.BotPolicy(team, None, p, kind="x")
    with pytest.raises(n.UnknownNameError):
        n.BotParams(switch_ohko_penalty=0, mega_bonus=0, ability_immune={"ないとくせい": "みず"})
    with pytest.raises(n.UnknownNameError):
        n.BotPolicy(team, {"ないポケモン": {}}, p)
