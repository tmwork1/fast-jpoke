//! 盤面の鍵 (探索専用): この後の進み方と評価が同じになる盤面どうしを見分ける 128 bit の値。

use std::hash::{Hash, Hasher};

use super::effects::{VolatileInit, VolatileState};
use super::memory::SwitchMem;
use super::{Battle, SwitchPolicy};
use crate::event::registry::Registry;

/// 攻撃を受けた回数は、ここから先は威力が変わらない (50 + 50 × 回数、上限 350)。
const TIMES_HIT_MAX: u8 = 6;

/// 128 bit のハッシュ。小さい値を詰めて 64 bit ずつ、独立な 2 本に混ぜる。
struct KeyHasher {
    a: u64,
    b: u64,
    buf: u64,
    bits: u32,
}

#[inline(always)]
fn mix(x: u64, k: u64) -> u64 {
    let m = (x as u128) * (k as u128);
    (m as u64) ^ (m >> 64) as u64
}

impl KeyHasher {
    fn new() -> KeyHasher {
        KeyHasher {
            a: 0x243F_6A88_85A3_08D3,
            b: 0x1319_8A2E_0370_7344,
            buf: 0,
            bits: 0,
        }
    }
    #[inline(always)]
    fn word(&mut self, x: u64) {
        self.a = mix(self.a ^ x, 0x9E37_79B9_7F4A_7C15).wrapping_add(x);
        self.b = mix(self.b.rotate_left(23) ^ x, 0xD6E8_FEB8_6659_FD93).wrapping_add(self.a);
    }
    #[inline(always)]
    fn put(&mut self, x: u64, bits: u32) {
        if self.bits + bits > 64 {
            let w = self.buf;
            self.word(w);
            self.buf = 0;
            self.bits = 0;
        }
        self.buf |= x << self.bits;
        self.bits += bits;
    }
    fn finish128(mut self) -> u128 {
        let (w, n) = (self.buf, self.bits as u64);
        self.word(w);
        self.word(n);
        self.word(0);
        (self.a as u128) << 64 | self.b as u128
    }
}

impl Hasher for KeyHasher {
    fn finish(&self) -> u64 {
        self.a ^ self.b
    }
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for &x in bytes {
            self.put(x as u64, 8);
        }
    }
    #[inline]
    fn write_u8(&mut self, x: u8) {
        self.put(x as u64, 8);
    }
    #[inline]
    fn write_u16(&mut self, x: u16) {
        self.put(x as u64, 16);
    }
    #[inline]
    fn write_u32(&mut self, x: u32) {
        self.put(x as u64, 32);
    }
    #[inline]
    fn write_u64(&mut self, x: u64) {
        self.put(x >> 32, 32);
        self.put(x & 0xFFFF_FFFF, 32);
    }
    /// 長さ (盤面の列は短い)。
    #[inline]
    fn write_usize(&mut self, x: usize) {
        self.put(x as u64 & 0xFFFF, 16);
    }
    /// 列挙型の判別子。
    #[inline]
    fn write_isize(&mut self, x: isize) {
        self.put(x as u64 & 0xFFFF, 16);
    }
}

impl Hash for VolatileState {
    fn hash<H: Hasher>(&self, h: &mut H) {
        let VolatileState {
            id,
            revealed,
            disabled,
            count,
            move_name,
            hp,
            bind_damage_ratio,
            missed_boosts,
        } = self;
        (id, revealed, disabled, count, move_name, hp).hash(h);
        missed_boosts.hash(h);
        bind_damage_ratio.to_bits().hash(h);
    }
}

impl Hash for VolatileInit {
    fn hash<H: Hasher>(&self, h: &mut H) {
        let VolatileInit {
            count,
            source,
            move_name,
            hp,
            bind_damage_ratio,
        } = self;
        (count, source, move_name, hp).hash(h);
        bind_damage_ratio.to_bits().hash(h);
    }
}

impl Hash for SwitchMem {
    fn hash<H: Hasher>(&self, h: &mut H) {
        let SwitchMem {
            failed_or_immobile,
            acted,
            pp_consumed_moves,
            ability_override_type,
            volatile_override_type,
            move_override_types,
            added_types,
            removed_types,
            transform_types,
            transform_weight,
            pre_transform_moves,
            pre_transform_gender,
            paradox_boost_stat,
            paradox_boost_source,
            times_hit,
        } = self;
        (failed_or_immobile, acted, pp_consumed_moves).hash(h);
        (ability_override_type, volatile_override_type).hash(h);
        (move_override_types, added_types, removed_types).hash(h);
        transform_types.hash(h);
        transform_weight.map(f64::to_bits).hash(h);
        (pre_transform_moves, pre_transform_gender).hash(h);
        (paradox_boost_stat, paradox_boost_source).hash(h);
        times_hit.min(&TIMES_HIT_MAX).hash(h);
    }
}

