//! 差分テスト用の正規化状態ダンプと RNG 指紋 (DESIGN §5)。所有: P2-F。
//!
//! 形式は `tests/diff/normalize.py` の Snapshot と同一 (キー順も同じ)。比較は Python 側で行う。

use fj_data::{GlobalField, SideField, Weather};

use super::json::{obj, J};
use crate::rng::Random;
use crate::state::{Battle, ExclusiveField, LazyRandom, Pokemon, StackField, Stat};

/// CRC-32 (IEEE, zlib.crc32 互換)。
pub fn crc32(data: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                (c >> 1) ^ 0xEDB8_8320
            } else {
                c >> 1
            };
        }
    }
    !c
}

/// `Random` の状態ハッシュ: `zlib.crc32(struct.pack("<624I", *mt))`。
pub fn mt_crc32(r: &Random) -> u32 {
    let (mt, _) = r.state();
    let mut bytes = Vec::with_capacity(mt.len() * 4);
    for w in mt.iter() {
        bytes.extend_from_slice(&w.to_le_bytes());
    }
    crc32(&bytes)
}

/// RNG 指紋。`draws` は生成以降に消費した 32bit 語数 (random()=2, getrandbits(k≤32)=1)。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RngFingerprint {
    /// 追跡上限を超えて同定できなければ -1。
    pub draws: i64,
    pub index: usize,
    pub crc32: u32,
}

impl RngFingerprint {
    pub fn to_j(&self) -> J {
        obj([
            ("draws", J::Int(self.draws)),
            ("index", J::Int(self.index as i64)),
            ("crc32", J::Int(self.crc32 as i64)),
        ])
    }
}

/// 消費語数を数えるための影 RNG。前回の状態から 1 語ずつ進めて現状態と一致するまで数える
/// (Rust 側 `Random` に計数器を持たせずに済む。jpoke 側は `jpoke_hooks.RecordingRandom` が直接数える)。
#[derive(Clone, Debug)]
pub struct RngTracker {
    shadow: Random,
    draws: i64,
    /// 1 回の update で探す上限語数。
    pub max_step: u64,
}

fn materialize(r: &LazyRandom) -> Random {
    match r {
        LazyRandom::Seeded(s) => Random::new(*s as u64),
        LazyRandom::Live(b) => (**b).clone(),
    }
}

impl RngTracker {
    /// `seed` で生成直後の RNG を起点にする。
    pub fn new(seed: u32) -> Self {
        RngTracker {
            shadow: Random::new(seed as u64),
            draws: 0,
            max_step: 1_000_000,
        }
    }

    /// 現在の RNG と比べて指紋を返す。
    pub fn update(&mut self, cur: &LazyRandom) -> RngFingerprint {
        let cur = materialize(cur);
        let target = cur.state();
        if self.draws >= 0 {
            let mut n = 0u64;
            while self.shadow.state() != target {
                if n >= self.max_step {
                    self.draws = -1;
                    break;
                }
                self.shadow.genrand_u32();
                n += 1;
            }
            if self.draws >= 0 {
                self.draws += n as i64;
            }
        }
        RngFingerprint {
            draws: self.draws,
            index: target.1,
            crc32: mt_crc32(&cur),
        }
    }
}

fn opt_i(v: Option<impl Into<i64>>) -> J {
    v.map(|x| J::Int(x.into())).into()
}

fn mon_state(m: &Pokemon) -> J {
    let ail = m.ailment.name();
    let ailment = if ail != fj_data::Ailment::None {
        J::Arr(vec![
            ail.name().into(),
            opt_i(m.ailment.count),
            J::Int(m.ailment.elapsed_turns as i64),
        ])
    } else {
        J::Null
    };
    let ranks = J::Obj(
        Stat::ALL
            .iter()
            .zip(m.boosts.iter())
            .filter(|(_, v)| **v != 0)
            .map(|(s, v)| (s.name().to_string(), J::Int(*v as i64)))
            .collect(),
    );
    let mut vols: Vec<(String, J)> = m
        .volatiles
        .iter()
        .map(|v| (v.id.name().to_string(), opt_i(v.count)))
        .collect();
    vols.sort_by(|a, b| a.0.cmp(&b.0));
    let moves = J::Arr(
        m.moves
            .iter()
            .map(|s| J::Arr(vec![s.id.name().into(), J::Int(s.pp as i64)]))
            .collect(),
    );
    obj([
        ("species", m.name().name().into()),
        ("hp", J::Int(m.hp as i64)),
        ("max_hp", J::Int(m.max_hp() as i64)),
        ("ailment", ailment),
        ("ranks", ranks),
        ("volatiles", J::Obj(vols)),
        ("ability", m.ability.name().name().into()),
        ("item", m.item.name().name().into()),
        ("tera", m.is_terastallized.into()),
        (
            "types",
            J::Arr(m.types().iter().map(|t| J::from(t.name())).collect()),
        ),
        (
            "ability_activated",
            m.ability.activated_since_switch_in.into(),
        ),
        ("ability_count", J::Int(m.ability.count as i64)),
        ("times_hit", J::Int(m.mem_switch.times_hit as i64)),
        (
            "last_move",
            m.last_move_name().map(|n| J::from(n.name())).into(),
        ),
        ("failed_or_immobile", m.mem_switch.failed_or_immobile.into()),
        ("moves", moves),
    ])
}

