//! CPython `random.Random` (MT19937) の完全互換実装。
//!
//! jpoke は `random.Random(seed)` を使い、以下のメソッドを呼ぶ
//! (詳細は docs/PROGRESS.md の Phase 0 節):
//! `random()` / `randint()` / `choice()` / `shuffle()` / `sample()`。
//! いずれも CPython 3.11 の `Lib/random.py` / `Modules/_randommodule.c` と
//! 同一のアルゴリズム・消費順で実装し、同 seed で同じ系列を返す。

const N: usize = 624;
const M: usize = 397;
const MATRIX_A: u32 = 0x9908_b0df;
const UPPER_MASK: u32 = 0x8000_0000;
const LOWER_MASK: u32 = 0x7fff_ffff;

/// CPython `random.Random` 互換の乱数生成器。`Clone` で状態ごと複製できる
/// (`getstate()`/`setstate()` 相当)。
///
/// 性能 (探索の分岐ごとに reseed されるため): `init_genrand(19650218)` は定数表、twist は必要な語だけ
/// 前から順に行う (MT の twist は語 kk の新値が旧 mt[kk], mt[kk+1], mt[kk+397] か新 mt[kk-227] だけで
/// 決まるので、順に進めれば一括 twist と同値)。`state()` は残りを twist した完全な状態を返す。
#[derive(Clone)]
pub struct Random {
    mt: [u32; N],
    index: usize,
    /// 現世代で twist 済みの語数 (`index <= twisted`。`index == N` のときは `N` = 配列は一貫)。
    twisted: usize,
}

/// `init_genrand(19650218)` の結果 (`init_by_array` の初期表)。
const INIT_19650218: [u32; N] = {
    let mut mt = [0u32; N];
    mt[0] = 19_650_218;
    let mut i = 1;
    while i < N {
        let prev = mt[i - 1];
        mt[i] = 1_812_433_253u32
            .wrapping_mul(prev ^ (prev >> 30))
            .wrapping_add(i as u32);
        i += 1;
    }
    mt
};

/// 一度に twist する語数 (1 分岐で引く乱数は数語のことが多い)。
const TWIST_CHUNK: usize = 16;

#[inline(always)]
fn twist_word(mt: &mut [u32; N], kk: usize) {
    let y = (mt[kk] & UPPER_MASK) | (mt[if kk + 1 == N { 0 } else { kk + 1 }] & LOWER_MASK);
    let mag = if y & 1 != 0 { MATRIX_A } else { 0 };
    mt[kk] = mt[if kk + M >= N { kk + M - N } else { kk + M }] ^ (y >> 1) ^ mag;
}

impl std::fmt::Debug for Random {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Random")
            .field("index", &self.index)
            .finish()
    }
}

impl Random {
    /// `Random(seed)` (seed は非負整数) と同等。
    pub fn new(seed: u64) -> Self {
        Self::from_u128(seed as u128)
    }

    /// `Random(seed)` (seed は任意符号の整数) と同等。CPython は絶対値を使う。
    pub fn from_i128(seed: i128) -> Self {
        Self::from_u128(seed.unsigned_abs())
    }

    /// `Random(seed)` (seed は 128bit 以内の非負整数) と同等。
    pub fn from_u128(seed: u128) -> Self {
        // CPython: abs(seed) を 32bit 単位の little-endian 配列にして init_by_array。
        // 0 のときは長さ 1 の [0]。
        let mut key = [0u32; 4];
        let mut len = 0;
        let mut n = seed;
        loop {
            key[len] = n as u32;
            len += 1;
            n >>= 32;
            if n == 0 {
                break;
            }
        }
        Self::from_key(&key[..len])
    }

    /// 任意長の非負整数 (32bit 単位 little-endian、上位の 0 ワードは除いておくこと)
    /// で seed する。`key` が空なら 0 扱い。
    pub fn from_key(key: &[u32]) -> Self {
        let mut r = Random {
            mt: [0; N],
            index: N,
            twisted: N,
        };
        if key.is_empty() {
            r.init_by_array(&[0]);
        } else {
            r.init_by_array(key);
        }
        r
    }

