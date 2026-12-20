"""Phase 3 ハンドラ移植の状況表 (docs/PHASE3.md)。

使い方 (fast-jpoke ルートで, jpoke 入りの .venv):
    .venv/Scripts/python.exe tools/port_status.py               # docs/PORT_STATUS.md を書く
    .venv/Scripts/python.exe tools/port_status.py --stream H-ab1 # そのストリームの未移植一覧 (champions 優先 → jpoke ファイル順)
    .venv/Scripts/python.exe tools/port_status.py --stream H-ab1 --all  # 移植済みも含める
    .venv/Scripts/python.exe tools/port_status.py --balance     # 行別の作業量 (ストリーム分割の検討用)

単位は jpoke ハンドラ関数 (module, name)。HandlerKey (event, Handler 等価類) は 1 関数に複数ありうるので
「keys」列に数を出す。ported = その関数の全 HandlerKey が gen_dispatch で移植済み。

所有 (DESIGN §8.2, 再配分は docs/PHASE3.md): `STREAM_ROWS` の (module, 五十音行) → ストリーム。
行 = jpoke 関数名の先頭文字の五十音行 (濁音・半濁音・小書きは清音の行、カタカナはひらがなに写す)。
英字・記号・漢字始まりは "common" 行 = `handlers/<mod>/common.rs` (指揮者所有)。

champions 到達可能 (DESIGN §7.1):
- 種族: jpoke `POKEDEX[x].regulations` が空でないもの + そのメガ形態 (`MEGA_POKEMONS`)。
- 特性: それら種族の特性。道具: `ITEMS[x].regulations` が空でないもの。
- 技: 合法種族の `Pokemon.learnset` 相当 (MOVES 実装済みかつ no_effect_in_singles でない) + わるあがき。
- 状態異常: 全部。
- 揮発状態・場: 上記効果の到達可能ハンドラ関数と jpoke `core/`・`model/` のソース中の文字列リテラルに
  名前が現れるもの、およびそれらのハンドラから同様に辿れるもの (不動点)。近似 (過大評価寄り)。
"""
from __future__ import annotations

import argparse
import ast
import inspect
import re
import sys
import unicodedata
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools" / "codegen"))

import gen as G  # noqa: E402
import gen_core as GC  # noqa: E402
import jpoke  # noqa: E402
from jpoke import data as D  # noqa: E402
from jpoke.data.megaevol import MEGA_STONES  # noqa: E402

JPOKE_SRC = Path(jpoke.__file__).resolve().parent
OUT_MD = ROOT / "docs" / "PORT_STATUS.md"

ROWS = ("a", "ka", "sa", "ta", "na", "ha", "ma", "ya", "ra", "wa")
_ROW_CHARS = {
    "a": "あいうえおぁぃぅぇぉゔ", "ka": "かきくけこがぎぐげごゕゖ", "sa": "さしすせそざじずぜぞ",
    "ta": "たちつてとだぢづでどっ", "na": "なにぬねの", "ha": "はひふへほばびぶべぼぱぴぷぺぽ",
    "ma": "まみむめも", "ya": "やゆよゃゅょ", "ra": "らりるれろ", "wa": "わゐゑをんゎ",
}
_CHAR_ROW = {ch: r for r, cs in _ROW_CHARS.items() for ch in cs}

# (jpoke module, 行) → ストリーム。行 None = モジュール全体。
# 再配分の根拠は docs/PHASE3.md (champions 関数のソース行数がほぼ均等になるよう決めた)。
STREAM_ROWS: dict[tuple[str, str | None], str] = {
    **{("ability", r): "H-ab1" for r in ("a", "ka", "sa", "na", "ya", "ra", "wa")},
    ("ability_paradox", None): "H-ab1",
    **{("ability", r): "H-ab2" for r in ("ta", "ha", "ma")},
    ("item", None): "H-it",
    ("field", None): "H-it",
    ("ailment", None): "H-it",
    **{("move_attack", r): "H-ma1" for r in ("a", "ka", "sa", "ta")},
    **{("move_attack", r): "H-ma2" for r in ("na", "ha", "ma", "ya", "ra", "wa")},
    **{("move_status", r): "H-ms1" for r in ("a", "ka", "sa", "ta")},
    **{("move_status", r): "H-ms2" for r in ("na", "ha", "ma", "ya", "ra", "wa")},
    ("volatile", None): "H-vf",
    ("move", None): "lead",  # handlers::common (指揮者が Phase 3 準備で移植)
    ("lethal", None): "P6",  # Phase 6 (致死率計算)
}
STREAMS = ("H-ab1", "H-ab2", "H-it", "H-ma1", "H-ma2", "H-ms1", "H-ms2", "H-vf", "lead", "P6")
SPLIT_MODULES = ("ability", "item", "move_attack", "move_status")