impl Hash for SwitchPolicy {
    /// 種類だけ (外部方策の中身は区別しない)。
    fn hash<H: Hasher>(&self, h: &mut H) {
        std::mem::discriminant(self).hash(h);
        if let SwitchPolicy::Scripted(c) = self {
            c.hash(h);
        }
    }
}

impl Battle {
    /// 共通乱数の探索 (`branch_common`) で使う盤面の鍵。鍵が同じなら、同じ手の列に対する子孫と評価が同じになる
    /// (子の乱数は親の seed とターンだけで決まるため)。
    ///
    /// 入れないもの: 乱数の状態と `reseed_count` (子に引き継がれない)、ログ、`unsupported`、設定 (`opt`・`test`・推定値。
    /// 1 回の探索の中では変わらない)。外部方策は有無だけを見るので、方策や設定の違う探索をまたいで使わないこと。
    pub fn common_key(&self) -> u128 {
        let Battle {
            seed,
            reseed_count: _,
            rng: _,
            decision_rng: _,
            turn,
            phase,
            winner,
            n_selected,
            states,
            weather,
            terrain,
            global,
            sides,
            reg:
                Registry {
                    entries,
                    ev_count: _, // entries から決まる
                },
            opt: _,
            test: _,
            policies,
            obs_stub,
            obs_estimates: _,
            late_field_activation,
            last_used_move,
            round_used_turn,
            echoed_voice_power,
            echoed_voice_last_turn,
            fusion_bolt_used_turn,
            fusion_flare_used_turn,
            tc,
            mx,
            dmg,
            switching_out,
            computing_speed,
            suppress_berry_consumed,
            observer,
            from_observation,
            use_command_snapshot,
            log: _,
            unsupported: _,
            chance: _,
            event_key: _,
        } = self;
        let mut h = KeyHasher::new();
        (seed, turn, phase, winner, n_selected).hash(&mut h);
        states.hash(&mut h);
        (weather, terrain, global, sides).hash(&mut h);
        entries.hash(&mut h);
        (policies, obs_stub, late_field_activation, last_used_move).hash(&mut h);
        (round_used_turn, echoed_voice_power, echoed_voice_last_turn).hash(&mut h);
        (fusion_bolt_used_turn, fusion_flare_used_turn).hash(&mut h);
        (tc, mx, dmg).hash(&mut h);
        (switching_out, computing_speed, suppress_berry_consumed).hash(&mut h);
        (observer, from_observation, use_command_snapshot).hash(&mut h);
        h.finish128()
    }
}

#[cfg(test)]
mod tests {
    use crate::handlers::test_util::battle1;
    use fj_data::Species;

    /// たくわえる で上がらなかった回数が違えば、解けたときの戻り方が違うので別の鍵。
    #[test]
    fn volatile_missed_boosts_are_in_the_key() {
        use super::*;
        let key = |missed| {
            let mut v = VolatileState::new(fj_data::Volatile::Stockpile, &VolatileInit::default());
            v.missed_boosts = missed;
            let mut h = KeyHasher::new();
            v.hash(&mut h);
            h.finish128()
        };
        assert_eq!(key([0, 1]), key([0, 1]));
        assert!(key([0, 0]) != key([0, 1]) && key([0, 1]) != key([1, 0]));
    }

    /// 同じ盤面は同じ鍵。乱数の状態では変わらず、HP・seed・ターン・技の PP では変わる。
    #[test]
    fn key_tells_states_apart() {
        let b = battle1(Species::Pikachu, Species::Magikarp);
        let k = b.common_key();
        let mut c = b.clone();
        c.rng().random();
        c.reseed_count += 3;
        assert_eq!(k, c.common_key());
        let mut keys = vec![k];
        for f in [
            |b: &mut crate::Battle| b.states[1].team[0].hp -= 1,
            |b: &mut crate::Battle| b.seed += 1,
            |b: &mut crate::Battle| b.turn += 1,
            |b: &mut crate::Battle| b.states[0].team[0].moves[0].pp -= 1,
            |b: &mut crate::Battle| b.states[0].team[0].boosts[1] = 1,
            |b: &mut crate::Battle| b.states[0].team[0].boosts[2] = 1,
            |b: &mut crate::Battle| b.states[0].total_fainted_count += 1,
            |b: &mut crate::Battle| b.states[0].team[0].ability.count += 1,
            |b: &mut crate::Battle| b.states[0].team[0].mem_switch.times_hit += 1,
        ] {
            let mut c = b.clone();
            f(&mut c);
            keys.push(c.common_key());
        }
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), 10);
    }
}