    /// `Random::new(seeds[l] as u64)` を `L` 個まとめて (各 seed は 32bit = 鍵長 1)。
    /// `init_by_array` は語ごとに前の語へ依存する逐次計算 (乗算のレイテンシ律速) なので、独立な `L` 本を
    /// 交互に進めると命令レベル並列で 1 本あたりの時間が数分の 1 になる。探索の分岐 (子ごとに reseed) 用。
    pub fn new_many<const L: usize>(seeds: [u32; L]) -> [Box<Random>; L] {
        let mut rs: [Box<Random>; L] = std::array::from_fn(|_| {
            Box::new(Random {
                mt: INIT_19650218,
                index: N,
                twisted: N,
            })
        });
        let mut prev = [INIT_19650218[0]; L];
        // 1 本目のループ (鍵長 1: j は常に 0)。i = 1..N-1, 折り返して i = 1 の計 N 回。
        let mut i = 1usize;
        for _ in 0..N {
            for l in 0..L {
                let v = (rs[l].mt[i] ^ (prev[l] ^ (prev[l] >> 30)).wrapping_mul(1_664_525))
                    .wrapping_add(seeds[l]);
                rs[l].mt[i] = v;
                prev[l] = v;
            }
            i += 1;
            if i >= N {
                for (r, p) in rs.iter_mut().zip(prev) {
                    r.mt[0] = p;
                }
                i = 1;
            }
        }
        for _ in 0..N - 1 {
            for l in 0..L {
                let v = (rs[l].mt[i] ^ (prev[l] ^ (prev[l] >> 30)).wrapping_mul(1_566_083_941))
                    .wrapping_sub(i as u32);
                rs[l].mt[i] = v;
                prev[l] = v;
            }
            i += 1;
            if i >= N {
                for (r, p) in rs.iter_mut().zip(prev) {
                    r.mt[0] = p;
                }
                i = 1;
            }
        }
        for r in rs.iter_mut() {
            r.mt[0] = 0x8000_0000;
        }
        rs
    }

    /// `setstate((3, (*mt, index), None))` 相当。
    pub fn from_state(mt: [u32; N], index: usize) -> Self {
        assert!(index <= N, "index out of range");
        Random {
            mt,
            index,
            twisted: N,
        }
    }

    /// `getstate()[1]` 相当 (mt 配列と index)。twist 途中なら残りを twist した複製を返す。
    pub fn state(&self) -> ([u32; N], usize) {
        let mut mt = self.mt;
        for kk in self.twisted..N {
            twist_word(&mut mt, kk);
        }
        (mt, self.index)
    }

    fn init_by_array(&mut self, key: &[u32]) {
        // CPython `init_by_array` と同値。直前の語 `prev` をレジスタに保持して
        // ストア→ロードの依存 (mt[i-1] の再読込) を避ける (分岐ごとの reseed が探索のホットパス)。
        let mt = &mut self.mt;
        *mt = INIT_19650218;
        let key_length = key.len();
        let mut i = 1usize;
        let mut j = 0usize;
        let mut prev = mt[0];
        for _ in 0..N.max(key_length) {
            let v = (mt[i] ^ (prev ^ (prev >> 30)).wrapping_mul(1_664_525))
                .wrapping_add(key[j])
                .wrapping_add(j as u32);
            mt[i] = v;
            prev = v;
            i += 1;
            j += 1;
            if i >= N {
                mt[0] = v;
                i = 1;
            }
            if j >= key_length {
                j = 0;
            }
        }
        for _ in 0..N - 1 {
            let v =
                (mt[i] ^ (prev ^ (prev >> 30)).wrapping_mul(1_566_083_941)).wrapping_sub(i as u32);
            mt[i] = v;
            prev = v;
            i += 1;
            if i >= N {
                mt[0] = v;
                i = 1;
            }
        }
        mt[0] = 0x8000_0000;
        self.index = N;
        self.twisted = N;
    }

    /// 次の語 (`index`) が未 twist なら、そこから `TWIST_CHUNK` 語ぶん twist する (世代の切替を含む)。
    #[cold]
    fn twist_more(&mut self) {
        if self.index >= N {
            self.index = 0;
            self.twisted = 0;
        }
        let end = (self.index + TWIST_CHUNK).min(N);
        for kk in self.twisted..end {
            twist_word(&mut self.mt, kk);
        }
        self.twisted = end;
    }

    /// MT19937 の 32bit 出力 (`genrand_uint32`)。
    #[inline]
    pub fn genrand_u32(&mut self) -> u32 {
        if self.index >= self.twisted {
            self.twist_more();
        }
        let mut y = self.mt[self.index];
        self.index += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^= y >> 18;
        y
    }

    /// `random()`: [0, 1) の 53bit 精度浮動小数。
    #[inline]
    pub fn random(&mut self) -> f64 {
        let a = (self.genrand_u32() >> 5) as f64;
        let b = (self.genrand_u32() >> 6) as f64;
        (a * 67_108_864.0 + b) * (1.0 / 9_007_199_254_740_992.0)
    }