fn stack_fields<const N: usize>(f: &StackField<N>, name: impl Fn(usize) -> &'static str) -> J {
    J::Obj(
        f.slots
            .iter()
            .enumerate()
            .filter(|(_, s)| s.is_active())
            .map(|(i, s)| (name(i).to_string(), J::Int(s.count as i64)))
            .collect(),
    )
}

fn exclusive<Id: Copy + PartialEq, const N: usize>(
    f: &ExclusiveField<Id, N>,
    none: Id,
    idx: impl Fn(Id) -> usize,
    name: impl Fn(Id) -> &'static str,
) -> J {
    if f.current == none {
        return J::Null;
    }
    let s = &f.slots[idx(f.current)];
    if s.is_active() {
        J::Arr(vec![name(f.current).into(), J::Int(s.count as i64)])
    } else {
        J::Null
    }
}

impl Battle {
    /// 正規化状態 (`tests/diff/normalize.py` Snapshot)。`log_start` 以降の全文ログ行と RNG 指紋を含める。
    pub fn diff_snapshot(&self, log_start: usize, rng: Option<RngFingerprint>) -> J {
        let sides = J::Arr(
            (0..2)
                .map(|i| {
                    let st = &self.states[i];
                    obj([
                        ("active", opt_i(st.active)),
                        (
                            "fields",
                            stack_fields(&self.sides[i], |k| {
                                SideField::from_index(k).map_or("?", |f| f.name())
                            }),
                        ),
                        ("team", J::Arr(st.team.iter().map(mon_state).collect())),
                    ])
                })
                .collect(),
        );
        let field = obj([
            (
                "weather",
                exclusive(&self.weather, Weather::None, |w| w as usize, |w| w.name()),
            ),
            (
                "terrain",
                exclusive(
                    &self.terrain,
                    fj_data::Terrain::None,
                    |t| t as usize,
                    |t| t.name(),
                ),
            ),
            (
                "global",
                stack_fields(&self.global, |k| {
                    GlobalField::from_index(k).map_or("?", |f| f.name())
                }),
            ),
        ]);
        let logs = J::Arr(
            self.log
                .entries()
                .iter()
                .skip(log_start)
                .map(|e| J::Str(e.diff_line()))
                .collect(),
        );
        let mut kv = vec![
            ("turn".to_string(), J::Int(self.turn as i64)),
            ("winner".to_string(), opt_i(self.winner)),
            ("sides".to_string(), sides),
            ("field".to_string(), field),
            ("logs".to_string(), logs),
        ];
        if let Some(fp) = rng {
            kv.push(("rng".to_string(), fp.to_j()));
        }
        J::Obj(kv)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_matches_zlib() {
        // python: zlib.crc32(b"123456789") == 0xCBF43926
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn tracker_counts_words() {
        let mut t = RngTracker::new(7);
        let mut lr = LazyRandom::Seeded(7);
        assert_eq!(t.update(&lr).draws, 0);
        lr.get().random(); // 2 語
        lr.get().randint(1, 6); // getrandbits(3) = 1 語
        let fp = t.update(&lr);
        assert_eq!(fp.draws, 3);
        assert_eq!(fp.index, 3);
        assert_eq!(fp.crc32, mt_crc32(lr.get()));
        lr.get().random();
        assert_eq!(t.update(&lr).draws, 5);
        // 同定不能 (別系列) → -1 を保持
        let mut t2 = RngTracker::new(8);
        t2.max_step = 10;
        assert_eq!(t2.update(&lr).draws, -1);
        assert_eq!(t2.update(&lr).draws, -1);
    }
}