# 英字・数字・漢字始まりの効果名の読み (先頭 1 文字で行を決める)。
READING = {
    "_3ぼんのや": "さ", "Gのちから": "じ", "_10まんボルト": "じ", "DDラリアット": "だ",
    "Vジェネレート": "ぶ", "ARシステム": "え", "効果抜群時威力ブースト": "こ",
}

# 指揮者 (Phase 3 準備) が `<mod>/common.rs` / `handlers/common.rs` に移植する共通ハンドラ。
# これ以外の "common" 行 (英字始まりの汎用ハンドラ) は item なら item/common.rs (H-it)、
# 他は `<mod>/a.rs` の担当ストリームが `<mod>/a.rs` に置く。
LEAD_FUNCS = {
    ("ability", "announce_ability_triggered"),
    *(("ability", f"prevent_{a}_ailment") for a in ("poison", "paralysis", "burn", "sleep", "freeze")),
    *(("move_attack", n) for n in ("ohko_damage", "half_damage", "level_fixed_damage",
                                   "reduce_damage_in_double_battle")),
}


def kana_row(name: str) -> str:
    for k, r in READING.items():
        if name.startswith(k + "_"):
            name = r
            break
    ch = unicodedata.normalize("NFKC", name)[:1]
    if "ァ" <= ch <= "ヶ":
        ch = chr(ord(ch) - 0x60)
    return _CHAR_ROW.get(ch, "common")


def owner(mod: str, name: str) -> tuple[str, str]:
    """(ストリーム, Rust ファイル (crates/fj-core/src/handlers/ 起点))。"""
    rmod = GC.RUST_MODULE.get(mod, mod)
    if (mod, name) in LEAD_FUNCS:
        return "lead", f"{rmod}/common.rs"
    if mod in SPLIT_MODULES:
        row = kana_row(name)
        if row == "common":
            if mod == "item":
                return "H-it", "item/common.rs"
            row = "a"
        return STREAM_ROWS.get((mod, row)) or STREAM_ROWS[(mod, None)], f"{rmod}/{row}.rs"
    if mod == "lethal":
        return "P6", "lethal/ (Phase 6)"
    return STREAM_ROWS[(mod, None)], f"{rmod}.rs"


def _string_literals(src: str) -> set[str]:
    try:
        tree = ast.parse(src)
    except SyntaxError:
        tree = ast.parse("if 1:\n" + src)
    return {n.value for n in ast.walk(tree) if isinstance(n, ast.Constant) and isinstance(n.value, str)}


