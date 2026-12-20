//! 分布の出現頻度 (Python int 相当の任意精度非負整数)。
//!
//! 頻度は 1 ヒットごとに乱数 16 通りを掛け合わせるため 16^ヒット数 まで増える
//! (連続技 × 複数回攻撃で u128 を超えうる)。jpoke は Python int なので、ここでも桁あふれさせない。
//! 通常は `Small(u128)` の高速路のみを通り、あふれたら limb 列 (`Big`) に昇格する。

use std::cmp::Ordering;
use std::fmt;

/// 非負整数。`Big` は u128 を超える値のみ (little-endian の u64 limb、末尾 0 なし、長さ 3 以上)。
#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Freq {
    Small(u128),
    Big(Vec<u64>),
}

impl Default for Freq {
    fn default() -> Self {
        Freq::Small(0)
    }
}

impl From<u64> for Freq {
    fn from(v: u64) -> Self {
        Freq::Small(v as u128)
    }
}

impl From<u128> for Freq {
    fn from(v: u128) -> Self {
        Freq::Small(v)
    }
}

fn limbs_of(v: u128) -> Vec<u64> {
    let mut out = vec![v as u64, (v >> 64) as u64];
    trim(&mut out);
    out
}

fn trim(v: &mut Vec<u64>) {
    while v.last() == Some(&0) {
        v.pop();
    }
}

fn from_limbs(mut v: Vec<u64>) -> Freq {
    trim(&mut v);
    match v.len() {
        0 => Freq::Small(0),
        1 => Freq::Small(v[0] as u128),
        2 => Freq::Small(v[0] as u128 | (v[1] as u128) << 64),
        _ => Freq::Big(v),
    }
}

fn add_limbs(a: &[u64], b: &[u64]) -> Vec<u64> {
    let n = a.len().max(b.len());
    let mut out = Vec::with_capacity(n + 1);
    let mut carry = 0u128;
    for i in 0..n {
        let s = *a.get(i).unwrap_or(&0) as u128 + *b.get(i).unwrap_or(&0) as u128 + carry;
        out.push(s as u64);
        carry = s >> 64;
    }
    if carry > 0 {
        out.push(carry as u64);
    }
    out
}

fn mul_limbs(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut out = vec![0u64; a.len() + b.len()];
    for (i, &x) in a.iter().enumerate() {
        let mut carry = 0u128;
        for (j, &y) in b.iter().enumerate() {
            let t = out[i + j] as u128 + x as u128 * y as u128 + carry;
            out[i + j] = t as u64;
            carry = t >> 64;
        }
        let mut k = i + b.len();
        while carry > 0 {
            let t = out[k] as u128 + carry;
            out[k] = t as u64;
            carry = t >> 64;
            k += 1;
        }
    }
    out
}

fn cmp_limbs(a: &[u64], b: &[u64]) -> Ordering {
    if a.len() != b.len() {
        return a.len().cmp(&b.len());
    }
    for i in (0..a.len()).rev() {
        match a[i].cmp(&b[i]) {
            Ordering::Equal => {}
            o => return o,
        }
    }
    Ordering::Equal
}

/// a -= b (a >= b 前提)。
fn sub_assign_limbs(a: &mut Vec<u64>, b: &[u64]) {
    let mut borrow = 0i128;
    for (i, x) in a.iter_mut().enumerate() {
        let t = *x as i128 - *b.get(i).unwrap_or(&0) as i128 - borrow;
        if t < 0 {
            *x = (t + (1i128 << 64)) as u64;
            borrow = 1;
        } else {
            *x = t as u64;
            borrow = 0;
        }
    }
    trim(a);
}

fn shl1_limbs(a: &mut Vec<u64>, bit: u64) {
    let mut carry = bit;
    for x in a.iter_mut() {
        let nc = *x >> 63;
        *x = (*x << 1) | carry;
        carry = nc;
    }
    if carry > 0 {
        a.push(carry);
    }
}

fn bit_len(a: &[u64]) -> u64 {
    match a.last() {
        None => 0,
        Some(&top) => (a.len() as u64 - 1) * 64 + (64 - top.leading_zeros() as u64),
    }
}

fn bit(a: &[u64], i: u64) -> u64 {
    let (w, b) = ((i / 64) as usize, i % 64);
    a.get(w).map_or(0, |x| (x >> b) & 1)
}

impl Freq {
    pub const ZERO: Freq = Freq::Small(0);
    pub const ONE: Freq = Freq::Small(1);

    #[inline]
    pub fn is_zero(&self) -> bool {
        matches!(self, Freq::Small(0))
    }

    fn limbs(&self) -> Vec<u64> {
        match self {
            Freq::Small(v) => limbs_of(*v),
            Freq::Big(v) => v.clone(),
        }
    }

    /// `self + o`。
    #[inline]
    pub fn add(&self, o: &Freq) -> Freq {
        if let (Freq::Small(a), Freq::Small(b)) = (self, o) {
            if let Some(s) = a.checked_add(*b) {
                return Freq::Small(s);
            }
        }
        from_limbs(add_limbs(&self.limbs(), &o.limbs()))
    }

    /// `self += o`。
    #[inline]
    pub fn add_assign(&mut self, o: &Freq) {
        if let (Freq::Small(a), Freq::Small(b)) = (&mut *self, o) {
            if let Some(s) = a.checked_add(*b) {
                *a = s;
                return;
            }
        }
        *self = self.add(o);
    }

