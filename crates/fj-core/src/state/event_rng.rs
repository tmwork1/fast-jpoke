//! 探索専用: 行動判定・特性・持続ターンなどの抽選 1 回分の決め方 (jpoke に無い)。
//!
//! 既定は jpoke と同じく `Battle::rng` から順に引く。探索はこれを 2 つの独立した設定で変えられる。
//! - `EventKey` (`Battle::branch_common`): 乱数の列でなく、(seed, 出来事の種類, 個体, 何回目か) から値を決める。同じ局面の
//!   子どうしで、同じ出来事が同じ結果になる (途中で引いた乱数の数が手ごとに違っても、ずれない)。
//! - `BattleOption::likely_events`: 抽選せず、最も起こりやすい結果にする。

use super::{Battle, MonRef};
use crate::pyhash::{decision_seed, reseed};
use crate::LazyRandom;

/// 抽選する出来事の種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Event {
    Thaw,
    Paralysis,
    Confusion,
    Attract,
    SleepTurns,
    ConfusionTurns,
    BindTurns,
    RampageTurns,
    HitCount,
    /// 接触などで発動する特性。
    AbilityTrigger,
    /// 確率で発動する持ち物。
    ItemTrigger,
    /// 行動順を早める特性・持ち物。
    QuickAction,
    MovePower,
    SpeedTie,
    ActionTie,
    ForcedSwitch,
    /// 能力・技・タイプを一様に選ぶもの。
    Pick,
}

const N_EVENTS: usize = Event::Pick as usize + 1;

/// 出来事ごとの乱数の鍵。
#[derive(Clone, Debug, PartialEq)]
pub struct EventKey {
    seed: u32,
    /// (席, 種類) ごとに引いた回数。
    n: [[u8; N_EVENTS]; 2],
}

impl EventKey {
    pub fn new(seed: u32) -> EventKey {
        EventKey {
            seed,
            n: [[0; N_EVENTS]; 2],
        }
    }
    /// [0, 1) の値 (splitmix64 の仕上げ)。
    fn unit(&mut self, e: Event, m: MonRef) -> f64 {
        let n = &mut self.n[m.seat() as usize][e as usize];
        let key = (self.seed as u64) << 32 | (e as u64) << 16 | (m.0 as u64) << 8 | *n as u64;
        *n = n.wrapping_add(1);
        let mut z = key.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
}

impl Battle {
    /// 共通乱数の子: `branch` と同じだが、子の乱数は親の seed とターンだけで決まり (`reseed_count` によらず、進めもしない)、
    /// 出来事は `EventKey` で決まる。同じ親から何回作っても同じ子になる。
    pub fn branch_common(&self) -> Battle {
        let mut new = self.branch_nth(0);
        new.seed = self.common_child_seed();
        new.reseed_count = 0;
        new.rng = LazyRandom::Seeded(new.seed);
        new.decision_rng = LazyRandom::Seeded(decision_seed(new.seed));
        new.event_key = Some(EventKey::new(new.seed));
        new
    }
    /// `branch_common` の子の seed (分岐の番号とは重ならない大きい番号を使う)。
    #[inline]
    pub fn common_child_seed(&self) -> u32 {
        reseed(self.seed, 1 << 31 | (self.turn as u32 & 0x7FFF_FFFF))
    }

