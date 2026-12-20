"""致死率計算 (Phase 6) の Rust 単体テスト用ゴールデンを jpoke から生成する。

使い方 (fast-jpoke ルート, jpoke 入りの .venv):
    .venv/Scripts/python.exe tools/gen_lethal_golden.py
出力: crates/fj-core/src/lethal/lethal_golden.rs (コミット対象)。

各ケース = 1 対 1 の対戦 (jpoke `testing.start_battle` と同じ手順) + 状態設定 + `calc_lethal(..., monitor)`。
期待値は結果列の正規化文字列 (`canon`) と monitor の正規化文字列 (`canon_monitor`)。
Rust 側 (`lethal/tests.rs`) が同じ形式で文字列化して比較する。乱数を使うケース (スターのみ) は含めない。
"""
from __future__ import annotations

from pathlib import Path

from jpoke import Move, Pokemon
from jpoke import testing as t
from jpoke.core.lethal import LethalMonitor

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "crates" / "fj-core" / "src" / "lethal" / "lethal_golden.rs"

STATS = ("atk", "def", "spa", "spd", "spe")

# (group, name, attacker, defender, setup, moves, critical, secondary, max_attack)
# mon = (種族, 特性, 道具)。setup = [("weather", 名, n) | ("terrain", 名, n) | ("ailment", seat, 名)
#   | ("volatile", seat, 名, n) | ("hp", seat, v) | ("boost", seat, stat, v) | ("stat_raised", seat)
#   | ("last_damage", seat, dmg, "physical"|"special")]
G = "ガブリアス"
K = "カイリュー"
CASES = [
    # --- 基本ループ
    ("basic", "tackle3", (G, "", ""), (K, "", ""), [], [("たいあたり", 1)], False, False, 3),
    ("basic", "dragon_tail", (G, "", ""), (K, "", ""), [], [("ドラゴンテール", 1)], False, False, 10),
    ("basic", "scale_shot4", (G, "", ""), (K, "", ""), [], [("スケイルショット", 4)], False, False, 3),
    ("basic", "scale_shot5", (G, "", ""), (K, "", ""), [], [("スケイルショット", 5)], False, False, 3),
    ("basic", "list_moves", (G, "", ""), ("カビゴン", "", ""), [], [("でんこうせっか", 1), ("じしん", 1)], False, False, 4),
    ("basic", "critical", (G, "", ""), (K, "", ""), [], [("ドラゴンテール", 1)], True, False, 3),
    ("basic", "immune_ground", (G, "", ""), ("リザードン", "", ""), [], [("じしん", 1)], False, False, 2),
    ("basic", "status_move", (G, "", ""), (K, "", ""), [], [("つるぎのまい", 1)], False, False, 2),
    ("basic", "low_hp", (G, "", ""), (K, "", ""), [("hp", 1, 30)], [("たいあたり", 2)], False, False, 3),
    # --- 特性
    ("ability", "multiscale", (G, "", ""), (K, "マルチスケイル", ""), [], [("ドラゴンテール", 1)], False, False, 3),
    ("ability", "multiscale_multi", (G, "", ""), (K, "マルチスケイル", ""), [], [("スケイルショット", 4)], False, False, 2),
    ("ability", "sturdy_big", (G, "", ""), ("ヒトカゲ", "がんじょう", ""), [], [("げきりん", 1)], False, False, 2),
    ("ability", "sturdy_ohko", (G, "", ""), ("カビゴン", "がんじょう", ""), [], [("じわれ", 1)], False, False, 3),
    ("ability", "sturdy_multi", (G, "", ""), ("ヒトカゲ", "がんじょう", ""), [], [("スケイルショット", 3)], False, False, 2),
    ("ability", "disguise", (G, "", ""), ("ミミッキュ", "ばけのかわ", ""), [], [("じしん", 1)], False, False, 3),
    ("ability", "disguise_fixed", (G, "", ""), ("ミミッキュ", "ばけのかわ", ""), [], [("いかりのまえば", 1)], False, False, 3),
    ("ability", "parental_bond", ("ガルーラ", "おやこあい", ""), ("カビゴン", "", ""), [], [("すてみタックル", 1)], False, False, 3),
    ("ability", "parental_bond_superfang", ("ガルーラ", "おやこあい", ""), ("カビゴン", "", ""), [], [("いかりのまえば", 1)], False, False, 3),
    ("ability", "parental_bond_falseswipe", ("ガルーラ", "おやこあい", ""), ("ヒトカゲ", "", ""), [], [("みねうち", 1)], False, False, 3),
    ("ability", "parental_bond_multiscale", ("ガルーラ", "おやこあい", ""), (K, "マルチスケイル", ""), [], [("すてみタックル", 1)], False, False, 3),
    ("ability", "ice_body", (G, "", ""), (K, "アイスボディ", ""), [("weather", "ゆき", 5)], [("たいあたり", 1)], False, False, 3),
    ("ability", "rain_dish", (G, "", ""), (K, "あめうけざら", ""), [("weather", "あめ", 5)], [("たいあたり", 1)], False, False, 3),
    ("ability", "dry_skin_rain", (G, "", ""), (K, "かんそうはだ", ""), [("weather", "あめ", 5)], [("たいあたり", 1)], False, False, 3),
    ("ability", "dry_skin_sun", (G, "", ""), (K, "かんそうはだ", ""), [("weather", "はれ", 5)], [("たいあたり", 1)], False, False, 3),
    ("ability", "solar_power", (G, "", ""), ("リザードン", "サンパワー", ""), [("weather", "はれ", 5)], [("たいあたり", 1)], False, False, 3),
    ("ability", "poison_heal", (G, "", ""), (K, "ポイズンヒール", ""), [("ailment", 1, "どく")], [("たいあたり", 1)], False, False, 3),
    ("ability", "poison_heal_toxic", (G, "", ""), (K, "ポイズンヒール", ""), [("ailment", 1, "もうどく")], [("たいあたり", 1)], False, False, 3),
    ("ability", "stamina", (G, "", ""), (K, "じきゅうりょく", ""), [], [("ドラゴンテール", 1)], False, False, 4),
    # --- 道具
    ("item", "leftovers", (G, "", ""), (K, "", "たべのこし"), [], [("たいあたり", 1)], False, False, 3),
    ("item", "black_sludge", (G, "", ""), (K, "", "くろいヘドロ"), [], [("たいあたり", 1)], False, False, 3),
    ("item", "black_sludge_poison", (G, "", ""), ("フシギダネ", "", "くろいヘドロ"), [], [("たいあたり", 1)], False, False, 3),
    ("item", "focus_sash", (G, "", ""), ("ヒトカゲ", "", "きあいのタスキ"), [], [("げきりん", 1)], False, False, 2),
    ("item", "focus_sash_multi", (G, "", ""), ("ヒトカゲ", "", "きあいのタスキ"), [], [("スケイルショット", 2)], False, False, 2),
    ("item", "sitrus", (G, "", ""), (K, "", "オボンのみ"), [], [("ドラゴンテール", 1)], False, False, 4),
    ("item", "oran", (G, "", ""), ("ヒトカゲ", "", "オレンのみ"), [], [("たいあたり", 1)], False, False, 5),
    ("item", "figy", (G, "", ""), (K, "", "フィラのみ"), [], [("ドラゴンテール", 1)], False, False, 4),
    ("item", "iapapa_heal_block", (G, "", ""), (K, "", "イアのみ"), [("volatile", 1, "かいふくふうじ", 5)], [("ドラゴンテール", 1)], False, False, 4),
    ("item", "kee", (G, "", ""), (K, "", "アッキのみ"), [], [("ドラゴンテール", 1)], False, False, 3),
    ("item", "kee_sheer_force", (G, "ちからずく", ""), (K, "", "アッキのみ"), [], [("かみなりパンチ", 1)], False, False, 2),
    ("item", "maranga", (G, "", ""), (K, "", "タラプのみ"), [], [("りゅうのはどう", 1)], False, False, 3),
    ("item", "colbur", (G, "", ""), ("エーフィ", "", "ナモのみ"), [], [("かみくだく", 1)], False, False, 3),
    ("item", "chilan", (G, "", ""), (K, "", "ホズのみ"), [], [("たいあたり", 1)], False, False, 3),
    ("item", "occa", (G, "", ""), ("フシギダネ", "", "オッカのみ"), [], [("かえんほうしゃ", 1)], False, False, 3),
    ("item", "occa_not_se", (G, "", ""), (K, "", "オッカのみ"), [], [("かえんほうしゃ", 1)], False, False, 3),
    ("item", "yache_multi", (G, "", ""), ("ミニリュウ", "", "ヤチェのみ"), [], [("つららばり", 3)], False, False, 2),
    # --- 固定ダメージ技
    ("fixed", "night_shade", (G, "", ""), (K, "", ""), [], [("ナイトヘッド", 1)], False, False, 10),
    ("fixed", "seismic_toss_ghost", (G, "", ""), ("ゲンガー", "", ""), [], [("ちきゅうなげ", 1)], False, False, 2),
    ("fixed", "night_shade_wonder_guard", (G, "", ""), ("ヌケニン", "ふしぎなまもり", ""), [], [("ナイトヘッド", 1)], False, False, 2),
    ("fixed", "super_fang", (G, "", ""), (K, "", ""), [], [("いかりのまえば", 1)], False, False, 10),
    ("fixed", "super_fang_sash", (G, "", ""), ("ヒトカゲ", "", "きあいのタスキ"), [("hp", 1, 1)], [("いかりのまえば", 1)], False, False, 3),
    ("fixed", "endeavor", (G, "", ""), (K, "", ""), [("hp", 0, 20)], [("がむしゃら", 1)], False, False, 3),
    ("fixed", "fissure", (G, "", ""), (K, "", ""), [], [("じわれ", 1)], False, False, 2),
    ("fixed", "fissure_sash", (G, "", ""), (K, "", "きあいのタスキ"), [], [("じわれ", 1)], False, False, 3),
    ("fixed", "sheer_cold_ice", (G, "", ""), ("ユキワラシ", "", ""), [], [("ぜったいれいど", 1)], False, False, 2),
    ("fixed", "false_swipe", (G, "", ""), ("ヒトカゲ", "", ""), [], [("みねうち", 1)], False, False, 3),
    ("fixed", "final_gambit", (G, "", ""), (K, "", ""), [], [("いのちがけ", 1)], False, False, 3),
    ("fixed", "final_gambit_then", (G, "", ""), (K, "", ""), [], [("いのちがけ", 1), ("じしん", 1)], False, False, 3),
    ("fixed", "counter_none", (G, "", ""), (K, "", ""), [], [("カウンター", 1)], False, False, 2),
    ("fixed", "counter", (G, "", ""), (K, "", ""), [("last_damage", 0, 40, "physical")], [("カウンター", 1)], False, False, 3),
    ("fixed", "mirror_coat", (G, "", ""), (K, "", ""), [("last_damage", 0, 33, "special")], [("ミラーコート", 1)], False, False, 3),
    ("fixed", "metal_burst", (G, "", ""), (K, "", ""), [("last_damage", 0, 33, "special")], [("メタルバースト", 1)], False, False, 3),
    ("fixed", "comeuppance", (G, "", ""), (K, "", ""), [("last_damage", 0, 51, "physical")], [("ほうふく", 1)], False, False, 3),
    # --- 技 (命中後効果)
    ("move", "g_force", (G, "", ""), (K, "", ""), [], [("Gのちから", 1)], False, True, 3),
    ("move", "g_force_nosec", (G, "", ""), (K, "", ""), [], [("Gのちから", 1)], False, False, 3),
    ("move", "v_create", ("リザードン", "", ""), ("カビゴン", "", ""), [], [("Vジェネレート", 1)], False, True, 2),
    ("move", "acid_spray", (K, "", ""), ("カビゴン", "", ""), [], [("アシッドボム", 1)], False, False, 3),
    ("move", "hyperspace_fury", (G, "", ""), ("カビゴン", "", ""), [], [("いじげんラッシュ", 1)], False, False, 2),
    ("move", "overheat", ("リザードン", "", ""), ("カビゴン", "", ""), [], [("オーバーヒート", 1)], False, False, 3),
    ("move", "leaf_storm", ("リザードン", "", ""), ("カビゴン", "", ""), [], [("リーフストーム", 1)], False, False, 3),
    ("move", "draco_meteor", (G, "", ""), ("カビゴン", "", ""), [], [("りゅうせいぐん", 1)], False, False, 3),
    ("move", "superpower", (G, "", ""), ("カビゴン", "", ""), [], [("ばかぢから", 1)], False, False, 3),
    ("move", "meteor_beam_noclamp", (G, "", ""), ("カビゴン", "", ""), [("boost", 0, "spa", 6)], [("メテオビーム", 1)], False, True, 2),
    ("move", "electro_shot", (G, "", ""), ("カビゴン", "", ""), [], [("エレクトロビーム", 1)], False, True, 2),
    ("move", "clear_smog", (G, "", ""), (K, "", ""), [("boost", 1, "def", 2), ("boost", 1, "spd", -1)], [("クリアスモッグ", 1)], False, False, 2),
    ("move", "spit_up", (G, "", ""), (K, "", ""), [("volatile", 0, "たくわえる", 2), ("boost", 0, "def", 2), ("boost", 0, "spd", 2)], [("はきだす", 1)], False, False, 2),
    ("move", "whirlpool", (G, "", ""), (K, "", ""), [], [("うずしお", 1)], False, False, 4),
    ("move", "salt_cure", (G, "", ""), ("カメックス", "", ""), [], [("しおづけ", 1)], False, True, 3),
    ("move", "psychic_noise", (G, "", ""), (K, "", "たべのこし"), [], [("サイコノイズ", 1)], False, True, 3),
    ("move", "mortal_spin", (G, "", ""), (K, "", ""), [], [("キラースピン", 1)], False, True, 3),
    ("move", "inferno", (G, "", ""), (K, "", ""), [], [("れんごく", 1)], False, True, 3),
    ("move", "sparkling_aria", (G, "", ""), (K, "", ""), [("ailment", 1, "やけど")], [("うたかたのアリア", 1)], False, True, 2),
    ("move", "alluring_voice", (G, "", ""), (K, "", ""), [("stat_raised", 1)], [("みわくのボイス", 1)], False, True, 2),
    ("move", "burning_jealousy", (G, "", ""), (K, "", ""), [("stat_raised", 1)], [("しっとのほのお", 1)], False, True, 2),
    ("move", "fling_flame_orb", (G, "", "かえんだま"), (K, "", ""), [], [("なげつける", 1)], False, True, 3),
    ("move", "fling_sitrus", (G, "", "オボンのみ"), (K, "", ""), [], [("なげつける", 1)], False, True, 3),
    ("move", "fling_white_herb", (G, "", "しろいハーブ"), (K, "", ""), [("boost", 1, "def", -2), ("boost", 1, "atk", 1)], [("なげつける", 1)], False, True, 2),
    ("move", "fling_figy", (G, "", "フィラのみ"), (K, "", ""), [], [("なげつける", 1)], False, True, 2),
    ("move", "fling_liechi_ripen", (G, "", "チイラのみ"), (K, "じゅくせい", ""), [], [("なげつける", 1)], False, True, 2),
    ("move", "power_up_punch", (G, "", ""), ("カビゴン", "", ""), [], [("グロウパンチ", 1)], False, True, 3),
    ("move", "fiery_dance", (G, "", ""), ("カビゴン", "", ""), [], [("ほのおのまい", 1)], False, True, 3),
    ("move", "fire_lash", (G, "", ""), ("カビゴン", "", ""), [], [("ほのおのムチ", 1)], False, True, 3),
    ("move", "apple_acid", (G, "", ""), ("カビゴン", "", ""), [], [("りんごさん", 1)], False, True, 3),
    ("move", "lumina_crash", (G, "", ""), ("カビゴン", "", ""), [], [("ルミナコリジョン", 1)], False, True, 3),
    ("move", "spin_out", (G, "", ""), ("カビゴン", "", ""), [], [("ホイールスピン", 1)], False, False, 2),
    ("move", "make_it_rain", (G, "", ""), ("カビゴン", "", ""), [], [("ゴールドラッシュ", 1)], False, False, 3),
    # --- 状態異常・揮発状態・場 (ターン終了時)
    ("status", "poison", (G, "", ""), ("カバルドン", "", ""), [("ailment", 1, "どく")], [("ドラゴンテール", 1)], False, False, 10),
    ("status", "toxic", (G, "", ""), (K, "", ""), [("ailment", 1, "もうどく")], [("たいあたり", 1)], False, False, 6),
    ("status", "burn", (G, "", ""), (K, "", ""), [("ailment", 1, "やけど")], [("たいあたり", 1)], False, False, 3),
    ("status", "curse", (G, "", ""), (K, "", ""), [("volatile", 1, "のろい", 5)], [("たいあたり", 1)], False, False, 5),
    ("status", "leech_seed", (G, "", ""), (K, "", ""), [("volatile", 1, "やどりぎのタネ", 5)], [("たいあたり", 1)], False, False, 3),
    ("status", "aqua_ring", (G, "", ""), (K, "", ""), [("volatile", 1, "アクアリング", 5)], [("たいあたり", 1)], False, False, 3),
    ("status", "ingrain", (G, "", ""), (K, "", ""), [("volatile", 1, "ねをはる", 5)], [("たいあたり", 1)], False, False, 3),
    ("status", "salt_cure_water", (G, "", ""), ("カメックス", "", ""), [("volatile", 1, "しおづけ", 5)], [("たいあたり", 1)], False, False, 3),
    ("status", "bind", (G, "", ""), (K, "", ""), [("volatile", 1, "バインド", 5)], [("たいあたり", 1)], False, False, 3),
    ("status", "sandstorm", (G, "", ""), (K, "", ""), [("weather", "すなあらし", 5)], [("たいあたり", 1)], False, False, 3),
    ("status", "sandstorm_steel", (G, "", ""), ("ハッサム", "", ""), [("weather", "すなあらし", 5)], [("たいあたり", 1)], False, False, 2),
    ("status", "grassy", (G, "", ""), ("カビゴン", "", ""), [("terrain", "グラスフィールド", 5)], [("たいあたり", 1)], False, False, 3),
    ("status", "grassy_floating", (G, "", ""), (K, "", ""), [("terrain", "グラスフィールド", 5)], [("たいあたり", 1)], False, False, 3),
    ("status", "combo", (G, "", ""), (K, "", "たべのこし"), [("ailment", 1, "やけど"), ("volatile", 1, "やどりぎのタネ", 5), ("weather", "すなあらし", 5)], [("たいあたり", 1)], False, False, 6),
]