    /// `getrandbits(k)` (0 <= k <= 64)。
    pub fn getrandbits(&mut self, k: u32) -> u64 {
        assert!(k <= 64, "getrandbits: k > 64 は未対応");
        if k == 0 {
            return 0;
        }
        if k <= 32 {
            return (self.genrand_u32() >> (32 - k)) as u64;
        }
        // CPython: 下位ワードから順に埋める (little-endian)。最後のワードだけ上位を捨てる。
        let lo = self.genrand_u32() as u64;
        let rest = k - 32;
        let hi = (self.genrand_u32() >> (32 - rest)) as u64;
        lo | (hi << 32)
    }

    /// `_randbelow(n)` (`_randbelow_with_getrandbits`): [0, n) の一様整数。
    #[inline]
    pub fn randbelow(&mut self, n: u64) -> u64 {
        if n == 0 {
            return 0;
        }
        let k = 64 - n.leading_zeros(); // n.bit_length()
        let mut r = self.getrandbits(k);
        while r >= n {
            r = self.getrandbits(k);
        }
        r
    }

    /// `randrange(start, stop)` (step=1)。空範囲なら panic (Python は ValueError)。
    pub fn randrange(&mut self, start: i64, stop: i64) -> i64 {
        let width = stop - start;
        assert!(width > 0, "empty range for randrange({start}, {stop})");
        start + self.randbelow(width as u64) as i64
    }

    /// `randrange(start, stop, step)`。
    pub fn randrange_step(&mut self, start: i64, stop: i64, step: i64) -> i64 {
        assert!(step != 0, "zero step for randrange()");
        if step == 1 {
            return self.randrange(start, stop);
        }
        let width = stop - start;
        let n = if step > 0 {
            (width + step - 1).div_euclid(step)
        } else {
            (width + step + 1).div_euclid(step)
        };
        assert!(n > 0, "empty range for randrange()");
        start + step * self.randbelow(n as u64) as i64
    }

    /// `randint(a, b)`: [a, b] の一様整数。
    #[inline]
    pub fn randint(&mut self, a: i64, b: i64) -> i64 {
        self.randrange(a, b + 1)
    }

    /// `choice(seq)` が選ぶ添字。空なら panic (Python は IndexError)。
    #[inline]
    pub fn choice_index(&mut self, len: usize) -> usize {
        assert!(len > 0, "Cannot choose from an empty sequence");
        self.randbelow(len as u64) as usize
    }

    /// `choice(seq)`。
    #[inline]
    pub fn choice<'a, T>(&mut self, seq: &'a [T]) -> &'a T {
        &seq[self.choice_index(seq.len())]
    }

    /// `shuffle(x)` (in-place)。
    pub fn shuffle<T>(&mut self, x: &mut [T]) {
        for i in (1..x.len()).rev() {
            let j = self.randbelow((i + 1) as u64) as usize;
            x.swap(i, j);
        }
    }

    /// `sample(population, k)` (counts 引数なし)。
    pub fn sample<T: Clone>(&mut self, population: &[T], k: usize) -> Vec<T> {
        self.sample_indices(population.len(), k)
            .into_iter()
            .map(|i| population[i].clone())
            .collect()
    }

    /// `sample(range(n), k)`。jpoke の選出 (`decision_random.sample(range(len(team)), n)`) 用。
    pub fn sample_indices(&mut self, n: usize, k: usize) -> Vec<usize> {
        assert!(k <= n, "Sample larger than population or is negative");
        let mut result = Vec::with_capacity(k);
        let mut setsize = 21usize;
        if k > 5 {
            // CPython: setsize += 4 ** _ceil(_log(k * 3, 4))
            let e = ((k * 3) as f64).ln() / 4f64.ln();
            setsize += 4usize.pow(e.ceil() as u32);
        }
        if n <= setsize {
            let mut pool: Vec<usize> = (0..n).collect();
            for i in 0..k {
                let j = self.randbelow((n - i) as u64) as usize;
                result.push(pool[j]);
                pool[j] = pool[n - i - 1];
            }
        } else {
            let mut selected = std::collections::HashSet::with_capacity(k);
            for _ in 0..k {
                let mut j = self.randbelow(n as u64) as usize;
                while selected.contains(&j) {
                    j = self.randbelow(n as u64) as usize;
                }
                selected.insert(j);
                result.push(j);
            }
        }
        result
    }

    /// `uniform(a, b)`。
    #[inline]
    pub fn uniform(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.random()
    }
}

#[cfg(test)]
mod tests {
    //! 期待値は CPython 3.11 (jpoke/.venv) で生成したもの。
    use super::*;

    #[test]
    fn genrand_seed0() {
        // random.Random(0).getrandbits(32) x5
        let mut r = Random::new(0);
        let got: Vec<u32> = (0..5).map(|_| r.genrand_u32()).collect();
        assert_eq!(got, GOLD_GENRAND_SEED0);
    }

