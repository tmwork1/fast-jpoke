"""T7: 状態ベースの将来価値 Φ の参照値を bot の `future_value.py` (jpoke 上) で計算して固定データにする。

局面: 手作り (各項を狙ったもの) + champions 合法の乱数チーム (6 体中 3 体選出)。どちらも
「根 = setup_a を当てた盤面」「葉 = さらに setup_b を当てた盤面」を作り、bot の
`RootTables.build(根, me, opp, params)` で表を作って `future_value(根)` / `future_value(葉)` を記録する。
setup の操作は jpoke / fast_jpoke の両方にある API (set_hp / set_ailment / modify_stats / activate_side_field /
set_volatile / step) だけを使う。fast_jpoke 側は `tests/search/test_future_value.py` が同じ盤面を再構築して比較する。

生成: `python -m tests.search.fv_parity_gen [OUT.json] [N_RANDOM]` (既定 tests/search/data/fv_parity.json, 45)。
参照実装は環境変数 `FV_REF_MODULE` (例 `mypkg.future_value`、`RootTables` / `future_value` を持つモジュール) を import する
(`FV_REF_SRC` にそのパッケージの src ディレクトリを指定すると sys.path に足す)。浮動小数は repr 文字列。
"""
from __future__ import annotations

import json
import random
import sys
from pathlib import Path
from typing import Any

from tests.diff.jpoke_runner import build_pokemon
from tests.diff.scenario_gen import _champ_mon, _champ_pool

OUT = Path(__file__).resolve().parent / "data" / "fv_parity.json"
N_SELECTED = 3
STATS5 = ("atk", "def", "spa", "spd", "spe")


def _bot_future_value():
    import importlib
    import os
    sys.dont_write_bytecode = True
    src = os.environ.get("FV_REF_SRC")
    if src and src not in sys.path:
        sys.path.insert(0, src)
    name = os.environ.get("FV_REF_MODULE")
    if not name:
        raise RuntimeError("FV_REF_MODULE が未指定 (参照実装のモジュール名)")
    return importlib.import_module(name)


# --------------------------------------------------------------------------- jpoke 側の盤面

def jpoke_battle(case: dict[str, Any]):
    from jpoke import Battle, Player

    class SelPlayer(Player):
        def __init__(self, name, sel):
            super().__init__(name)
            self.sel = list(sel)

        def choose_selection(self, battle):
            return self.sel

        def choose_command(self, battle):
            return battle.available_commands(self)[0]

    ps = [SelPlayer(f"P{i}", case["sel"][i]) for i in range(2)]
    for p, team in zip(ps, case["teams"]):
        for spec in team:
            p.team.append(build_pokemon(spec))
    b = Battle(*ps, seed=case["seed"], n_selected=N_SELECTED, terastal=False, mega_evolution=True,
               open_sheet=True)
    b.start()
    return b, ps


def jpoke_apply(b, ps, ops) -> None:
    from jpoke import Command
    for op in ops:
        kind = op[0]
        if kind == "step":
            b.step({ps[0]: Command[op[1]], ps[1]: Command[op[2]]})
            continue
        if kind == "side":
            b.activate_side_field(ps[op[1]], op[2], op[3])
            continue
        mon = b.get_team(ps[op[1]])[op[2]]
        if kind == "hp":
            mon.hp = max(0, min(mon.max_hp, op[3]))
        elif kind == "ailment":
            b.set_ailment(mon, op[3])
        elif kind == "boosts":
            b.modify_stats(mon, op[3])
        elif kind == "volatile":
            b.set_volatile(mon, op[3], count=op[4])
        else:
            raise ValueError(op)


def jpoke_fingerprint(b, ps) -> list:
    out = []
    for p in ps:
        for m in b.get_team(p):
            out.append([m.hp, m.ailment.name, [int(m.boosts.get(k, 0)) for k in STATS5]])
    return out


# --------------------------------------------------------------------------- 手作り局面

def _mon(name, moves, ability="", item="", nature="まじめ", evs=None):
    d = {"name": name, "moves": moves, "ability": ability, "item": item, "nature": nature}
    if evs:
        d["evs"] = evs
    return d


