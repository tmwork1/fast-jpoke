//! CPython 3.11 (64bit) の `hash()` のうち、jpoke が使う int / int タプル部分の再現。
//!
//! jpoke の `Battle._init_clone_runtime(reseed=True)` は
//! `hash((seed, _reseed_count)) & 0xFFFFFFFF` で派生 seed を作る。
//! int の hash は PYTHONHASHSEED に依存しないため、プロセスを跨いで再現できる。

/// `sys.hash_info.modulus` (2^61 - 1)。
const MODULUS: u128 = (1u128 << 61) - 1;

const XXPRIME_1: u64 = 11_400_714_785_074_694_791;
const XXPRIME_2: u64 = 14_029_467_366_897_019_727;
const XXPRIME_5: u64 = 2_870_177_450_012_600_261;

/// int の `hash()`。
pub fn hash_int(x: i128) -> i64 {
    let m = (x.unsigned_abs() % MODULUS) as i64;
    let h = if x < 0 { -m } else { m };
    if h == -1 {
        -2
    } else {
        h
    }
}

/// 要素 hash 列から tuple の `hash()` を計算する (CPython 3.8+ の xxHash ベース tuplehash)。
pub fn hash_tuple_of_hashes(hashes: &[i64]) -> i64 {
    let mut acc = XXPRIME_5;
    for &lane in hashes {
        acc = acc.wrapping_add((lane as u64).wrapping_mul(XXPRIME_2));
        acc = acc.rotate_left(31);
        acc = acc.wrapping_mul(XXPRIME_1);
    }
    acc = acc.wrapping_add((hashes.len() as u64) ^ (XXPRIME_5 ^ 3_527_539));
    if acc == u64::MAX {
        return 1_546_275_796;
    }
    acc as i64
}

/// int のみからなる tuple の `hash()`。
pub fn hash_int_tuple(items: &[i128]) -> i64 {
    let hs: Vec<i64> = items.iter().map(|&x| hash_int(x)).collect();
    hash_tuple_of_hashes(&hs)
}

/// jpoke の reseed 派生 seed: `hash((seed, reseed_count)) & 0xFFFFFFFF`。
#[inline]
pub fn reseed(seed: u32, reseed_count: u32) -> u32 {
    let h = hash_tuple_of_hashes(&[hash_int(seed as i128), hash_int(reseed_count as i128)]);
    (h as u64 & 0xFFFF_FFFF) as u32
}

/// jpoke の `decision_random` 用 seed: `(seed + 0x9E3779B9) & 0xFFFFFFFF`。
#[inline]
pub fn decision_seed(seed: u32) -> u32 {
    seed.wrapping_add(0x9E37_79B9)
}

#[cfg(test)]
mod tests {
    //! 期待値は CPython 3.11 (64bit) で生成したもの。
    use super::*;

    #[test]
    fn int_hash() {
        for &(x, h) in GOLD_INT_HASH {
            assert_eq!(hash_int(x), h, "x={x}");
        }
    }

    #[test]
    fn pair_hash() {
        for &(a, b, h) in GOLD_PAIR_HASH {
            assert_eq!(hash_int_tuple(&[a, b]), h, "({a}, {b})");
        }
    }

    #[test]
    fn tuple_hash() {
        for &(t, h) in GOLD_TUPLE_HASH {
            assert_eq!(hash_int_tuple(t), h, "{t:?}");
        }
    }

    #[test]
    fn jpoke_reseed() {
        for &(s, n, v) in GOLD_RESEED {
            assert_eq!(reseed(s, n), v, "seed={s} n={n}");
        }
        assert_eq!(decision_seed(0xFFFF_FFFF), 0x9E37_79B8);
    }

    include!("pyhash_golden.rs");
}
