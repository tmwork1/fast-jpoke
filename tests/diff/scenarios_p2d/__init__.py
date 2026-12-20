"""P2-D (ターン進行) 用の差分テストシナリオ: ハンドラを持たない攻撃技・特性なし・道具なしの素の対戦。

形式は `tests.diff.jpoke_runner.run_jpoke` と同じ (seed/teams/commands/max_turns/battle_kwargs)。
コマンド列は「その席が方策を問われた順」(行動・瀕死交代・割り込み交代) に消費し、尽きたら合法手の先頭。
Rust 側は `Battle::start(選出=先頭 n_selected 体)` → `policies = Scripted(列)` → `play_out(max_turns)` で同じ決定列になる。

`expect`: jpoke 実行のログに現れるべき LogCode 名 (シナリオが意図した経路を通ることの検査。
test_scenarios_jpoke.py が確認する)。統合時は Rust 側と全 snapshot を `first_divergence` で比較する。
"""
from __future__ import annotations

from typing import Any


def _mon(name: str, *moves: str, **kw: Any) -> dict[str, Any]:
    return {"name": name, "moves": list(moves), **kw}


SCENARIOS: dict[str, dict[str, Any]] = {
    # 優先度 (しんそく +2) と決着ログ (GAME_WON/GAME_LOST)
    "priority_ko": {
        "seed": 1,
        "teams": [[_mon("ガブリアス", "ドラゴンクロー")], [_mon("カイリュー", "しんそく")]],
        "commands": [[], []],
        "max_turns": 30,
        "expect": ["PP_CONSUMED", "HP_CHANGED", "GAME_WON", "GAME_LOST"],
    },
    # 同速: 交代フェーズの resolve_speed_order と行動順の shuffle (RNG①②)
    "speed_tie_mirror": {
        "seed": 7,
        "teams": [[_mon("ガブリアス", "ドラゴンクロー")], [_mon("ガブリアス", "ドラゴンクロー")]],
        "commands": [[], []],
        "max_turns": 30,
        "expect": ["GAME_WON"],
    },
    # 同速 + 同優先度 (+1) と急所ランク (crit_ratio 付き技)
    "speed_tie_priority_crit": {
        "seed": 11,
        "teams": [
            [_mon("ルカリオ", "マッハパンチ", "バレットパンチ")],
            [_mon("ルカリオ", "バレットパンチ", "マッハパンチ")],
        ],
        "commands": [["MOVE_0", "MOVE_1"] * 10, ["MOVE_1", "MOVE_0"] * 10],
        "max_turns": 30,
        "expect": ["GAME_WON"],
    },
    # 命中判定 (80/75) と外れ (MOVE_MISSED)
    "accuracy_miss": {
        "seed": 2,
        "teams": [
            [_mon("ドサイドン", "ストーンエッジ", "メガトンキック")],
            [_mon("カビゴン", "メガトンキック", "クロスチョップ")],
        ],
        "commands": [["MOVE_0", "MOVE_1"] * 10, ["MOVE_0", "MOVE_1"] * 10],
        "max_turns": 30,
        "expect": ["MOVE_MISSED", "GAME_WON"],
    },
    # 連続技 2-5 回 (random() 1 回) / 2 回固定
    "multi_hit_2_5": {
        "seed": 5,
        "teams": [
            [_mon("パルシェン", "つららばり", "ロックブラスト")],
            [_mon("カイリュー", "ダブルウイング", "ドラゴンアロー")],
        ],
        "commands": [["MOVE_0", "MOVE_1"] * 10, ["MOVE_0", "MOVE_1"] * 10],
        "max_turns": 30,
        "expect": ["GAME_WON"],
    },
    # ヒットごと命中判定 + power_sequence (トリプルアクセル) / 10 回 (ネズミざん)
    "multi_hit_each_check": {
        "seed": 9,
        "teams": [
            [_mon("マニューラ", "トリプルアクセル", "ネズミざん")],
            [_mon("ボーマンダ", "ドラゴンクロー")],
        ],
        "commands": [["MOVE_0", "MOVE_1"] * 10, []],
        "max_turns": 30,
        "expect": ["GAME_WON"],
    },
    # タイプ無効 (ノーマル→ゴースト、ゴースト→ノーマル、じめん→ひこう: is_floating)
    "type_immunity": {
        "seed": 2,
        "teams": [
            [_mon("ケッキング", "しんそく", "ドリルライナー")],
            [_mon("ゲンガー", "シャドーパンチ", "かふんだんご")],
        ],
        "commands": [["MOVE_0", "MOVE_1", "MOVE_1", "MOVE_1"] * 5, ["MOVE_0", "MOVE_1"] * 10],
        "max_turns": 20,
        "expect": ["MOVE_IMMUNED"],
    },
    "ground_vs_flying": {
        "seed": 4,
        "teams": [[_mon("ガブリアス", "ドリルライナー", "ストーンエッジ")], [_mon("ギャラドス", "アクアテール")]],
        "commands": [["MOVE_0", "MOVE_1"] * 10, []],
        "max_turns": 20,
        "expect": ["MOVE_IMMUNED"],
    },
    # 3 体選出: 瀕死交代 (方策 = 合法手の先頭) と全滅判定
    "faint_switch_3v3": {
        "seed": 13,
        "teams": [
            [_mon("ガブリアス", "ドラゴンクロー", "ストーンエッジ"), _mon("ハッサム", "バレットパンチ", "シザークロス"),
             _mon("ギャラドス", "アクアテール")],
            [_mon("カイリュー", "しんそく", "ドラゴンクロー"), _mon("メタグロス", "バレットパンチ"),
             _mon("ゲンガー", "シャドーパンチ")],
        ],
        "commands": [[], []],
        "max_turns": 50,
        "expect": ["SWITCHED_OUT", "SWITCHED_IN", "GAME_WON"],
    },
    # 任意交代 (交代フェーズ) と瀕死交代先の明示指定
    "voluntary_switch": {
        "seed": 17,
        "teams": [
            [_mon("カビゴン", "メガトンキック"), _mon("ハッサム", "シザークロス"), _mon("サーナイト", "サイコショック")],
            [_mon("ルカリオ", "はどうだん", "バレットパンチ"), _mon("ドサイドン", "ストーンエッジ"),
             _mon("フシギバナ", "タネばくだん")],
        ],
        "commands": [
            ["SWITCH_1", "MOVE_0", "SWITCH_2", "MOVE_0", "MOVE_0", "SWITCH_0"],
            ["MOVE_0", "SWITCH_2", "MOVE_0", "MOVE_0"],
        ],
        "max_turns": 40,
        "expect": ["SWITCHED_OUT", "GAME_WON"],
    },
    # ダメージ計算の分岐 (イカサマ / ボディプレス / サイコショック) と性格・努力値・レベル
    "stat_variants": {
        "seed": 19,
        "teams": [
            [_mon("メタグロス", "ボディプレス", "サイコショック", nature="ずぶとい",
                  evs=[32, 0, 32, 0, 0, 0], level=60)],
            [_mon("ドサイドン", "イカサマ", "ドリルライナー", nature="いじっぱり", evs=[0, 32, 0, 0, 0, 0])],
        ],
        "commands": [["MOVE_0", "MOVE_1"] * 10, ["MOVE_0", "MOVE_1"] * 10],
        "max_turns": 30,
        "expect": ["GAME_WON"],
    },
    # テラスタル (TERASALLIZED ログ、テラ STAB)
    "terastal": {
        "seed": 23,
        "teams": [
            [_mon("カイリュー", "しんそく", "ドラゴンクロー", tera_type="ノーマル")],
            [_mon("ガブリアス", "ドラゴンクロー", "ストーンエッジ", tera_type="はがね")],
        ],
        "commands": [["TERASTAL_0", "MOVE_0"], ["TERASTAL_0", "MOVE_1"]],
        "max_turns": 30,
        "expect": ["TERASALLIZED", "GAME_WON"],
    },
    # オプション: 急所常時判定モード / ダメージ平均 / 命中固定 (RNG 消費の有無が変わる)
    "options_always_crit_avg": {
        "seed": 29,
        "teams": [[_mon("ハッサム", "シザークロス", "つじぎり")], [_mon("サーナイト", "サイコショック")]],
        "commands": [["MOVE_0", "MOVE_1"] * 10, []],
        "max_turns": 30,
        "battle_kwargs": {"critical_mode": "always", "damage_roll": "average", "accuracy_fix_threshold": 1},
        "expect": ["GAME_WON"],
    },
}


def scenario(name: str) -> dict[str, Any]:
    """run_jpoke に渡せる dict (expect を除く)。"""
    return {k: v for k, v in SCENARIOS[name].items() if k != "expect"}