def hand_cases() -> list[dict[str, Any]]:
    t0 = [_mon("ガブリアス", ["じしん", "ドラゴンクロー", "つるぎのまい", "ステルスロック"], "さめはだ", "こだわりスカーフ"),
          _mon("カイリュー", ["しんそく", "りゅうのまい", "じしん", "ほえる"], "マルチスケイル", "あつぞこブーツ"),
          _mon("サーフゴー", ["ゴールドラッシュ", "シャドーボール", "わるだくみ", "リフレクター"], "おうごんのからだ", "ふうせん")]
    t1 = [_mon("ハッサム", ["バレットパンチ", "とんぼがえり", "つるぎのまい", "かわらわり"], "テクニシャン", "たべのこし"),
          _mon("ドヒドイデ", ["どくどく", "ねっとう", "どくびし", "くろいきり"], "さいせいりょく", "くろいヘドロ"),
          _mon("ラッキー", ["ちきゅうなげ", "タマゴうみ", "でんじは", "あくび"], "しぜんかいふく", "しんかのきせき")]
    sel = [[0, 1, 2], [0, 1, 2]]
    base = {"teams": [t0, t1], "sel": sel, "seed": 11}
    cases = []

    def add(cid, a, b, me=0, params=None, **kw):
        c = dict(base, id=cid, me=me, params=params or {}, setup_a=a, setup_b=b)
        c.update(kw)
        cases.append(c)

    add("boost-atk-spe", [], [["boosts", 0, 0, {"atk": 2, "spe": 1}]])
    add("boost-neg-def", [], [["boosts", 0, 0, {"def": -2, "spd": 1}], ["boosts", 1, 0, {"spe": 2}]])
    add("boost-counter-disc", [], [["boosts", 0, 0, {"atk": 1}]], params={"FV_COUNTER_DISC": 0.25})
    add("status-each", [], [["ailment", 0, 1, "まひ"], ["ailment", 1, 0, "やけど"], ["ailment", 1, 1, "どく"],
                            ["ailment", 0, 2, "もうどく"], ["ailment", 1, 2, "こおり"]])
    add("status-sleep-paral-active", [], [["ailment", 0, 0, "ねむり"], ["ailment", 1, 0, "まひ"]], me=1)
    add("yawn-taunt", [], [["volatile", 0, 0, "ねむけ", 2], ["volatile", 1, 0, "ちょうはつ", 2],
                           ["volatile", 0, 0, "ちょうはつ", None]])
    add("hazards-mine", [], [["side", 0, "ステルスロック", 1], ["side", 0, "まきびし", 2], ["side", 0, "どくびし", 1]])
    add("hazards-theirs-3", [["hp", 1, 1, 50]], [["side", 1, "まきびし", 3], ["side", 1, "どくびし", 2],
                                                ["side", 1, "ステルスロック", 1]])
    add("screens", [], [["side", 0, "リフレクター", 5], ["side", 0, "ひかりのかべ", 2], ["side", 1, "オーロラベール", 4]])
    add("fainted-active", [["hp", 1, 0, 0]], [["hp", 0, 0, 0], ["boosts", 1, 0, {"atk": 1}],
                                              ["side", 0, "リフレクター", 3]])
    add("alive-horizon", [["hp", 0, 1, 10]], [["hp", 1, 2, 1], ["ailment", 1, 2, "ねむり"]],
        params={"FV_ALIVE_W": 0.1, "FV_HORIZON": 2.0})
    for w in (0.0, 1.0):    # 残り HP が少ない個体の ねむり・こおり・ねむけ
        add(f"sleep-low-hp-{w:.0f}", [["volatile", 1, 0, "ねむけ", 2], ["hp", 1, 0, 3]],
            [["ailment", 0, 0, "ねむり"], ["hp", 0, 0, 40], ["ailment", 0, 1, "こおり"], ["hp", 0, 1, 9]],
            params={"FV_SLEEP_HP": w})
    add("weights-zero", [], [["boosts", 0, 0, {"atk": 2}], ["ailment", 1, 0, "やけど"], ["side", 0, "まきびし", 1]],
        params={"FV_BOOST_W": 0.0, "FV_STATUS_W": 0.0, "FV_HAZARD_W": 2.0})
    add("step-moves", [], [["step", "MOVE_3", "MOVE_2"], ["step", "MOVE_2", "MOVE_0"]])
    add("step-yawn", [], [["step", "MOVE_1", "SWITCH_2"], ["step", "MOVE_2", "MOVE_3"]])
    # 無効化特性・てきおうりょく・連続技・物理/特殊型
    t2 = [_mon("ポリゴンZ", ["はかいこうせん", "10まんボルト", "わるだくみ", "トライアタック"], "てきおうりょく"),
          _mon("パルシェン", ["つららばり", "ロックブラスト", "からをやぶる", "こおりのつぶて"], "スキルリンク", "きあいのタスキ"),
          _mon("ゲンガー", ["シャドーボール", "ヘドロばくだん", "10まんボルト", "ちょうはつ"], "ふゆう")]
    t3 = [_mon("ウォッシュロトム", ["ハイドロポンプ", "10まんボルト", "おにび", "ボルトチェンジ"], "ふゆう"),
          _mon("ウインディ", ["フレアドライブ", "しんそく", "インファイト", "おにび"], "もらいび"),
          _mon("ランターン", ["なみのり", "10まんボルト", "ねっとう", "でんじは"], "ちくでん")]
    add("abilities-multihit", [], [["boosts", 0, 0, {"spa": 1}], ["ailment", 0, 1, "やけど"]],
        teams=[t2, t3], seed=5)
    add("abilities-multihit-opp", [], [["boosts", 1, 0, {"spe": -1}], ["ailment", 1, 1, "まひ"]],
        teams=[t2, t3], seed=5, me=1)
    return cases