    /// 確率 `p` の出来事が起きるか。[R] 既定は `random() < p`。`likely_events` なら `p > 0.5`。
    pub fn event_chance(&mut self, e: Event, m: MonRef, p: f64) -> bool {
        if self.opt.likely_events {
            return p > 0.5;
        }
        self.event_unit(e, m) < p
    }
    /// [0, 1) の一様乱数。[R] 既定は `random()`。結果の表を引く用 (`likely_events` は呼び出し側で見る)。
    pub fn event_unit(&mut self, e: Event, m: MonRef) -> f64 {
        match self.event_key.as_mut() {
            Some(k) => k.unit(e, m),
            None => self.rng().random(),
        }
    }
    /// `a..=b` の一様な整数。[R] 既定は `randint(a, b)`。`likely_events` なら中央の値 (偶数個なら小さい方)。
    pub fn event_int(&mut self, e: Event, m: MonRef, a: i64, b: i64) -> i64 {
        if self.opt.likely_events {
            return (a + b).div_euclid(2);
        }
        match self.event_key.as_mut() {
            Some(k) => a + (k.unit(e, m) * (b - a + 1) as f64) as i64,
            None => self.rng().randint(a, b),
        }
    }
    /// `0..n` の一様な添字。[R] 既定は `choice_index(n)`。起こりやすさに差が無いので `likely_events` でも抽選する。
    pub fn event_pick(&mut self, e: Event, m: MonRef, n: usize) -> usize {
        match self.event_key.as_mut() {
            Some(k) if n > 0 => (k.unit(e, m) * n as f64) as usize,
            _ => self.rng().choice_index(n),
        }
    }
    /// 同速の並べ替え。[R] 既定は `shuffle`。`likely_events` でも抽選する (五分五分)。
    pub fn event_shuffle(&mut self, e: Event, x: &mut [MonRef]) {
        if x.len() < 2 {
            return;
        }
        match self.event_key.as_mut() {
            Some(k) => {
                // 並びの初期順によらない結果にする
                x.sort_unstable_by_key(|m| m.0);
                if k.unit(e, MonRef::new(0, 0)) < 0.5 {
                    x.reverse();
                }
            }
            None => self.rng().shuffle(x),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;
    use fj_data::Species;

    fn battle() -> Battle {
        battle1(Species::Pikachu, Species::Magikarp)
    }

    /// 既定は `rng` を jpoke と同じだけ引く。
    #[test]
    fn default_draws_from_rng() {
        let (mut b, mut r) = (battle(), battle());
        let m = MonRef::new(0, 0);
        assert_eq!(
            b.event_chance(Event::Thaw, m, 0.25),
            r.rng().random() < 0.25
        );
        assert_eq!(
            b.event_int(Event::BindTurns, m, 4, 5),
            r.rng().randint(4, 5)
        );
        assert_eq!(b.event_pick(Event::Pick, m, 3), r.rng().choice_index(3));
        let (mut x, mut y) = ([m, MonRef::new(1, 0)], [m, MonRef::new(1, 0)]);
        b.event_shuffle(Event::SpeedTie, &mut x);
        r.rng().shuffle(&mut y);
        assert_eq!(x, y);
        assert_eq!(b.rng().random(), r.rng().random());
    }

    /// 共通乱数の子は、先に引いた乱数・別の出来事の数によらず、同じ出来事が同じ値になる。回数・個体・親の seed では変わる。
    #[test]
    fn common_children_agree_on_events() {
        let b = battle();
        let (mut x, mut y) = (b.branch_common(), b.branch_common());
        assert_eq!(x.seed, y.seed);
        let (m, f) = (MonRef::new(0, 0), MonRef::new(1, 0));
        y.rng().random();
        y.event_unit(Event::Paralysis, m);
        y.event_unit(Event::Thaw, f);
        let first = x.event_unit(Event::Thaw, m);
        assert_eq!(first, y.event_unit(Event::Thaw, m));
        assert_ne!(first, x.event_unit(Event::Thaw, m));
        let mut other = battle();
        other.seed = b.seed + 1;
        assert_ne!(first, other.branch_common().event_unit(Event::Thaw, m));
        // 確率どおりに起きる
        let n = (0..4000)
            .filter(|&s| EventKey::new(s).unit(Event::Thaw, f) < 0.25)
            .count();
        assert!((900..1100).contains(&n), "{n}");
    }

    #[test]
    fn likely_events_take_the_mode() {
        let mut b = battle();
        b.opt.likely_events = true;
        let m = MonRef::new(0, 0);
        assert!(!b.event_chance(Event::Thaw, m, 0.25));
        assert!(!b.event_chance(Event::Attract, m, 0.5));
        assert!(b.event_chance(Event::AbilityTrigger, m, 1.0));
        assert_eq!(b.event_int(Event::ConfusionTurns, m, 2, 5), 3);
        let mut r = battle();
        assert_eq!(b.rng().random(), r.rng().random(), "乱数は引かない");
    }
}