    /// `self * o`。
    #[inline]
    pub fn mul(&self, o: &Freq) -> Freq {
        if let (Freq::Small(a), Freq::Small(b)) = (self, o) {
            if let Some(p) = a.checked_mul(*b) {
                return Freq::Small(p);
            }
        }
        from_limbs(mul_limbs(&self.limbs(), &o.limbs()))
    }

    /// u128 に収まれば Some。
    pub fn to_u128(&self) -> Option<u128> {
        match self {
            Freq::Small(v) => Some(*v),
            Freq::Big(_) => None,
        }
    }

    /// Python `a / b` (int の真の除算、IEEE 倍精度へ正しく丸める) と同じ値。b > 0。
    pub fn ratio(a: &Freq, b: &Freq) -> f64 {
        const EXACT: u128 = 1 << 53;
        if let (Freq::Small(x), Freq::Small(y)) = (a, b) {
            if *x <= EXACT && *y <= EXACT {
                return *x as f64 / *y as f64;
            }
        }
        if a.is_zero() {
            return 0.0;
        }
        let (al, bl) = (a.limbs(), b.limbs());
        let (na, nb) = (bit_len(&al) as i64, bit_len(&bl) as i64);
        // 商が 55〜56 bit になるよう a を 2^k 倍 (k<0 なら b を 2^-k 倍) して長除算する。
        let k = 55 - (na - nb);
        let (mut num, mut den) = (al, bl);
        if k >= 0 {
            for _ in 0..k {
                shl1_limbs(&mut num, 0);
            }
        } else {
            for _ in 0..(-k) {
                shl1_limbs(&mut den, 0);
            }
        }
        let mut q: u64 = 0;
        let mut r: Vec<u64> = Vec::new();
        for i in (0..bit_len(&num)).rev() {
            shl1_limbs(&mut r, bit(&num, i));
            q <<= 1;
            if cmp_limbs(&r, &den) != Ordering::Less {
                sub_assign_limbs(&mut r, &den);
                q |= 1;
            }
        }
        let sticky = !r.is_empty();
        // q (55〜56 bit) を 53 bit に偶数丸め。
        let qbits = 64 - q.leading_zeros() as i64;
        let extra = (qbits - 53).max(0);
        let mut m = q >> extra;
        if extra > 0 {
            let low = q & ((1u64 << extra) - 1);
            let half = 1u64 << (extra - 1);
            if low > half || (low == half && (sticky || m & 1 == 1)) {
                m += 1;
            }
        }
        (m as f64) * 2f64.powi((extra - k) as i32)
    }
}

impl Ord for Freq {
    fn cmp(&self, o: &Self) -> Ordering {
        match (self, o) {
            (Freq::Small(a), Freq::Small(b)) => a.cmp(b),
            (Freq::Small(_), Freq::Big(_)) => Ordering::Less,
            (Freq::Big(_), Freq::Small(_)) => Ordering::Greater,
            (Freq::Big(a), Freq::Big(b)) => cmp_limbs(a, b),
        }
    }
}

impl PartialOrd for Freq {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl fmt::Display for Freq {
    /// 10 進表記 (Python `str(int)`)。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Freq::Small(v) => write!(f, "{v}"),
            Freq::Big(v) => {
                const BASE: u64 = 10_000_000_000_000_000_000; // 10^19
                let mut cur = v.clone();
                let mut parts = Vec::new();
                while !cur.is_empty() {
                    let mut rem = 0u128;
                    for x in cur.iter_mut().rev() {
                        let t = (rem << 64) | *x as u128;
                        *x = (t / BASE as u128) as u64;
                        rem = t % BASE as u128;
                    }
                    trim(&mut cur);
                    parts.push(rem as u64);
                }
                let mut s = format!("{}", parts.last().unwrap());
                for p in parts.iter().rev().skip(1) {
                    s.push_str(&format!("{p:019}"));
                }
                f.write_str(&s)
            }
        }
    }
}

impl fmt::Debug for Freq {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pow(b: u64, e: u32) -> Freq {
        let mut x = Freq::ONE;
        for _ in 0..e {
            x = x.mul(&Freq::from(b));
        }
        x
    }

    #[test]
    fn promotes_and_prints() {
        let x = pow(16, 40); // 2^160
        assert!(matches!(x, Freq::Big(_)));
        assert_eq!(
            x.to_string(),
            "1461501637330902918203684832716283019655932542976"
        );
        let y = x.add(&Freq::ONE);
        assert_eq!(
            y.to_string(),
            "1461501637330902918203684832716283019655932542977"
        );
        assert!(y > x && x > Freq::Small(u128::MAX));
    }

    #[test]
    fn ratio_matches_python() {
        // Python: 1/3, (2**60+1)/(3*2**60), 1/2**160, (16**40-1)/16**40
        assert_eq!(Freq::ratio(&Freq::from(1u64), &Freq::from(3u64)), 1.0 / 3.0);
        let a = Freq::from((1u128 << 60) + 1);
        let b = Freq::from(3u128 << 60);
        assert_eq!(Freq::ratio(&a, &b), 0.3333333333333333);
        let big = pow(16, 40);
        assert_eq!(Freq::ratio(&Freq::ONE, &big), 2f64.powi(-160));
        let big_m1 = pow(16, 39).mul(&Freq::from(15u64)).add(&pow(16, 39));
        assert_eq!(big_m1, big);
        assert_eq!(Freq::ratio(&big, &big), 1.0);
        // (2**54+1)/(2**54+3) = 0.9999999999999999 (Python)
        let n = Freq::from((1u128 << 54) + 1);
        let d = Freq::from((1u128 << 54) + 3);
        assert_eq!(Freq::ratio(&n, &d), 0.9999999999999999);
    }
}
