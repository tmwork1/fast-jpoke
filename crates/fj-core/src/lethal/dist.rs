//! HP 分布 (jpoke `utils/lethal_dist.py`: `State` / `StateDist` / `to_dist` / `add_dist` / `subtract_dist`)。
//!
//! `StateDist` (dict) は「キー昇順・重複なし」の Vec で持つ。jpoke の計算は dict の挿入順に依存しない
//! (min / any / 和のみ) ので、順序付きでも結果は同じ。

use super::freq::Freq;

/// `State`: HP 値と特性・道具の有効フラグ。
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct LState {
    pub value: i32,
    pub ability_enabled: bool,
    pub item_enabled: bool,
}

impl LState {
    #[inline]
    pub const fn new(value: i32, ability_enabled: bool, item_enabled: bool) -> Self {
        LState {
            value,
            ability_enabled,
            item_enabled,
        }
    }
    /// フラグ既定 (True, True)。
    #[inline]
    pub const fn hp(value: i32) -> Self {
        LState::new(value, true, true)
    }
}

/// `StateDist`。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Dist {
    v: Vec<(LState, Freq)>,
}

impl Dist {
    /// 空分布 `{}`。
    #[inline]
    pub fn empty() -> Self {
        Dist { v: Vec::new() }
    }
    /// `to_dist(x)` (int): `{State(x): 1}`。
    pub fn point(value: i32) -> Self {
        Dist::point_flags(value, true, true)
    }
    /// `to_dist(x, ability_enabled, item_enabled)` (int)。
    pub fn point_flags(value: i32, ability_enabled: bool, item_enabled: bool) -> Self {
        Dist {
            v: vec![(LState::new(value, ability_enabled, item_enabled), Freq::ONE)],
        }
    }
    /// `to_dist(list)`: Counter (フラグは既定 True)。
    pub fn from_values<I: IntoIterator<Item = i64>>(values: I) -> Self {
        Dist::from_entries(
            values
                .into_iter()
                .map(|x| (LState::hp(x as i32), Freq::ONE))
                .collect(),
        )
    }
    /// 任意の (状態, 頻度) 列から (同一状態は合算)。
    pub fn from_entries(mut v: Vec<(LState, Freq)>) -> Self {
        v.sort_by_key(|e| e.0);
        let mut out: Vec<(LState, Freq)> = Vec::with_capacity(v.len());
        for (s, f) in v {
            match out.last_mut() {
                Some((ls, lf)) if *ls == s => lf.add_assign(&f),
                _ => out.push((s, f)),
            }
        }
        Dist { v: out }
    }
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.v.is_empty()
    }
    #[inline]
    pub fn len(&self) -> usize {
        self.v.len()
    }
    #[inline]
    pub fn iter(&self) -> std::slice::Iter<'_, (LState, Freq)> {
        self.v.iter()
    }
    #[inline]
    pub fn entries(&self) -> &[(LState, Freq)] {
        &self.v
    }
    pub fn into_entries(self) -> Vec<(LState, Freq)> {
        self.v
    }
    /// 状態の頻度 (無ければ 0)。
    pub fn get(&self, s: &LState) -> Freq {
        match self.v.binary_search_by_key(s, |e| e.0) {
            Ok(i) => self.v[i].1.clone(),
            Err(_) => Freq::ZERO,
        }
    }
    /// 状態ごとに写像 (同一状態に落ちたら合算)。
    pub fn map_states(&self, mut f: impl FnMut(LState) -> LState) -> Dist {
        Dist::from_entries(self.v.iter().map(|(s, q)| (f(*s), q.clone())).collect())
    }
    /// `min(state.value for state in dist)` (空なら None)。
    pub fn min_value(&self) -> Option<i32> {
        self.v.first().map(|e| e.0.value)
    }
    /// `any(state.value == 0 ...)`。
    pub fn has_value(&self, value: i32) -> bool {
        self.v.iter().any(|e| e.0.value == value)
    }
    /// 頻度の総和。
    pub fn total(&self) -> Freq {
        let mut t = Freq::ZERO;
        for (_, f) in &self.v {
            t.add_assign(f);
        }
        t
    }
    /// 値 → 頻度 (フラグを無視して合算, 値昇順) (`LethalHitResult._counter`)。
    pub fn counter(&self) -> Vec<(i32, Freq)> {
        let mut out: Vec<(i32, Freq)> = Vec::new();
        for (s, f) in &self.v {
            match out.last_mut() {
                Some((v, lf)) if *v == s.value => lf.add_assign(f),
                _ => out.push((s.value, f.clone())),
            }
        }
        out
    }
    /// `_split_fainted`: (HP>0 の枝, HP==0 の枝)。
    pub fn split_fainted(self) -> (Dist, Dist) {
        let (alive, dead): (Vec<_>, Vec<_>) = self.v.into_iter().partition(|e| e.0.value > 0);
        // value==0 以外の負値は jpoke でもどちらにも入らない (クランプ済みなので現れない)。
        let dead = dead.into_iter().filter(|e| e.0.value == 0).collect();
        (Dist { v: alive }, Dist { v: dead })
    }
    /// `_merge_dist` / 2 分布の頻度合算。
    pub fn merge(self, other: Dist) -> Dist {
        if other.v.is_empty() {
            return self;
        }
        if self.v.is_empty() {
            return other;
        }
        let mut v = self.v;
        v.extend(other.v);
        Dist::from_entries(v)
    }
    /// `dict(...)` に 1 項追加 (`result[s] += f`)。
    pub fn push(&mut self, s: LState, f: Freq) {
        match self.v.binary_search_by_key(&s, |e| e.0) {
            Ok(i) => self.v[i].1.add_assign(&f),
            Err(i) => self.v.insert(i, (s, f)),
        }
    }
}