# --------------------------------------------------------------------------- 乱数局面

AILS = ("どく", "もうどく", "まひ", "やけど", "ねむり", "こおり")
SIDES = ("ステルスロック", "まきびし", "どくびし", "リフレクター", "ひかりのかべ", "オーロラベール")
VOLS = ("ねむけ", "ちょうはつ")
PARAMS = ({}, {"FV_HORIZON": 2.0}, {"FV_ALIVE_W": 0.05, "FV_SPEED_VALUE": 1.0}, {"FV_COUNTER_DISC": 0.0, "FV_YAWN_STAY": 1.0},
          {"FV_HAZARD_SWITCHES": 2.0, "FV_SCREEN_W": 0.5, "FV_TAUNT_W": 3.0})


def _random_ops(rng: random.Random, sel, maxhp_hint: int = 400) -> list:
    ops = []
    for seat in (0, 1):
        for k, i in enumerate(sel[seat]):
            r = rng.random()
            if r < 0.15:
                ops.append(["hp", seat, i, 0])
            elif r < 0.6:
                ops.append(["hp", seat, i, rng.randrange(1, maxhp_hint)])
            if rng.random() < 0.3:
                ops.append(["ailment", seat, i, rng.choice(AILS)])
            if k == 0 and rng.random() < 0.5:
                ops.append(["boosts", seat, i, {s: rng.choice((-2, -1, 1, 2, 3)) for s in rng.sample(STATS5, rng.randrange(1, 3))}])
            if k == 0 and rng.random() < 0.3:
                ops.append(["volatile", seat, i, rng.choice(VOLS), rng.choice((None, 1, 2, 3))])
        for name in SIDES:
            if rng.random() < 0.2:
                c = rng.randrange(1, 4) if name in ("まきびし", "どくびし", "ステルスロック") else rng.randrange(1, 6)
                ops.append(["side", seat, name, c])
    return ops


def random_case(seed: int) -> dict[str, Any]:
    species, items = _champ_pool()
    rng = random.Random(seed * 104729 + 7)
    teams = [[_champ_mon(rng, n, items) for n in rng.sample(species, 6)] for _ in range(2)]
    for t in teams:
        for m in t:
            m.pop("tera_type", None)
    sel = [rng.sample(range(6), N_SELECTED) for _ in range(2)]
    return {"id": f"rand-{seed}", "teams": teams, "sel": sel, "seed": rng.getrandbits(32), "me": rng.randrange(2),
            "params": dict(rng.choice(PARAMS)), "setup_a": _random_ops(rng, sel), "setup_b": _random_ops(rng, sel)}


# --------------------------------------------------------------------------- 参照値

def evaluate(case: dict[str, Any]) -> dict[str, Any]:
    fvm = _bot_future_value()
    b, ps = jpoke_battle(case)
    jpoke_apply(b, ps, case["setup_a"])
    me, opp = ps[case["me"]], ps[1 - case["me"]]
    tables = fvm.RootTables.build(b, me, opp, case["params"])
    phi_root = fvm.future_value(b, me, opp, tables)
    fp_a = jpoke_fingerprint(b, ps)
    jpoke_apply(b, ps, case["setup_b"])
    phi_leaf = fvm.future_value(b, me, opp, tables)
    return dict(case, phi_root=repr(float(phi_root)), phi_leaf=repr(float(phi_leaf)), fp_a=fp_a,
                fp_b=jpoke_fingerprint(b, ps))


def generate(n_random: int) -> list[dict[str, Any]]:
    out = []
    for c in hand_cases() + [random_case(s) for s in range(n_random)]:
        try:
            out.append(evaluate(c))
        except Exception as e:  # noqa: BLE001 - jpoke 側で作れない局面は除外 (報告)
            print(f"{c['id']}: {type(e).__name__}: {e}", file=sys.stderr)
    return out


if __name__ == "__main__":
    path = Path(sys.argv[1]) if len(sys.argv) > 1 else OUT
    n = int(sys.argv[2]) if len(sys.argv) > 2 else 45
    cases = generate(n)
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("[\n" + ",\n".join(json.dumps(c, ensure_ascii=False) for c in cases) + "\n]\n")
    nz = sum(1 for c in cases if float(c["phi_leaf"]) != 0.0)
    print(f"{len(cases)} cases (phi_leaf != 0: {nz}) -> {path}")