def build(case):
    _g, _n, atk, dfn, setup, _moves, _c, _s, _m = case
    mons = [Pokemon(name, ability_name=ab, item_name=it) for name, ab, it in (atk, dfn)]
    b = t.start_battle(team0=[mons[0]], team1=[mons[1]])
    for op in setup:
        kind = op[0]
        if kind == "weather":
            b.set_weather(op[1], op[2])
        elif kind == "terrain":
            b.set_terrain(op[1], op[2])
        elif kind == "ailment":
            b.set_ailment(b.actives[op[1]], op[2])
        elif kind == "volatile":
            b.set_volatile(b.actives[op[1]], op[2], count=op[3])
        elif kind == "hp":
            b.actives[op[1]].hp = op[2]
        elif kind == "boost":
            b.actives[op[1]].boosts[op[2]] = op[3]
        elif kind == "stat_raised":
            b.actives[op[1]].stat_raised_this_turn = True
        elif kind == "last_damage":
            b.actives[op[1]].memory["turn"]["last_damage_taken"] = {"damage": op[2], "category": op[3]}
        else:
            raise ValueError(op)
    return b


def canon_dist(d) -> str:
    items = sorted(d.items(), key=lambda kv: (kv[0].value, kv[0].ability_enabled, kv[0].item_enabled))
    return ",".join(f"{s.value}{'T' if s.ability_enabled else 'F'}{'T' if s.item_enabled else 'F'}*{f}"
                    for s, f in items)