class Status:
    def __init__(self):
        self.gc = GC.GenCore()
        self.gc.run()
        ported_names = GC.scan_ported()
        self._lethal_ported = ported_names.get("lethal", set())
        # 関数 → 情報
        self.funcs: dict[tuple[str, str], dict] = {}
        self.key_ported: dict[int, bool] = {}
        for i, (ev, h) in enumerate(self.gc.key_list):
            mod, name, _arg = G.resolve_func(h.func)
            rmod = GC.RUST_MODULE.get(mod, mod)
            names = ported_names.get(rmod, set())
            ok = f"{name}__{ev}" in names or name in names
            self.key_ported[i] = ok
            f = self._func(mod, name, self._real_func(h.func))
            f["keys"].append(i)
            f["events"].add(ev)
        self.effects_of: dict[tuple[str, str], set[tuple[str, str]]] = defaultdict(set)
        tables = (("ABILITY", D.ABILITIES), ("ITEM", D.ITEMS), ("MOVE", D.MOVES),
                  ("AILMENT", D.AILMENTS), ("VOLATILE", D.VOLATILES), ("FIELD", D.FIELDS))
        for kind, table in tables:
            for k, d in table.items():
                for _ev, h in G.handlers_of(d):
                    mod, name, _ = G.resolve_func(h.func)
                    self.effects_of[(mod, name)].add((kind, k))
                for lh in d.lethal_handlers.values():
                    mod, name, _ = G.resolve_func(lh.func)
                    f = self._func(mod, name, lh.func)
                    f["lethal"] = True
                    self.effects_of[(mod, name)].add((kind, k))
        self._champions()

    @staticmethod
    def _real_func(f):
        if f.__name__ == "<lambda>":
            mod, name, _ = G.resolve_func(f)
            return getattr(sys.modules[f"jpoke.handlers.{mod}"], name)
        return f

    def _func(self, mod: str, name: str, fn) -> dict:
        key = (mod, name)
        if key not in self.funcs:
            try:
                lines, start = inspect.getsourcelines(fn)
                path = Path(inspect.getsourcefile(fn)).resolve().relative_to(JPOKE_SRC).as_posix()
                src = "".join(lines)
            except (OSError, TypeError):
                lines, start, path, src = [], 0, "?", ""
            stream, rfile = owner(mod, name)
            self.funcs[key] = {"mod": mod, "name": name, "path": path, "line": start, "loc": len(lines),
                               "src": src, "keys": [], "events": set(), "lethal": False,
                               "stream": stream, "rfile": rfile}
        return self.funcs[key]

    def ported(self, f: dict) -> bool:
        if f["lethal"] and not f["keys"]:  # LethalFn: handlers/lethal.rs の `pub fn` 名で判定
            return f["name"] in self._lethal_ported
        return bool(f["keys"]) and all(self.key_ported[k] for k in f["keys"])

    # ------------------------------------------------------------------ #
    def _champions(self) -> None:
        legal_species = {k for k, p in D.POKEDEX.items() if p.regulations}
        items = {k for k, it in D.ITEMS.items() if getattr(it, "regulations", None)}
        for stone, forms in MEGA_STONES.items():
            for base, mega in forms.items():
                if base in legal_species and stone in items and mega in D.POKEDEX:
                    legal_species.add(mega)
        abilities = {a for s in legal_species for a in D.POKEDEX[s].abilities}
        moves = {"わるあがき"}
        for s in legal_species:
            for m in D.POKEDEX[s].learnset or []:
                if m in D.MOVES and "no_effect_in_singles" not in D.MOVES[m].flags:
                    moves.add(m)
        reach = {("ABILITY", a) for a in abilities} | {("ITEM", i) for i in items} | {("MOVE", m) for m in moves}
        reach |= {("AILMENT", a) for a in D.AILMENTS}
        self.legal = {"species": legal_species, "abilities": abilities, "items": items, "moves": moves}

        vol_names, fld_names = set(D.VOLATILES), set(D.FIELDS)

        def add_lits(lits: set[str]) -> None:
            reach.update(("VOLATILE", s) for s in lits & vol_names)
            reach.update(("FIELD", s) for s in lits & fld_names)

        for sub in ("core", "model"):
            for p in (JPOKE_SRC / sub).glob("*.py"):
                add_lits(_string_literals(p.read_text(encoding="utf-8")))
        # lambda 引数 (HandlerArg::Volatile) は登録した効果が到達可能なら到達
        while True:
            before = len(reach)
            for (mod, name), f in self.funcs.items():
                if self.effects_of[(mod, name)] & reach:
                    add_lits(_string_literals(f["src"]))
            for kind, table in (("MOVE", D.MOVES), ("ABILITY", D.ABILITIES), ("ITEM", D.ITEMS),
                                ("VOLATILE", D.VOLATILES), ("FIELD", D.FIELDS)):
                for k, d in table.items():
                    if (kind, k) in reach:
                        for _ev, h in G.handlers_of(d):
                            _m, _n, arg = G.resolve_func(h.func)
                            if arg is not None:
                                add_lits({arg})
            if len(reach) == before:
                break
        self.reach = reach
        for key, f in self.funcs.items():
            f["champ"] = bool(self.effects_of[key] & reach)

    # ------------------------------------------------------------------ #
    def rows(self, stream: str | None = None) -> list[dict]:
        fs = [f for f in self.funcs.values() if stream is None or f["stream"] == stream]
        return sorted(fs, key=lambda f: (not f["champ"], f["path"], f["line"]))

    def summary(self) -> list[tuple[str, int, int, int, int, int]]:
        out = []
        for s in STREAMS:
            fs = [f for f in self.funcs.values() if f["stream"] == s]
            ch = [f for f in fs if f["champ"]]
            out.append((s, len(fs), len(ch), sum(f["loc"] for f in ch), sum(self.ported(f) for f in fs),
                        sum(self.ported(f) for f in ch)))
        return out

    def write_md(self) -> str:
        files = defaultdict(list)
        for f in self.funcs.values():
            files[f["stream"]].append(f["rfile"])
        lines = ["# Phase 3 移植状況 (自動生成: `tools/port_status.py`)", "",
                 "単位は jpoke ハンドラ関数。champions = Pokémon Champions の合法な種族・特性・道具・技から到達しうる"
                 " (判定は tools/port_status.py の doc)。所有と規約は [PHASE3.md](PHASE3.md)。", "",
                 f"合法: 種族 {len(self.legal['species'])} / 特性 {len(self.legal['abilities'])} / "
                 f"道具 {len(self.legal['items'])} / 技 {len(self.legal['moves'])}。", "",
                 "## ストリーム別", "",
                 "| stream | 関数 | champions | champions 行数 | 移植済 | 移植済 (champions) | Rust ファイル |",
                 "|---|---:|---:|---:|---:|---:|---|"]
        for s, n, c, loc, p, pc in self.summary():
            fl = ", ".join(sorted(set(files[s])))
            lines.append(f"| {s} | {n} | {c} | {loc} | {p} | {pc} | {fl} |")
        lines += ["", "## 全関数", "",
                  "| stream | Rust ファイル | 関数 | keys | champ | ported | jpoke |", "|---|---|---|---:|:-:|:-:|---|"]
        for f in sorted(self.funcs.values(), key=lambda f: (STREAMS.index(f["stream"]), not f["champ"],
                                                            f["path"], f["line"])):
            nk = len(f["keys"]) if f["keys"] else "L"
            lines.append(f"| {f['stream']} | {f['rfile']} | `{f['name']}` | {nk} | {'✓' if f['champ'] else ''} | "
                         f"{'✓' if self.ported(f) else ''} | {f['path']}:{f['line']} |")
        return "\n".join(lines) + "\n"


