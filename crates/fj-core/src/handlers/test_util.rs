//! ハンドラ単体テスト用の最小ビルダ (指揮者所有, docs/PHASE3.md)。公開 API (`PokemonBuild` → `Battle::new` → `start`)
//! で組むので、状態の既定値は jpoke と同じ。ログは有効。

use arrayvec::ArrayVec;

use crate::handlers::prelude::*;
use crate::state::{BattleOption, Pokemon, PokemonBuild};

/// 種族 + 技 1 つ (+ 任意の特性/道具) の構築引数。
pub fn mon(sp: Species, mv: Move) -> PokemonBuild {
    let mut b = PokemonBuild::new(sp);
    b.moves = [mv].into_iter().collect();
    b
}

/// 任意の構築引数で 1 体ずつ、seed=1 で `start` まで済ませた対戦 (登場時ハンドラは発火済み)。
pub fn battle_with(p0: PokemonBuild, p1: PokemonBuild) -> Battle {
    battle_teams(&[p0], &[p1])
}

/// 任意チーム (先頭を選出・繰り出し、残りは控え)。
pub fn battle_teams(t0: &[PokemonBuild], t1: &[PokemonBuild]) -> Battle {
    let team = |t: &[PokemonBuild]| t.iter().map(Pokemon::new).collect::<ArrayVec<Pokemon, 6>>();
    let mut b = Battle::new([team(t0), team(t1)], 1, 1, BattleOption::default());
    b.set_logging(true);
    let s0: Vec<u8> = (0..t0.len() as u8).collect();
    let s1: Vec<u8> = (0..t1.len() as u8).collect();
    b.start([&s0, &s1]);
    b
}

/// 種族のみ (技 はねる)。
pub fn battle1(a: Species, d: Species) -> Battle {
    battle_with(PokemonBuild::new(a), PokemonBuild::new(d))
}

/// 種族のみのチーム。
pub fn battle3(t0: &[Species], t1: &[Species]) -> Battle {
    let f = |t: &[Species]| t.iter().map(|&s| PokemonBuild::new(s)).collect::<Vec<_>>();
    battle_teams(&f(t0), &f(t1))
}

/// 席 `seat` の場のポケモン。
pub fn active(b: &Battle, seat: u8) -> MonRef {
    b.active(seat).expect("active が無い")
}

/// 席 `seat` の相手の場のポケモン。
pub fn foe_of(b: &Battle, seat: u8) -> MonRef {
    active(b, 1 - seat)
}

/// 席 `seat` が `mv` (一時技) で相手を攻撃する AttackCtx。
pub fn attack_ctx(b: &Battle, seat: u8, mv: Move) -> AttackCtx {
    AttackCtx::new(
        active(b, seat),
        Some(foe_of(b, seat)),
        ActiveMove::temp(mv, false),
    )
}

/// 現在までのログの LogCode 列。
pub fn log_codes(b: &Battle) -> Vec<LogCode> {
    b.event_logs(None).iter().map(|l| l.code).collect()
}
