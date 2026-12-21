"""`fast_jpoke.integrations.poke_champ_bot` の単体テスト (手作り最小データ)。bot との一致は bot がある時だけ。

大規模な A/B は `scripts/ab_engine.py`。
"""
from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path
from types import SimpleNamespace

import pytest

import fast_jpoke as fj
from fast_jpoke.integrations.poke_champ_bot import engine_from_config, mega
from fast_jpoke.integrations.poke_champ_bot.sim_eval import FastSimulator, belief_index

ROOT = Path(__file__).resolve().parents[2]
INF = float("inf")


# --------------------------------------------------------------------------- bot 不要

def test_import_does_not_require_bot(tmp_path):
    """fast_jpoke と integrations の import・メガ API は bot が無くても動く (bot を import しない)。"""
    code = (
        "import sys, fast_jpoke\n"
        "assert 'fast_jpoke.integrations' not in sys.modules\n"
        "from fast_jpoke.integrations.poke_champ_bot import mega_name, MEGA_STONES, engine_from_config\n"
        "assert 'poke_champ_bot' not in sys.modules\n"
        "assert mega_name('ルカリオ', 'ルカリオナイト') == 'メガルカリオ'\n"
        "assert 'poke_champ_bot' not in sys.modules\n"
    )
    env = {**os.environ, "FJ_POKE_CHAMP_BOT_SRC": str(tmp_path), "PYTHONPATH": str(ROOT / "python")}
    r = subprocess.run([sys.executable, "-c", code], env=env, capture_output=True, text=True, timeout=30)
    assert r.returncode == 0, r.stderr


def test_mega_stones_and_name():
    assert {k: dict(v) for k, v in mega.MEGA_STONES.items()} == fj.data.mega_stones()
    assert "ルカリオナイト" in mega.MEGA_STONES
    assert mega.mega_name("ルカリオ", "ルカリオナイト") == "メガルカリオ"
    assert mega.mega_name("ルカリオ", "たべのこし") == "ルカリオ"
    b = SimpleNamespace(species="ルカリオ", item="ルカリオナイト")
    assert mega.is_mega(b) and mega.can_mega(b, SimpleNamespace(megaevolved=False))
    assert not mega.can_mega(b, SimpleNamespace(megaevolved=True))


def test_mega_base_of_rules():
    """bot team_preview.mega_base_of の docstring の例。"""
    assert mega.mega_base_of("メガルカリオZ") == "ルカリオ"
    assert mega.mega_base_of("メガメガニウム") == "メガニウム"
    assert mega.mega_base_of("メガニウム") is None
    assert mega.mega_base_of("ルカリオ") is None
    assert mega.mega_base_of("メガシャリタツ") == "シャリタツ"   # スプライト名の粒度に合わせる


def test_mega_forms_with_index():
    idx = mega.build_mega_index(["メガルカリオ", "メガルカリオZ", "ルカリオ", "メガシャリタツ"])
    assert idx == {"メガルカリオ": "ルカリオ", "メガルカリオZ": "ルカリオ", "メガシャリタツ": "シャリタツ"}
    assert mega.mega_forms("ルカリオ", idx) == ["メガルカリオ", "メガルカリオZ"]
    # jpoke 2026-12-21 以降 get_mega_forms が接尾辞なし名でも引けるので、スプライト粒度の index でも見つかる
    assert mega.mega_forms("シャリタツ", idx) == ["メガシャリタツ"]
    assert mega.mega_forms("ピカチュウ", idx) == []
    assert "メガシャリタツ" in mega.mega_forms("シャリタツ")               # index なし → loose


def test_belief_index_adds_mega_name():
    def build(species, item):
        return SimpleNamespace(species=species, item=item,
                               to_kwargs=lambda: {"name": species, "item": item, "moves": ["たいあたり"]})
    by = belief_index({"a": build("ルカリオ", "ルカリオナイト"), "b": build("カビゴン", "")})
    assert list(by) == ["ルカリオ", "メガルカリオ", "カビゴン"]
    assert by["メガルカリオ"]["name"] == "ルカリオ"