def canon(results) -> str:
    return ";".join(f"{r.attack_count}.{r.hit_count}[{canon_dist(r.hp_dist)}][{canon_dist(r.damage_dist)}]"
                    for r in results)


def canon_mon(m) -> str:
    boosts = ",".join(f"{s}{m.boosts[s]}" for s in STATS if m.boosts[s])
    vols = ",".join(m.volatiles)
    return f"hp{m.hp} b[{boosts}] a[{m.ailment.name}] v[{vols}] i[{m.item.name}]"


def canon_monitor(mon) -> str:
    return f"A:{canon_mon(mon.attacker)} D:{canon_mon(mon.defender)}"


def rs_str(s: str) -> str:
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def rs_setup(op) -> str:
    kind = op[0]
    if kind in ("weather", "terrain"):
        return f'S::{kind.capitalize()}({rs_str(op[1])}, {op[2]})'
    if kind == "ailment":
        return f"S::Ailment({op[1]}, {rs_str(op[2])})"
    if kind == "volatile":
        return f"S::Volatile({op[1]}, {rs_str(op[2])}, {op[3]})"
    if kind == "hp":
        return f"S::Hp({op[1]}, {op[2]})"
    if kind == "boost":
        return f"S::Boost({op[1]}, {rs_str(op[2])}, {op[3]})"
    if kind == "stat_raised":
        return f"S::StatRaised({op[1]})"
    if kind == "last_damage":
        return f"S::LastDamage({op[1]}, {op[2]}, {rs_str(op[3])})"
    raise ValueError(op)