    #[test]
    fn random_float_bits() {
        // random.Random(12345).random() x5 (ビット完全一致)
        let mut r = Random::new(12345);
        for &bits in GOLD_RANDOM_12345 {
            assert_eq!(r.random().to_bits(), bits);
        }
    }

    #[test]
    fn seed_variants() {
        // 大きい int / 負の int / 0 の seed
        for &(seed, first) in GOLD_SEED_VARIANTS {
            let mut r = Random::from_i128(seed);
            assert_eq!(r.genrand_u32(), first, "seed={seed}");
        }
    }

    #[test]
    fn getrandbits_various() {
        let mut r = Random::new(42);
        for &(k, v) in GOLD_GETRANDBITS_42 {
            assert_eq!(r.getrandbits(k), v, "k={k}");
        }
    }

    #[test]
    fn randint_randrange_choice() {
        // Random(7): randint(2,5) x5, randint(0,1) x3, randrange(10,20,3) x3, choice(range(6)) x3
        let mut r = Random::new(7);
        let mut got = Vec::new();
        for _ in 0..5 {
            got.push(r.randint(2, 5));
        }
        for _ in 0..3 {
            got.push(r.randint(0, 1));
        }
        for _ in 0..3 {
            got.push(r.randrange_step(10, 20, 3));
        }
        for _ in 0..3 {
            got.push(r.choice_index(6) as i64);
        }
        assert_eq!(got, GOLD_INTS_7);
    }

    #[test]
    fn shuffle_and_sample() {
        // Random(99): shuffle(list(range(10))), sample(range(6), 3), sample(range(100), 8)
        let mut r = Random::new(99);
        let mut v: Vec<usize> = (0..10).collect();
        r.shuffle(&mut v);
        assert_eq!(v, GOLD_SHUFFLE_99);
        assert_eq!(r.sample_indices(6, 3), GOLD_SAMPLE6_99);
        assert_eq!(r.sample_indices(100, 8), GOLD_SAMPLE100_99);
    }

    #[test]
    fn uniform_bits() {
        let mut r = Random::new(5);
        assert_eq!(r.uniform(0.85, 1.0).to_bits(), GOLD_UNIFORM_5);
    }

    #[test]
    fn clone_preserves_state() {
        let mut a = Random::new(1);
        for _ in 0..700 {
            a.genrand_u32();
        }
        let mut b = a.clone();
        assert_eq!(a.random().to_bits(), b.random().to_bits());
        let (mt, idx) = a.state();
        let mut c = Random::from_state(mt, idx);
        assert_eq!(a.genrand_u32(), c.genrand_u32());
    }

    /// 遅延 twist = 一括 twist の素朴な MT (出力・state() が全区間で一致、世代の境界を含む)。
    #[test]
    fn lazy_twist_matches_naive() {
        struct Naive {
            mt: [u32; N],
            index: usize,
        }
        impl Naive {
            fn next(&mut self) -> u32 {
                if self.index >= N {
                    for kk in 0..N {
                        let y = (self.mt[kk] & UPPER_MASK) | (self.mt[(kk + 1) % N] & LOWER_MASK);
                        let mag = if y & 1 != 0 { MATRIX_A } else { 0 };
                        self.mt[kk] = self.mt[(kk + M) % N] ^ (y >> 1) ^ mag;
                    }
                    self.index = 0;
                }
                let mut y = self.mt[self.index];
                self.index += 1;
                y ^= y >> 11;
                y ^= (y << 7) & 0x9d2c_5680;
                y ^= (y << 15) & 0xefc6_0000;
                y ^ (y >> 18)
            }
        }
        for seed in [0u64, 5, 0xdead_beef] {
            let mut r = Random::new(seed);
            let (mt, index) = r.state();
            let mut n = Naive { mt, index };
            for i in 0..2000 {
                assert_eq!(r.genrand_u32(), n.next(), "seed={seed} i={i}");
                if i % 97 == 0 || (620..630).contains(&i) {
                    assert_eq!(r.state(), (n.mt, n.index), "state seed={seed} i={i}");
                    let (mt, idx) = r.state();
                    let mut c = Random::from_state(mt, idx);
                    let mut d = r.clone();
                    assert_eq!(c.genrand_u32(), d.genrand_u32());
                }
            }
        }
    }

    #[test]
    fn new_many_matches_new() {
        let seeds = [0u32, 1, 0xffff_ffff, 123_456_789];
        let rs = Random::new_many(seeds);
        for (mut r, s) in rs.into_iter().zip(seeds) {
            let mut e = Random::new(s as u64);
            assert_eq!(r.state(), e.state());
            for _ in 0..700 {
                assert_eq!(r.genrand_u32(), e.genrand_u32());
            }
        }
    }

    include!("rng_golden.rs");
}