def test_engine_from_config(tmp_path, monkeypatch):
    monkeypatch.delenv("POKE_CHAMP_ENGINE", raising=False)
    p = tmp_path / "algorithm.json"
    assert engine_from_config(p) == "jpoke"
    p.write_text(json.dumps({"engine": "fast_jpoke", "params": {}}), encoding="utf-8")
    assert engine_from_config(p) == "fast_jpoke"
    monkeypatch.setenv("POKE_CHAMP_ENGINE", "jpoke")
    assert engine_from_config(p) == "jpoke"
    monkeypatch.setenv("POKE_CHAMP_ENGINE", "x")
    with pytest.raises(ValueError):
        engine_from_config(p)


def test_fast_simulator_rejects_unsupported_policy_and_seed():
    with pytest.raises(ValueError):
        FastSimulator(meta=object(), policy="bot-full")
    with pytest.raises(ValueError):
        FastSimulator(meta=object()).play_batch([([], [], 0, 1 << 32)])


# --------------------------------------------------------------------------- bot と一致 (bot がある時)

def _team(bs):
    B = bs.PokemonBuild
    return [B("ガブリアス", ["じしん", "げきりん", "ストーンエッジ", "つるぎのまい"], "ガブリアスナイト", "さめはだ", "ようき",
              {"atk": 32, "spe": 32}),
            B("カビゴン", ["のしかかり", "じしん"], "たべのこし", "あついしぼう", "いじっぱり", {"hp": 32}),
            B("ピカチュウ", ["10まんボルト", "でんこうせっか"], "", "せいでんき")]


def _state(bs, *, active_hp=150):
    own = bs.OwnSideState([bs.OwnMonState(hp=active_hp, pp=[None, 3, None, None], boosts={"atk": 1}),
                           bs.OwnMonState(hp=100, max_hp=200, ailment="まひ"),
                           bs.OwnMonState(hp=50)], [0, 1, 2], 0)
    opp = bs.OpponentSideState([bs.OpponentMonState("ウインディ", 0.6, ["フレアドライブ"], ability="いかく", ailment="やけど"),
                                bs.OpponentMonState("ミミッキュ", 0.0)], 0, ["ウインディ", "ミミッキュ", "サーフゴー"])
    field = bs.FieldState(weather="はれ", weather_turns=3, own_side={"リフレクター": 2})
    return bs.BattleState(own, opp, field, 4)


def _builds(bs):
    B = bs.PokemonBuild
    return {"ウインディ": B("ウインディ", ["フレアドライブ", "しんそく", "インファイト"], "こだわりハチマキ", "いかく", "いじっぱり"),
            "サーフゴー": B("サーフゴー", ["ゴールドラッシュ", "シャドーボール"], "", "おうごんのからだ", "ひかえめ")}


def test_probe_matches_bot(bot):
    from fast_jpoke.integrations.poke_champ_bot import decision as fd
    bs, dec = bot["bs"], bot["decision"]
    st, team, builds = _state(bs), _team(bs), _builds(bs)
    rj, rf = {}, {}
    sj = dec._probe(st, team, builds, lead=None, max_depth=1, time_limit=INF, growth=None, risks_out=rj)
    sf = fd.probe(st, team, builds, lead=None, max_depth=1, time_limit=INF, growth=None, risks_out=rf)
    assert [(k.name, v) for k, v in sj.items()] == [(k.name, v) for k, v in sf.items()]
    assert type(next(iter(sf))) is type(next(iter(sj)))   # bot の Command をそのまま返す
    assert rj == rf
    aj = dec.choose_action(st, team, builds, max_depth=1, time_limit=INF)
    af = fd.choose_action(st, team, builds, max_depth=1, time_limit=INF, threads=2)
    assert aj == af and aj.cands == af.cands