def main() -> None:
    lines = [
        "// 自動生成: tools/gen_lethal_golden.py (jpoke から)。手編集禁止。",
        "use super::{Case, S};",
        "",
        "#[rustfmt::skip]",
        "pub(super) const CASES: &[Case] = &[",
    ]
    for case in CASES:
        g, name, atk, dfn, setup, moves, crit, sec, max_attack = case
        b = build(case)
        mon = LethalMonitor()
        mv = [(Move(m), n) for m, n in moves]
        res = t.calc_lethal(b, player_idx=0, moves=mv, critical=crit, secondary=sec,
                            max_attack=max_attack, monitor=mon)
        lines.append("    Case {")
        lines.append(f"        group: {rs_str(g)}, name: {rs_str(name)},")
        lines.append(f"        atk: ({', '.join(rs_str(x) for x in atk)}), def: ({', '.join(rs_str(x) for x in dfn)}),")
        lines.append(f"        setup: &[{', '.join(rs_setup(op) for op in setup)}],")
        lines.append(f"        moves: &[{', '.join(f'({rs_str(m)}, {n})' for m, n in moves)}],")
        lines.append(f"        critical: {str(crit).lower()}, secondary: {str(sec).lower()}, max_attack: {max_attack},")
        lines.append(f"        expect: {rs_str(canon(res))},")
        lines.append(f"        monitor: {rs_str(canon_monitor(mon))},")
        lines.append("    },")
    lines.append("];")
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print(f"wrote {OUT} ({len(CASES)} cases)")


if __name__ == "__main__":
    main()