/// `_convolve(a, b)` (HP を加算、フラグは AND)。`sign=-1` で b を符号反転 (`flip_dist`)。
fn convolve(a: &Dist, b: &Dist, sign: i32) -> Vec<(LState, Freq)> {
    let mut out = Vec::with_capacity(a.v.len() * b.v.len());
    for (x, fx) in &a.v {
        for (y, fy) in &b.v {
            out.push((
                LState::new(
                    x.value + sign * y.value,
                    x.ability_enabled && y.ability_enabled,
                    x.item_enabled && y.item_enabled,
                ),
                fx.mul(fy),
            ));
        }
    }
    out
}

/// `_clip_dist` (クランプして同一状態を集約)。
fn clip(mut v: Vec<(LState, Freq)>, min: Option<i32>, max: Option<i32>) -> Dist {
    for (s, _) in v.iter_mut() {
        if let Some(lo) = min {
            s.value = s.value.max(lo);
        }
        if let Some(hi) = max {
            s.value = s.value.min(hi);
        }
    }
    Dist::from_entries(v)
}

/// `add_dist(a, b, minimum, maximum)`。
pub fn add_dist(a: &Dist, b: &Dist, min: Option<i32>, max: Option<i32>) -> Dist {
    clip(convolve(a, b, 1), min, max)
}

/// `subtract_dist(a, b, minimum, maximum)`。
pub fn subtract_dist(a: &Dist, b: &Dist, min: Option<i32>, max: Option<i32>) -> Dist {
    clip(convolve(a, b, -1), min, max)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vals(d: &Dist) -> Vec<(i32, u128)> {
        d.counter()
            .into_iter()
            .map(|(v, f)| (v, f.to_u128().unwrap()))
            .collect()
    }

    #[test]
    fn to_dist_and_subtract() {
        let hp = Dist::point(10);
        let dmg = Dist::from_values([3, 4, 4, 12]);
        let r = subtract_dist(&hp, &dmg, Some(0), None);
        assert_eq!(vals(&r), vec![(0, 1), (6, 2), (7, 1)]);
        let r2 = add_dist(&r, &Dist::point(5), None, Some(10));
        assert_eq!(vals(&r2), vec![(5, 1), (10, 3)]);
    }

    #[test]
    fn flags_and_and_split() {
        let a = Dist::from_entries(vec![
            (LState::new(5, true, false), Freq::ONE),
            (LState::new(5, true, true), Freq::from(2u64)),
        ]);
        let r = subtract_dist(&a, &Dist::point(5), Some(0), None);
        assert_eq!(r.len(), 2);
        assert_eq!(r.get(&LState::new(0, true, false)), Freq::ONE);
        let (alive, dead) = r.split_fainted();
        assert!(alive.is_empty());
        assert_eq!(dead.total(), Freq::from(3u64));
    }
}