# 同期の途中で動きうる特性・持ち物: (自分の特性, 自分の持ち物, 自分の状態異常, 自分のランク, 相手の特性, 相手のランク)
SYNC_CASES = [
    ("まけんき", "", "", {"def": -1}, "いかく", {"atk": 1}),
    ("あまのじゃく", "しろいハーブ", "", {"def": -1, "eva": 1}, "いかく", {}),
    ("たんじゅん", "", "", {"atk": 1}, "びんじょう", {"spe": -1}),
    ("めんえき", "ラムのみ", "もうどく", {}, "クリアボディ", {"atk": -2, "acc": -1}),
    ("かぜのり", "エレキシード", "まひ", {"spe": 1}, "ミラーアーマー", {"def": -1}),
]


def _sync_state(bs, case):
    ab, item, ail, boosts, opp_ab, opp_boosts = case
    team = _team(bs)
    team[1] = bs.PokemonBuild("カビゴン", ["のしかかり", "じしん"], item, ab, "いじっぱり", {"hp": 32})
    own = bs.OwnSideState([bs.OwnMonState(hp=100), bs.OwnMonState(hp=200, ailment=ail, boosts=boosts),
                           bs.OwnMonState(hp=50)], [0, 1, 2], 1)
    opp = bs.OpponentSideState([bs.OpponentMonState("ウインディ", 0.6, ability=opp_ab, ailment="まひ", boosts=opp_boosts)], 0,
                               ["ウインディ", "サーフゴー"])
    field = bs.FieldState(weather="あめ", weather_turns=2, terrain="エレキフィールド", terrain_turns=3, own_side={"おいかぜ": 2})
    return bs.BattleState(own, opp, field, 4), team


@pytest.mark.parametrize("case", SYNC_CASES, ids=[c[0] for c in SYNC_CASES])
def test_build_battle_keeps_observed_values(case):
    """同期後の盤面のランク・状態異常・天候・地形が、特性・持ち物によらず観測値そのものになる。"""
    from fast_jpoke.integrations.poke_champ_bot import decision as fd
    from tests.integrations import fv_states as bs
    st, team = _sync_state(bs, case)
    b, _ = fd.build_battle(st, team, _builds(bs), lead=None, params={})
    names = {"acc": "accuracy", "eva": "evasion"}
    for seat, want in ((0, case[3]), (1, case[5])):
        got = b.team(seat)[b.active_index(seat)]["boosts"]
        assert {k: v for k, v in got.items() if v} == {names.get(k, k): v for k, v in want.items()}
    assert b.team(0)[1]["ailment"] == case[2] and b.team(1)[0]["ailment"] == "まひ"
    assert b.field()["weather"] == ("あめ", 2) and b.field()["terrain"] == ("エレキフィールド", 3)


@pytest.mark.parametrize("case", SYNC_CASES, ids=[c[0] for c in SYNC_CASES])
def test_probe_synced_state_matches_bot(bot, monkeypatch, case):
    from fast_jpoke.integrations.poke_champ_bot import decision as fd
    bs, dec = bot["bs"], bot["decision"]
    if not hasattr(dec, "_sync_boosts"):
        pytest.skip("bot が古い (同期で特性・持ち物が発動する)")
    monkeypatch.setattr(dec, "ENGINE", "jpoke")
    st, team = _sync_state(bs, case)
    kw = dict(lead=None, max_depth=1, time_limit=INF, growth=None)
    sj = dec._probe(st, team, _builds(bs), **kw)
    sf = fd.probe(st, team, _builds(bs), **kw)
    assert [(k.name, v) for k, v in sj.items()] == [(k.name, v) for k, v in sf.items()]