def scenario_unported(st: Status, paths: list[str]) -> int:
    """jpoke でシナリオを走らせ、実際に呼ばれたハンドラのうち未移植のものを (担当, 関数) で表示。"""
    sys.path.insert(0, str(ROOT))
    from jpoke.core.event_manager import EventManager
    from tests.diff.jpoke_runner import run_jpoke
    from tests.diff.scenario import load_scenario

    hit: dict[int, int] = defaultdict(int)
    orig = EventManager._check_handler_validity

    def spy(self, rh, context):
        ok = orig(self, rh, context)
        if ok:
            ev = rh.event.name if hasattr(rh, "event") else None
            for (e, h), i in st.gc.keys.items():
                if h is rh.handler and (ev is None or e == ev):
                    hit[i] += 1
        return ok

    EventManager._check_handler_validity = spy
    try:
        for p in paths:
            run_jpoke(load_scenario(p))
    finally:
        EventManager._check_handler_validity = orig
    bad = 0
    for i, n in sorted(hit.items()):
        if st.key_ported[i]:
            continue
        bad += 1
        ev, h = st.gc.key_list[i]
        mod, name, _ = G.resolve_func(h.func)
        f = st.funcs[(mod, name)]
        print(f"{f['stream']:6} {f['rfile']:22} {name} ({ev}) x{n}  {f['path']}:{f['line']}")
    print(f"handlers reached: {len(hit)} keys, unported: {bad}")
    return 1 if bad else 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--stream", help="H-ab1 等: そのストリームの todo を表示")
    ap.add_argument("--all", action="store_true", help="--stream で移植済みも表示")
    ap.add_argument("--balance", action="store_true", help="(module, 行) 別の作業量を表示")
    ap.add_argument("--scenario", nargs="+", help="差分シナリオ JSON を jpoke で実行し、発火した未移植ハンドラを表示")
    args = ap.parse_args()
    sys.stdout.reconfigure(encoding="utf-8")
    st = Status()
    if args.scenario:
        return scenario_unported(st, args.scenario)
    if args.balance:
        agg = defaultdict(lambda: [0, 0, 0])
        for f in st.funcs.values():
            k = (f["mod"], kana_row(f["name"]) if f["mod"] in SPLIT_MODULES else "-")
            agg[k][0] += 1
            if f["champ"]:
                agg[k][1] += 1
                agg[k][2] += f["loc"]
        for (m, r), (n, c, loc) in sorted(agg.items()):
            print(f"{m:16} {r:7} funcs={n:4} champ={c:4} champ_loc={loc:5}")
        return 0
    if args.stream:
        if args.stream not in STREAMS:
            print(f"unknown stream {args.stream}: {STREAMS}")
            return 2
        for f in st.rows(args.stream):
            if st.ported(f) and not args.all:
                continue
            mark = "C" if f["champ"] else " "
            done = "x" if st.ported(f) else " "
            evs = ",".join(sorted(f["events"])) or "lethal"
            print(f"[{done}]{mark} {f['rfile']:22} {f['name']:40} {f['path']}:{f['line']}  ({evs})")
        return 0
    OUT_MD.write_text(st.write_md(), encoding="utf-8", newline="\n")
    print(f"wrote {OUT_MD.relative_to(ROOT)}")
    for row in st.summary():
        print("{:6} funcs={:4} champ={:4} champ_loc={:5} ported={:3} ported_champ={:3}".format(*row))
    return 0


if __name__ == "__main__":
    sys.exit(main())
