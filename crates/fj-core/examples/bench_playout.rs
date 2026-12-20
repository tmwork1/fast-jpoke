//! 対戦の簡易ベンチ: `cargo run -p fj-core --release --example bench_playout [N]`。
//! (1) 3v3 (ハンドラなし攻撃技のみ、特性・道具なし)、(2) champions 合法の 3v3 (実在の特性・道具・変化技込み)
//! を SharedRandom 方策で play_out し、1 step (= 1 ターン) あたりの時間と Battle の clone / branch コストを測る。

use std::hint::black_box;
use std::time::Instant;

use fj_core::fj_data::{Ability, Item, Move, Species};
use fj_core::{Battle, BattleOption, Pokemon, PokemonBuild, SwitchPolicy};

fn mon(species: &str, moves: &[&str]) -> Pokemon {
    let mut b = PokemonBuild::new(Species::from_name(species).unwrap());
    b.moves = moves.iter().map(|m| Move::from_name(m).unwrap()).collect();
    Pokemon::new(&b)
}

fn mon_full(species: &str, ability: &str, item: &str, moves: &[&str]) -> Pokemon {
    let mut b = PokemonBuild::new(Species::from_name(species).unwrap());
    b.moves = moves.iter().map(|m| Move::from_name(m).unwrap()).collect();
    b.ability = Ability::from_name(ability).unwrap();
    b.item = Item::from_name(item).unwrap();
    Pokemon::new(&b)
}

/// champions 合法の典型的な 3v3 (特性・道具・変化技込み)。
fn new_champ_battle(seed: u32) -> Battle {
    let t0 = [
        mon_full(
            "ガブリアス",
            "さめはだ",
            "こだわりスカーフ",
            &["じしん", "ドラゴンクロー", "ストーンエッジ", "つるぎのまい"],
        ),
        mon_full(
            "カイリュー",
            "マルチスケイル",
            "いのちのたま",
            &["しんそく", "りゅうのまい", "じしん", "ほのおのパンチ"],
        ),
        mon_full(
            "サーフゴー",
            "おうごんのからだ",
            "こだわりメガネ",
            &[
                "ゴールドラッシュ",
                "シャドーボール",
                "わるだくみ",
                "10まんボルト",
            ],
        ),
    ];
    let t1 = [
        mon_full(
            "ハッサム",
            "テクニシャン",
            "オボンのみ",
            &[
                "バレットパンチ",
                "とんぼがえり",
                "つるぎのまい",
                "はねやすめ",
            ],
        ),
        mon_full(
            "ミミッキュ",
            "ばけのかわ",
            "きあいのタスキ",
            &["じゃれつく", "かげうち", "つるぎのまい", "シャドークロー"],
        ),
        mon_full(
            "ドドゲザン",
            "まけんき",
            "たべのこし",
            &["ドゲザン", "ふいうち", "アイアンヘッド", "まもる"],
        ),
    ];
    let mut b = Battle::new(
        [t0.into_iter().collect(), t1.into_iter().collect()],
        seed,
        3,
        BattleOption::default(),
    );
    b.policies = [SwitchPolicy::SharedRandom, SwitchPolicy::SharedRandom];
    b
}

fn new_battle(seed: u32) -> Battle {
    let t0 = [
        mon(
            "ガブリアス",
            &[
                "アクアテール",
                "かげうち",
                "ストーンエッジ",
                "ドラゴンクロー",
            ],
        ),
        mon(
            "カイリュー",
            &["アクアジェット", "しんそく", "ドラゴンクロー"],
        ),
        mon("メタグロス", &["ボディプレス", "サイコショック"]),
    ];
    let t1 = [
        mon("ハッサム", &["アクセルロック", "イカサマ", "シザークロス"]),
        mon("ドサイドン", &["イカサマ", "ドリルライナー"]),
        mon("ミミッキュ", &["かげうち", "つじぎり"]),
    ];
    let mut b = Battle::new(
        [t0.into_iter().collect(), t1.into_iter().collect()],
        seed,
        3,
        BattleOption::default(),
    );
    b.policies = [SwitchPolicy::SharedRandom, SwitchPolicy::SharedRandom];
    b
}

fn main() {
    let n: u32 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(20_000);
    let sel: [u8; 3] = [0, 1, 2];

    for (label, mk) in [
        ("plain", new_battle as fn(u32) -> Battle),
        ("champ", new_champ_battle as fn(u32) -> Battle),
    ] {
        let mut steps = 0u64;
        let t = Instant::now();
        for seed in 0..n {
            let mut b = mk(seed);
            b.start([&sel, &sel]);
            b.play_out(100);
            steps += b.turn as u64;
            black_box(&b);
        }
        let el = t.elapsed();
        println!(
            "play_out[{label}]: {n} 対戦, {steps} step, {:.3} s, {:.2} µs/step, {:.2} µs/対戦 (構築・start 込み)",
            el.as_secs_f64(),
            el.as_secs_f64() * 1e6 / steps as f64,
            el.as_secs_f64() * 1e6 / n as f64
        );
        clone_bench(label, mk, &sel);
    }
}

fn clone_bench(label: &str, mk: fn(u32) -> Battle, sel: &[u8; 3]) {
    // clone / branch (開始直後の盤面)
    let mut b = mk(1);
    b.start([sel, sel]);
    let iters = 200_000;
    let t = Instant::now();
    for _ in 0..iters {
        black_box(black_box(&b).clone());
    }
    let c = t.elapsed().as_secs_f64() * 1e9 / iters as f64;
    let t = Instant::now();
    for _ in 0..iters {
        black_box(b.branch());
    }
    let br = t.elapsed().as_secs_f64() * 1e9 / iters as f64;
    println!(
        "clone[{label}]: {c:.0} ns, branch: {br:.0} ns, size_of::<Battle>() = {} B",
        std::mem::size_of::<Battle>()
    );
}