@pytest.mark.parametrize("full,keep", [(1, 0), (0, 1), (1, 1)])
def test_probe_obs_estimates_match_bot(bot, monkeypatch, full, keep):
    """bot の OBS_FULL_LINEUP / OBS_KEEP_STATS (`_register_obs_estimates`, bot 5f6f94b) を fast_jpoke でも同じに効かせる。
    jpoke エンジンの `_probe` と scores がビット一致し、推定値なし (0, 0) とは変わる。"""
    from fast_jpoke.integrations.poke_champ_bot import decision as fd
    bs, dec = bot["bs"], bot["decision"]
    if not hasattr(dec, "OBS_FULL_LINEUP"):
        pytest.skip("bot が OBS_* 未対応")
    st, team, builds = _state(bs), _team(bs), _builds(bs)
    monkeypatch.setattr(dec, "ENGINE", "jpoke")
    kw = dict(lead=None, max_depth=1, time_limit=INF, growth=None)
    base = fd.probe(st, team, builds, params={"OBS_FULL_LINEUP": 0, "OBS_KEEP_STATS": 0}, **kw)
    monkeypatch.setattr(dec, "OBS_FULL_LINEUP", float(full))
    monkeypatch.setattr(dec, "OBS_KEEP_STATS", float(keep))
    sj = dec._probe(st, team, builds, **kw)
    sf = fd.probe(st, team, builds, **kw)     # bot の現在値 (tunables) を読む
    assert [(k.name, v) for k, v in sj.items()] == [(k.name, v) for k, v in sf.items()]
    assert fd.tunables()["OBS_FULL_LINEUP"] == full and fd.tunables()["OBS_KEEP_STATS"] == keep
    if full:
        assert [(k.name, v) for k, v in sf.items()] != [(k.name, v) for k, v in base.items()]


def test_choose_switch_matches_bot(bot):
    from fast_jpoke.integrations.poke_champ_bot import decision as fd
    bs, dec = bot["bs"], bot["decision"]
    st, team, builds = _state(bs, active_hp=0), _team(bs), _builds(bs)
    aj = dec.choose_action(st, team, builds, max_depth=1, time_limit=INF)
    af = fd.choose_action(st, team, builds, max_depth=1, time_limit=INF)
    assert aj.kind == "switch" and aj == af and aj.cands == af.cands


class _NoMeta:
    def estimate_build(self, species):
        return None


def test_sim_play_matches_bot(bot):
    bs, se = bot["bs"], bot["sim_eval"]
    team = _team(bs)
    opp = (bs.PokemonBuild("ウインディ", ["フレアドライブ", "しんそく"], "", "いかく"), "サーフゴー", "カビゴン")
    js, fs = se.JpokeSimulator(_NoMeta()), FastSimulator(_NoMeta())
    for seat, seed in ((0, 11), (1, 12)):
        assert js.play(team, opp, seat, seed) == fs.play(team, opp, seat, seed)
    assert (js.top_calls, js.blind_calls) == (fs.top_calls, fs.blind_calls)
    assert fs.unevaluable(team) == [] and js.unevaluable(team) == []
    assert fs.play_batch([(team, opp, 0, 11), (team, opp, 1, 12)], threads=2) == [
        FastSimulator(_NoMeta()).play(team, opp, 0, 11), FastSimulator(_NoMeta()).play(team, opp, 1, 12)]


@pytest.mark.slow
def test_depth3_resume_step_has_no_move_slot_error(bot, capfd):
    """depth 3 の探索 sim の技スロット範囲外 (旧 MoveIndexError。jpoke も同局面で IndexError) が、jpoke 2026-12-21 の
    再開 step の修正 (`_filter_resume_commands` 等) の追従で起きないこと。逐次と並列で同じ結果、stderr に panic が出ない。"""
    from fast_jpoke.integrations.poke_champ_bot import decision as fd
    from poke_champ_bot.meta import Meta
    sys.path.insert(0, str(ROOT / "scripts"))
    try:
        import ab_engine as ab
    finally:
        sys.path.remove(str(ROOT / "scripts"))
    pos = ab.generated_positions(3, 7, Meta.load(), bot["bs"])[2]   # gen:7:2 (S5-BOT の到達率計測で落ちた局面)
    assert pos["id"] == "gen:7:2"
    outs = []
    for th in (None, 4):
        r = fd.probe_result(pos["state"], pos["team"], pos["builds"], lead=None, max_depth=3, time_limit=INF,
                            growth=None, threads=th)
        assert r.depth == 3
        outs.append(r.scores)
    assert outs[0] == outs[1]
    assert "panicked" not in capfd.readouterr().err
