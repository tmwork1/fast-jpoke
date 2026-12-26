//! 自己対戦から学習した価値関数 (探索の葉の評価)。
//!
#![allow(
    clippy::chunks_exact_to_as_chunks,
    clippy::needless_range_loop,
    clippy::unnecessary_cast
)]
//! - [`features`]: 盤面 → 陣営ごとの特徴量 `[x(自分), x(相手)]`。両陣営に同じ式を当てる。
//!   ダメージ割合は [`dmg`] の簡易式を**葉の盤面で**計算し直す (メガシンカ・ランク・天候・壁・やけどを反映)。
//! - [`ValueNet`]: `logit P(勝ち) = f(x自分, x相手) - f(x相手, x自分)`。席を入れ替えると必ず 1-p になる。
//!   隠れ層なし (= 特徴量の差のロジスティック回帰) と ReLU 1〜2 層。重みはテキストファイル。
//! - 葉の値は `logit / k` (k = 従来の評価 V を 1 変数で較正した傾き)。HP 割合差と同じ単位になるので、
//!   ±inf の決着・`SWITCH_OHKO_PENALTY`・`MEGA_BONUS` との尺度がそのまま合う。
//!
//! 特徴量には版がある ([`Version`])。版 1 は 86 個、版 2 はその後ろに [`crate::value_ext`] の分を足したもの (先頭 86 個は同じ値)。
//! 重みファイルは自分の版と特徴量の数を持ち、版 1 の重みでは足した分を計算しない。
//! 特徴量の並びや値を変えるときは新しい版を作り、前の版を変えない (前の重みが動かなくなる)。

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use fj_core::fj_data::{
    type_effectiveness, Ability, Ailment, GlobalField, Item, MoveCategory, MoveFlag, SideField,
    Type, Volatile, Weather,
};
use fj_core::{Battle, Pokemon};

use crate::future_value::{rank_mult, RootTables};
use crate::value_ext::{self, EXT_FEATURES, N_EXT};

/// 特徴量の版 (重みファイルの先頭に書く)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Version {
    V1,
    V2,
}

impl Version {
    pub const ALL: [Version; 2] = [Version::V1, Version::V2];
    pub fn from_number(n: u32) -> Option<Version> {
        Version::ALL.into_iter().find(|v| v.number() == n)
    }
    pub const fn number(self) -> u32 {
        match self {
            Version::V1 => 1,
            Version::V2 => 2,
        }
    }
    /// 陣営あたりの特徴量の数。
    pub const fn n_side(self) -> usize {
        match self {
            Version::V1 => N_SIDE,
            Version::V2 => N_SIDE_V2,
        }
    }
    /// 陣営ごとの特徴量の名前。
    pub fn names(self) -> Vec<&'static str> {
        let ext = EXT_FEATURES.iter().filter(|_| self == Version::V2);
        SIDE_FEATURES.iter().chain(ext).copied().collect()
    }
}

/// 陣営あたりの特徴量の数 (版 1)。
pub const N_SIDE: usize = SIDE_FEATURES.len();
/// 陣営あたりの特徴量の数 (版 2)。
pub const N_SIDE_V2: usize = N_SIDE + N_EXT;
pub type SideX = [f32; N_SIDE];
pub type SideX2 = [f32; N_SIDE_V2];

/// 版 1 の陣営ごとの特徴量の名前 (並び = 添字)。b1/b2 は控え (対面表の平均が良い順)。
pub const SIDE_FEATURES: [&str; 86] = [
    // 全体
    "alive",
    "alive1",
    "hp_sum",
    "phi_boost",
    "phi_status",
    "phi_yawn",
    "phi_hazard",
    "phi_screen",
    "phi_taunt",
    "mega_avail", // 0-9
    // 場の個体
    "a_on",
    "a_hp",
    "a_dmg",
    "a_ko",
    "a_ko2",
    "a_first",
    "a_prio_ko",
    "a_race",
    "a_edge",
    "a_shield", // 10-19
    "a_atk",
    "a_def",
    "a_spa",
    "a_spd",
    "a_spe",
    "a_par",
    "a_psn",
    "a_tox",
    "a_brn",
    "a_slp",
    "a_sub",
    "a_yawn",
    "a_taunt",
    "a_encore",
    "a_seed",
    "a_conf",
    "a_trap",
    "a_doom",
    "a_lock", // 20-38
    "a_heal",
    "a_setup",
    "a_status_frac",
    "a_mega",
    "a_leftovers",
    "a_edge_mean",
    "a_edge_min", // 39-45
    // 控え 1
    "b1_on",
    "b1_hp",
    "b1_dmg",
    "b1_taken",
    "b1_first",
    "b1_edge",
    "b1_mean",
    "b1_min",
    "b1_ail",
    "b1_chip",
    "b1_shield", // 46-56
    // 控え 2
    "b2_on",
    "b2_hp",
    "b2_dmg",
    "b2_taken",
    "b2_first",
    "b2_edge",
    "b2_mean",
    "b2_min",
    "b2_ail",
    "b2_chip",
    "b2_shield", // 57-67
    // 対面表の要約
    "edge_mean",
    "edge_maximin",
    "edge_cover",
    "edge_best_vs_active",
    "out_sum", // 68-72
    // 場
    "rock",
    "spikes",
    "tspikes",
    "web",
    "reflect",
    "light",
    "veil",
    "tailwind", // 73-80
    "chip_sum",
    "team_status",
    "team_slp",
    "team_shield",
    "heal_team", // 81-85
];

/// 個体 1 体の、葉で使う要約。
pub(crate) struct Unit {
    pub hp: f64,
    pub speed: f64,
    pub shield: bool,
    pub ail: Ailment,
}

/// 技のタイプ (スキン系特性・場の補正は最小限) と威力倍率。
#[inline]
pub(crate) fn move_type(att: Ability, t: Type) -> (Type, f64) {
    if t == Type::Normal {
        match att {
            Ability::Pixilate => return (Type::Fairy, 1.2),
            Ability::Aerilate => return (Type::Flying, 1.2),
            Ability::Refrigerate => return (Type::Ice, 1.2),
            Ability::Galvanize => return (Type::Electric, 1.2),
            _ => {}
        }
    }
    (t, 1.0)
}

#[inline]
fn ability_factor(def: Ability, t: Type, full: bool, eff: f64, phys: bool) -> f64 {
    use Ability as A;
    match (def, t) {
        (A::Levitate, Type::Ground) | (A::EarthEater, Type::Ground) => 0.0,
        (A::FlashFire, Type::Fire) | (A::WellBakedBody, Type::Fire) => 0.0,
        (A::WaterAbsorb | A::DrySkin | A::StormDrain, Type::Water) => 0.0,
        (A::LightningRod | A::VoltAbsorb | A::MotorDrive, Type::Electric) => 0.0,
        (A::SapSipper, Type::Grass) => 0.0,
        (A::ThickFat, Type::Fire | Type::Ice) => 0.5,
        (A::Multiscale | A::ShadowShield, _) if full => 0.5,
        (A::Filter | A::SolidRock | A::PrismArmor, _) if eff > 1.0 => 0.75,
        (A::FurCoat, _) if phys => 0.5,
        (A::IceScales, _) if !phys => 0.5,
        _ => 1.0,
    }
}

/// 攻撃側の文脈 (場の個体ならランク補正あり)。
pub(crate) struct Ctx {
    pub att_active: bool,
    pub def_active: bool,
    pub weather: Weather,
    /// 守る側の場の壁 (物理, 特殊) の倍率。
    pub screen: (f64, f64),
}

/// att の最良の技が dfn に与える期待ダメージ割合 (最大 HP 比、平均乱数・命中込み) と、先制技だけの最良値。
fn dmg(att: &Pokemon, dfn: &Pokemon, c: &Ctx) -> (f64, f64) {
    let (mut best, mut prio) = (0.0f64, 0.0f64);
    dmg_slots(att, dfn, c, |_, v, p| {
        best = best.max(v);
        if p > 0 {
            prio = prio.max(v);
        }
    });
    (best, prio)
}

/// `dmg` の技ごとの版。攻撃技 (PP あり・無効でない) ごとに `f(スロット, 割合, 優先度)`。
#[inline]
pub(crate) fn dmg_slots(
    att: &Pokemon,
    dfn: &Pokemon,
    c: &Ctx,
    mut f_out: impl FnMut(usize, f64, i8),
) {
    let ab = att.ability.name();
    let dab = dfn.ability.name();
    let item = att.item.name();
    let ditem = dfn.item.name();
    let at = att.types();
    let dt = dfn.types();
    let full = dfn.hp >= dfn.max_hp();
    let max_hp = (dfn.max_hp() as f64).max(1.0);
    let burned = att.ailment.name() == Ailment::Burn && ab != Ability::Guts;
    let bo = |m: &Pokemon, on: bool, k: usize| {
        if on {
            rank_mult(m.boosts[k])
        } else {
            1.0
        }
    };
    for (k, sl) in att.moves.iter().enumerate() {
        let d = sl.id.data();
        let Some(p) = d.power.filter(|&p| p > 0) else {
            continue;
        };
        if d.category == MoveCategory::Status || sl.pp == 0 {
            continue;
        }
        let phys = d.category == MoveCategory::Physical;
        let (ty, mut f) = move_type(ab, d.type_);
        let mut eff = type_effectiveness(ty, &dt);
        if ty == Type::Ground && ditem == Item::AirBalloon {
            eff = 0.0;
        }
        if eff == 0.0 {
            continue;
        }
        f *= eff * ability_factor(dab, ty, full, eff, phys);
        if at.contains(&ty) {
            f *= if ab == Ability::Adaptability {
                2.0
            } else {
                1.5
            };
        } else if matches!(ab, Ability::Protean | Ability::Libero) {
            f *= 1.5;
        }
        match (item, phys) {
            (Item::ChoiceBand, true) | (Item::ChoiceSpecs, false) => f *= 1.5,
            (Item::LifeOrb, _) => f *= 1.3,
            _ => {}
        }
        match (c.weather, ty) {
            (Weather::Sun, Type::Fire) | (Weather::Rain, Type::Water) => f *= 1.5,
            (Weather::Sun, Type::Water) | (Weather::Rain, Type::Fire) => f *= 0.5,
            _ => {}
        }
        if phys {
            if burned {
                f *= 0.5;
            }
            if matches!(ab, Ability::HugePower | Ability::PurePower) {
                f *= 2.0;
            }
            f *= c.screen.0;
        } else {
            if ditem == Item::AssaultVest {
                f /= 1.5;
            }
            f *= c.screen.1;
        }
        if ditem == Item::Eviolite {
            f /= 1.5;
        }
        let (ka, kd) = if phys { (1, 2) } else { (3, 4) };
        let a = att.stats[ka] as f64 * bo(att, c.att_active, ka);
        let df = (dfn.stats[kd] as f64 * bo(dfn, c.def_active, kd)).max(1.0);
        let hits = match d.multi_hit {
            Some(m) if m.min != 0 && m.max != 0 => (m.min as f64 + m.max as f64) / 2.0,
            _ => 1.0,
        };
        let acc = d.accuracy.map_or(1.0, |a| a as f64 / 100.0);
        let v = (22.0 * p as f64 * a / df / 50.0 + 2.0) * f * hits * acc * 0.925 / max_hp;
        f_out(k, v, d.priority as i8);
    }
}

pub(crate) fn speed(m: &Pokemon, active: bool, weather: Weather, tailwind: bool) -> f64 {
    let mut v = m.stats[5] as f64;
    if active {
        v *= rank_mult(m.boosts[5]);
    }
    if m.item.name() == Item::ChoiceScarf {
        v *= 1.5;
    }
    if m.ailment.name() == Ailment::Paralysis {
        v *= 0.5;
    }
    if tailwind {
        v *= 2.0;
    }
    match (m.ability.name(), weather) {
        (Ability::SwiftSwim, Weather::Rain)
        | (Ability::Chlorophyll, Weather::Sun)
        | (Ability::SandRush, Weather::Sandstorm)
        | (Ability::SlushRush, Weather::Snow) => v * 2.0,
        _ => v,
    }
}

/// 倒すのに要る手数 (1 発の割合 d、残り hp、1 発耐える効果)。6 で頭打ち。
#[inline]
fn turns(hp: f64, d: f64, shield: bool) -> f64 {
    (hp / d.max(1e-3)).min(6.0) + if shield { 1.0 } else { 0.0 }
}

/// 対面表の 1 マス: 先に倒せる側ほど +1 に近い (反対称)。
#[inline]
pub(crate) fn edge(me: &Unit, op: &Unit, out: f64, taken: f64, first: f64) -> f64 {
    let n = turns(op.hp, out, op.shield).ceil();
    let m = turns(me.hp, taken, me.shield).ceil();
    (0.7 * (m - n + first)).tanh()
}

fn hazard_chip(b: &Battle, seat: usize, m: &Pokemon) -> f64 {
    let side = &b.sides[seat];
    let cnt = |f: SideField| side.slots[f as usize].count;
    if m.item.name() == Item::HeavyDutyBoots || m.ability.name() == Ability::MagicGuard {
        return 0.0;
    }
    let types = m.types();
    let mut v = 0.0;
    if cnt(SideField::StealthRock) > 0 {
        v += type_effectiveness(Type::Rock, &types) / 8.0;
    }
    let sp = cnt(SideField::Spikes);
    if sp > 0
        && !types.contains(&Type::Flying)
        && m.ability.name() != Ability::Levitate
        && m.item.name() != Item::AirBalloon
    {
        v += match sp {
            1 => 1.0 / 8.0,
            2 => 1.0 / 6.0,
            _ => 1.0 / 4.0,
        };
    }
    v
}

/// 特徴量の途中の値 (版 1・2 で共用)。陣営 0 = 自分。
pub(crate) struct Mid<'a> {
    pub trick: bool,
    pub teams: [&'a [Pokemon]; 2],
    pub act: [Option<u8>; 2],
    /// 生存個体の手持ち添字 (場の個体が先頭。最大 3)。
    pub idx: [arrayvec::ArrayVec<u8, 6>; 2],
    pub units: [arrayvec::ArrayVec<Unit, 3>; 2],
    /// 陣営の場の壁 (物理, 特殊) の倍率。
    pub screens: [(f64, f64); 2],
    /// `d[s][i][j]`: 陣営 s の i が相手の j に与える (最良, 先制技だけの最良)。
    pub d: [[[(f64, f64); 3]; 3]; 2],
    /// 対面表と先手 (陣営 0 の i 対 陣営 1 の j)。
    pub e: [[f64; 3]; 3],
    pub fst: [[f64; 3]; 3],
}

impl Mid<'_> {
    /// 生きている場の個体が居るか。
    pub fn has_active(&self, s: usize) -> bool {
        !self.idx[s].is_empty() && self.act[s] == Some(self.idx[s][0])
    }
}

/// 陣営ごとの特徴量 (版 1) `[自分, 相手]`。`t` は根の表 (席番号と選出)、`phi` は Φ の項別の寄与。
pub fn features(b: &Battle, t: &RootTables, phi: &[[f64; 6]; 2]) -> [SideX; 2] {
    base(b, t, phi, &prepare(b, t))
}

/// 陣営ごとの特徴量 (版 2) `[自分, 相手]`。先頭 [`N_SIDE`] 個は [`features`] と同じ値。
pub fn features_v2(b: &Battle, t: &RootTables, phi: &[[f64; 6]; 2]) -> [SideX2; 2] {
    let m = prepare(b, t);
    let x = base(b, t, phi, &m);
    let sh = value_ext::shared(b, t, &m);
    std::array::from_fn(|s| {
        let mut y = [0.0f32; N_SIDE_V2];
        y[..N_SIDE].copy_from_slice(&x[s]);
        y[N_SIDE..].copy_from_slice(&value_ext::side(b, t, &m, &sh, s));
        y
    })
}

/// 版を選んで特徴量を出す (学習データ用)。
pub fn features_of(v: Version, b: &Battle, t: &RootTables, phi: &[[f64; 6]; 2]) -> [Vec<f32>; 2] {
    match v {
        Version::V1 => features(b, t, phi).map(|x| x.to_vec()),
        Version::V2 => features_v2(b, t, phi).map(|x| x.to_vec()),
    }
}

#[inline]
fn prepare<'a>(b: &'a Battle, t: &RootTables) -> Mid<'a> {
    let weather = b.raw_weather_id();
    let trick = b.global.slots[GlobalField::TrickRoom as usize].is_active();
    let teams = [&b.state(t.seats[0]).team[..], &b.state(t.seats[1]).team[..]];
    let act = [b.state(t.seats[0]).active, b.state(t.seats[1]).active];
    // 生存個体 (場の個体を先頭に。最大 3)
    let mut idx: [arrayvec::ArrayVec<u8, 6>; 2] = Default::default();
    for s in 0..2 {
        if let Some(a) = act[s].filter(|&a| teams[s][a as usize].hp > 0) {
            idx[s].push(a);
        }
        for &i in t.sel[s].iter() {
            if teams[s][i as usize].hp > 0 && !idx[s].contains(&i) && idx[s].len() < 3 {
                idx[s].push(i);
            }
        }
    }
    let on = |s: usize, i: u8| act[s] == Some(i);
    let mut screens = [(1.0, 1.0); 2];
    let mut units: [arrayvec::ArrayVec<Unit, 3>; 2] = Default::default();
    for s in 0..2 {
        let side = &b.sides[t.seats[s] as usize];
        let act_f = |f: SideField| side.slots[f as usize].count > 0;
        let veil = act_f(SideField::AuroraVeil);
        screens[s] = (
            if veil || act_f(SideField::Reflect) {
                0.5
            } else {
                1.0
            },
            if veil || act_f(SideField::LightScreen) {
                0.5
            } else {
                1.0
            },
        );
        for &i in idx[s].iter() {
            let m = &teams[s][i as usize];
            let full = m.hp >= m.max_hp();
            let ab = m.ability.name();
            units[s].push(Unit {
                hp: m.hp as f64 / m.max_hp() as f64,
                speed: speed(m, on(s, i), weather, act_f(SideField::Tailwind)),
                shield: (full && (m.item.name() == Item::FocusSash || ab == Ability::Sturdy))
                    || ab == Ability::Disguise,
                ail: m.ailment.name(),
            });
        }
    }
    // ダメージ表・対面表 (陣営 0 の i 対 陣営 1 の j)
    let mut d = [[[(0.0f64, 0.0f64); 3]; 3]; 2];
    let mut e = [[0.0f64; 3]; 3];
    let mut fst = [[0.0f64; 3]; 3];
    for (i, &ii) in idx[0].iter().enumerate() {
        for (j, &jj) in idx[1].iter().enumerate() {
            let (m, o) = (&teams[0][ii as usize], &teams[1][jj as usize]);
            let (mi, oj) = (on(0, ii), on(1, jj));
            d[0][i][j] = dmg(
                m,
                o,
                &Ctx {
                    att_active: mi,
                    def_active: oj,
                    weather,
                    screen: screens[1],
                },
            );
            d[1][j][i] = dmg(
                o,
                m,
                &Ctx {
                    att_active: oj,
                    def_active: mi,
                    weather,
                    screen: screens[0],
                },
            );
            let (a, c) = (units[0][i].speed, units[1][j].speed);
            let mut f = if a > c {
                0.5
            } else if a < c {
                -0.5
            } else {
                0.0
            };
            if trick {
                f = -f;
            }
            fst[i][j] = f;
            e[i][j] = edge(&units[0][i], &units[1][j], d[0][i][j].0, d[1][j][i].0, f);
        }
    }
    Mid {
        trick,
        teams,
        act,
        idx,
        units,
        screens,
        d,
        e,
        fst,
    }
}

#[inline]
fn base(b: &Battle, t: &RootTables, phi: &[[f64; 6]; 2], mid: &Mid) -> [SideX; 2] {
    let Mid {
        teams,
        act,
        idx,
        units,
        d,
        e,
        fst,
        ..
    } = mid;
    let on = |s: usize, i: u8| act[s] == Some(i);
    std::array::from_fn(|s| {
        let o = 1 - s;
        let (n, no) = (idx[s].len(), idx[o].len());
        let sign = if s == 0 { 1.0 } else { -1.0 };
        let ed = |i: usize, j: usize| sign * if s == 0 { e[i][j] } else { e[j][i] };
        let first = |i: usize, j: usize| sign * if s == 0 { fst[i][j] } else { fst[j][i] };
        let has_a = n > 0 && on(s, idx[s][0]);
        let has_f = no > 0 && on(o, idx[o][0]);
        let mean = |i: usize| (0..no).map(|j| ed(i, j)).sum::<f64>() / no.max(1) as f64;
        let min = |i: usize| (0..no).map(|j| ed(i, j)).fold(1.0f64, f64::min);
        let mut x = [0.0f32; N_SIDE];
        let mut k = 0usize;
        let mut put = |v: f64| {
            x[k] = v as f32;
            k += 1;
        };
        let flag = |c: bool| if c { 1.0 } else { 0.0 };
        let hp_sum: f64 = units[s].iter().map(|u| u.hp).sum();
        put(n as f64);
        put(flag(n == 1));
        put(hp_sum);
        for v in phi[s] {
            put(v);
        }
        let sel = &t.sel[s];
        let mega_used = sel.iter().any(|&i| teams[s][i as usize].megaevolved());
        put(flag(
            !mega_used
                && idx[s]
                    .iter()
                    .any(|&i| teams[s][i as usize].can_megaevolve()),
        ));
        // 場の個体
        if has_a {
            let m = &teams[s][idx[s][0] as usize];
            let u = &units[s][0];
            let (out, prio, taken, op_hp, op_sh, race) = if has_f {
                let f = &units[o][0];
                let (out, prio) = d[s][0][0];
                let taken = d[o][0][0].0;
                let race = turns(u.hp, taken, u.shield) - turns(f.hp, out, f.shield);
                (out, prio, taken, f.hp, f.shield, race)
            } else {
                (0.0, 0.0, 0.0, 1.0, false, 0.0)
            };
            let _ = taken;
            let vol = |v: Volatile| m.volatiles.iter().any(|w| w.id == v);
            put(1.0);
            put(u.hp);
            put(out.min(1.5));
            put(flag(has_f && out >= op_hp && !op_sh));
            put(flag(has_f && out * 2.0 >= op_hp && !op_sh));
            put(if has_f { first(0, 0) } else { 0.0 });
            put(flag(has_f && prio >= op_hp && !op_sh));
            put(race / 4.0);
            put(if has_f { ed(0, 0) } else { 0.0 });
            put(flag(u.shield));
            for q in 1..=5 {
                put(m.boosts[q] as f64 / 2.0);
            }
            put(flag(u.ail == Ailment::Paralysis));
            put(flag(matches!(u.ail, Ailment::Poison | Ailment::Toxic)));
            put(if u.ail == Ailment::Toxic {
                (1 + m.ailment.elapsed_turns).min(6) as f64 / 6.0
            } else {
                0.0
            });
            put(flag(u.ail == Ailment::Burn));
            put(flag(matches!(u.ail, Ailment::Sleep | Ailment::Freeze)));
            put(flag(vol(Volatile::Substitute)));
            put(flag(vol(Volatile::YawnState)));
            put(flag(vol(Volatile::Taunt)));
            put(flag(vol(Volatile::Encore) || vol(Volatile::Disable)));
            put(flag(vol(Volatile::LeechSeed) || vol(Volatile::SaltCure)));
            put(flag(vol(Volatile::Confusion)));
            put(flag(
                vol(Volatile::PartiallyTrapped) || vol(Volatile::Trapped),
            ));
            put(flag(vol(Volatile::Curse) || vol(Volatile::PerishSong)));
            put(flag(vol(Volatile::ChoiceLock)));
            let heals = m.moves.iter().any(|q| {
                let q = q.id.data();
                q.category == MoveCategory::Status && q.has_flag(MoveFlag::Heal)
            });
            let has = |names: &[&str]| m.moves.iter().any(|q| names.contains(&q.id.name()));
            put(flag(heals));
            put(flag(has(&SETUP_MOVES)));
            put(t.status_frac[s][idx[s][0] as usize]);
            put(flag(m.megaevolved()));
            put(flag(matches!(
                m.item.name(),
                Item::Leftovers | Item::BlackSludge
            )));
            put(mean(0));
            put(min(0));
        } else {
            for _ in 10..46 {
                put(0.0);
            }
        }
        // 控え (平均の対面が良い順)
        let start = usize::from(has_a);
        let mut bench: arrayvec::ArrayVec<(usize, f64), 3> =
            (start..n).map(|i| (i, mean(i))).collect();
        bench.sort_by(|p, q| q.1.total_cmp(&p.1));
        let (mut chip_sum, mut out_sum) = (0.0, 0.0);
        for q in 0..2 {
            match bench.get(q) {
                Some(&(i, mn)) => {
                    let m = &teams[s][idx[s][i] as usize];
                    let u = &units[s][i];
                    let chip = hazard_chip(b, t.seats[s] as usize, m).min(u.hp);
                    chip_sum += chip;
                    put(1.0);
                    put(u.hp);
                    if has_f {
                        put(d[s][i][0].0.min(1.5));
                        put((d[o][0][i].0 / u.hp).min(2.0));
                        put(first(i, 0));
                        put(ed(i, 0));
                    } else {
                        for _ in 0..4 {
                            put(0.0);
                        }
                    }
                    put(mn);
                    put(min(i));
                    put(flag(u.ail != Ailment::None));
                    put(chip);
                    put(flag(u.shield));
                }
                None => {
                    for _ in 0..11 {
                        put(0.0);
                    }
                }
            }
        }
        // 対面表の要約
        let mut maximin = -1.0f64;
        for i in 0..n {
            maximin = maximin.max(min(i));
            let best = (0..no).map(|j| d[s][i][j].0).fold(0.0f64, f64::max);
            out_sum += best.min(1.5);
        }
        let cover = (0..no)
            .map(|j| (0..n).map(|i| ed(i, j)).fold(-1.0f64, f64::max))
            .sum::<f64>()
            / no.max(1) as f64;
        put((0..n).map(mean).sum::<f64>() / n.max(1) as f64);
        put(maximin);
        put(cover);
        put(if has_f {
            (0..n).map(|i| ed(i, 0)).fold(-1.0f64, f64::max)
        } else {
            0.0
        });
        put(out_sum / 3.0);
        // 場
        let side = &b.sides[t.seats[s] as usize];
        let cnt = |f: SideField| side.slots[f as usize].count.max(0) as f64;
        put(cnt(SideField::StealthRock).min(1.0));
        put(cnt(SideField::Spikes) / 3.0);
        put(cnt(SideField::ToxicSpikes) / 2.0);
        put(cnt(SideField::StickyWeb).min(1.0));
        put(cnt(SideField::Reflect).min(8.0) / 5.0);
        put(cnt(SideField::LightScreen).min(8.0) / 5.0);
        put(cnt(SideField::AuroraVeil).min(8.0) / 5.0);
        put(cnt(SideField::Tailwind) / 4.0);
        put(chip_sum);
        let cnt_u = |f: &dyn Fn(&Unit) -> bool| units[s].iter().filter(|u| f(u)).count() as f64;
        put(cnt_u(&|u| u.ail != Ailment::None));
        put(cnt_u(&|u| {
            matches!(u.ail, Ailment::Sleep | Ailment::Freeze)
        }));
        put(cnt_u(&|u| u.shield));
        put(idx[s]
            .iter()
            .filter(|&&i| {
                teams[s][i as usize].moves.iter().any(|q| {
                    let q = q.id.data();
                    q.category == MoveCategory::Status && q.has_flag(MoveFlag::Heal)
                })
            })
            .count() as f64);
        debug_assert_eq!(k, N_SIDE);
        x
    })
}

/// 場 (席ごとの壁) を反映した `Ctx` を作る。
fn ctx_of(b: &Battle, att_active: bool, def_active: bool, def_seat: u8) -> Ctx {
    let side = &b.sides[def_seat as usize];
    let on = |f: SideField| side.slots[f as usize].count > 0;
    let (veil, half) = (
        on(SideField::AuroraVeil),
        |c: bool| if c { 0.5 } else { 1.0 },
    );
    Ctx {
        att_active,
        def_active,
        weather: b.raw_weather_id(),
        screen: (
            half(veil || on(SideField::Reflect)),
            half(veil || on(SideField::LightScreen)),
        ),
    }
}

/// 席 `s` の個体 i の技ごとの、相手 `o` の個体 j への簡易ダメージ割合 (最大 HP 比)。
pub fn slot_damage(b: &Battle, s: u8, i: u8, j: u8) -> [f64; 4] {
    let o = 1 - s;
    let c = ctx_of(
        b,
        b.state(s).active == Some(i),
        b.state(o).active == Some(j),
        o,
    );
    let mut out = [0.0; 4];
    dmg_slots(
        &b.state(s).team[i as usize],
        &b.state(o).team[j as usize],
        &c,
        |k, v, _| out[k] = v,
    );
    out
}

/// 生の盤面 (入力形式の比較用)。陣営 (自分, 相手) ごとに 3 個体 (場の個体が先頭、以降は選出順。瀕死は空) の
/// ID `[種族, 道具, 特性, 状態異常, タイプ1, タイプ2, 技×4, 直前の技]` と数値 [`RAW_MON`] 個、場の数値 [`RAW_GLOBAL`] 個。
pub fn raw_board(b: &Battle, t: &RootTables) -> (Vec<u16>, Vec<f32>) {
    let mut ids = vec![0u16; 2 * 3 * RAW_IDS];
    let mut num = vec![0f32; 2 * 3 * RAW_MON + RAW_GLOBAL];
    let mut idx: [arrayvec::ArrayVec<u8, 6>; 2] = Default::default();
    for s in 0..2 {
        let st = b.state(t.seats[s]);
        idx[s].extend(st.active.filter(|&a| st.team[a as usize].hp > 0));
        for &i in t.sel[s].iter() {
            if st.team[i as usize].hp > 0 && !idx[s].contains(&i) && idx[s].len() < 3 {
                idx[s].push(i);
            }
        }
    }
    let flag = |c: bool| if c { 1.0f32 } else { 0.0 };
    for s in 0..2 {
        let (seat, st) = (t.seats[s], b.state(t.seats[s]));
        for (k, &i) in idx[s].iter().enumerate() {
            let m = &st.team[i as usize];
            let active = st.active == Some(i);
            let d = &mut ids[(s * 3 + k) * RAW_IDS..][..RAW_IDS];
            let ty = m.types();
            d[0] = m.species as u16;
            d[1] = m.item.name() as u16;
            d[2] = m.ability.name() as u16;
            d[3] = m.ailment.name() as u16;
            d[4] = ty.first().map_or(0, |&x| x as u16);
            d[5] = ty.get(1).map_or(0, |&x| x as u16);
            for (q, sl) in m.moves.iter().enumerate() {
                d[6 + q] = sl.id as u16;
            }
            d[10] = m.last_move.as_ref().map_or(0, |l| l.id as u16);
            let x = &mut num[(s * 3 + k) * RAW_MON..][..RAW_MON];
            let mut n = 0usize;
            let mut put = |v: f32| {
                x[n] = v;
                n += 1;
            };
            put(1.0);
            put(flag(active));
            put(m.hp as f32 / m.max_hp() as f32);
            put(m.max_hp() as f32 / 200.0);
            for q in 1..6 {
                put(m.stats[q] as f32 / 200.0);
            }
            for q in 1..8 {
                put(m.boosts[q] as f32 / 2.0);
            }
            put(m.ailment.elapsed_turns as f32 / 4.0);
            put(m.ailment.count.unwrap_or(0) as f32 / 4.0);
            put(flag(m.can_megaevolve()));
            put(flag(m.megaevolved()));
            put(hazard_chip(b, seat as usize, m) as f32);
            put(speed(
                m,
                active,
                b.raw_weather_id(),
                b.sides[seat as usize].slots[SideField::Tailwind as usize].count > 0,
            ) as f32
                / 200.0);
            for q in 0..4 {
                let sl = m.moves.get(q);
                let dt = sl.map(|x| x.id.data());
                put(sl.map_or(0.0, |x| x.pp as f32 / 16.0));
                put(flag(sl.is_some_and(|x| x.pp == 0)));
                put(dt.and_then(|d| d.power).unwrap_or(0) as f32 / 100.0);
                put(dt.map_or(0.0, |d| d.priority as f32));
                put(flag(dt.is_some_and(|d| d.category == MoveCategory::Status)));
                put(flag(dt.is_some_and(|d| d.has_flag(MoveFlag::Heal))));
            }
            for q in 0..3 {
                let dm = idx[1 - s]
                    .get(q)
                    .map_or([0.0; 4], |&j| slot_damage(b, seat, i, j));
                for v in dm {
                    put(v.min(2.0) as f32);
                }
            }
            for v in RAW_VOL {
                put(flag(m.volatiles.iter().any(|w| w.id == v)));
            }
            debug_assert_eq!(n, RAW_MON);
        }
    }
    let g = &mut num[2 * 3 * RAW_MON..];
    let mut n = 0usize;
    for s in 0..2 {
        for sl in b.sides[t.seats[s] as usize].slots.iter() {
            g[n] = sl.count as f32 / 4.0;
            n += 1;
        }
    }
    n = 2 * RAW_SIDE;
    g[n + (b.raw_weather_id() as usize).min(9)] = 1.0;
    n += 10;
    for (k, sl) in b.global.slots.iter().enumerate().take(8) {
        g[n + k] = sl.count as f32 / 4.0;
    }
    g[n + 8] = b.turn as f32 / 10.0;
    (ids, num)
}

pub const RAW_IDS: usize = 11;
const RAW_VOL: [Volatile; 16] = [
    Volatile::Substitute,
    Volatile::YawnState,
    Volatile::Taunt,
    Volatile::Encore,
    Volatile::Disable,
    Volatile::LeechSeed,
    Volatile::SaltCure,
    Volatile::Confusion,
    Volatile::PartiallyTrapped,
    Volatile::Trapped,
    Volatile::Curse,
    Volatile::PerishSong,
    Volatile::ChoiceLock,
    Volatile::AquaRing,
    Volatile::Protect,
    Volatile::KingsShield,
];
pub const RAW_MON: usize = 22 + 24 + 12 + 16;
/// 片側の場の状態の枠。
pub const RAW_SIDE: usize = SideField::COUNT;
pub const RAW_GLOBAL: usize = 2 * RAW_SIDE + 10 + 9;

const SETUP_MOVES: [&str; 10] = [
    "つるぎのまい",
    "わるだくみ",
    "りゅうのまい",
    "めいそう",
    "ちょうのまい",
    "からをやぶる",
    "ビルドアップ",
    "てっぺき",
    "とぐろをまく",
    "こうそくいどう",
];

/// 1 層 (行優先: 出力 × 入力) と切片。
#[derive(Clone, Debug, PartialEq)]
struct Layer {
    n_in: usize,
    n_out: usize,
    w: Vec<f32>,
    b: Vec<f32>,
}

#[inline]
fn dot(a: &[f32], x: &[f32]) -> f32 {
    // 8 本に分けて足す (SSE2 の自動ベクトル化が効く形)
    let mut acc = [0.0f32; 8];
    let (ac, xc) = (a.chunks_exact(8), x.chunks_exact(8));
    let (ar, xr) = (ac.remainder(), xc.remainder());
    for (p, q) in ac.zip(xc) {
        for k in 0..8 {
            acc[k] += p[k] * q[k];
        }
    }
    acc.iter().sum::<f32>() + ar.iter().zip(xr).map(|(p, q)| p * q).sum::<f32>()
}

/// 学習した価値関数。
#[derive(Clone, Debug, PartialEq)]
pub struct ValueNet {
    /// 入力の特徴量の版。
    version: Version,
    /// logit → HP 割合差の単位への除数 (従来の評価を 1 変数で較正した傾き)。
    k: f32,
    /// 入力の尺度 (特徴量に掛ける。陣営共通なので反対称性は崩れない)。
    scale: Vec<f32>,
    layers: Vec<Layer>,
    /// Some なら生の盤面も使う集合入力の網 (`layers` は最後の全結合 3 層)。
    set: Option<SetNet>,
}

/// 個体の ID ごとの表 (種族・道具・特性・技・直前の技・状態異常) と集合入力の層。学習は bot `scripts/value_net/rawnet.py` の SetNet。
#[derive(Clone, Debug, PartialEq)]
struct SetNet {
    w: usize,
    /// 表ごとの ID → `w` 次元 (無い ID は 0)。
    tab: [Vec<Option<Box<[f32]>>>; 6],
    num: Layer,
    mon2: Layer,
    pa: Layer,
    pb: Layer,
    pd: Layer,
    glob: Layer,
}

impl Layer {
    fn apply(&self, x: &[f32], y: &mut [f32]) {
        #[cfg(target_arch = "x86_64")]
        if std::arch::is_x86_feature_detected!("avx") {
            // SAFETY: AVX があることを確かめた。
            unsafe { self.apply_avx(x, y) };
            return;
        }
        self.apply_each(x, y);
    }

    fn apply_each(&self, x: &[f32], y: &mut [f32]) {
        for ((o, w), b) in y
            .iter_mut()
            .zip(self.w.chunks_exact(self.n_in))
            .zip(&self.b)
        {
            *o = dot(w, x) + b;
        }
    }

    /// `apply_each` と同じ値 (足す順番も同じ) を、出力 8 個ずつまとめて計算する。
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx")]
    fn apply_avx(&self, x: &[f32], y: &mut [f32]) {
        use std::arch::x86_64::*;
        const ROWS: usize = 8;
        let n = self.n_in;
        let x = &x[..n];
        let (blocks, tail) = x.as_chunks::<8>();
        // 全部 0 の塊は足しても変わらない (重みは有限で、和は +0 から始まる)
        let mut used: arrayvec::ArrayVec<u16, 256> = arrayvec::ArrayVec::new();
        if blocks.len() > used.capacity() {
            return self.apply_each(x, y);
        }
        used.extend((0..blocks.len() as u16).filter(|&c| blocks[c as usize] != [0.0; 8]));
        let done = self.b.len().min(y.len()) / ROWS * ROWS;
        for r in (0..done).step_by(ROWS) {
            let rows: [&[f32]; ROWS] =
                std::array::from_fn(|q| &self.w[(r + q) * n..(r + q + 1) * n]);
            let mut acc = [_mm256_setzero_ps(); ROWS];
            for &c in &used {
                let at = c as usize * 8;
                // SAFETY: at + 8 <= n で、x も各行も長さ n。
                let v = unsafe { _mm256_loadu_ps(x.as_ptr().add(at)) };
                for (a, row) in acc.iter_mut().zip(&rows) {
                    let w = unsafe { _mm256_loadu_ps(row.as_ptr().add(at)) };
                    *a = _mm256_add_ps(*a, _mm256_mul_ps(w, v));
                }
            }
            for q in 0..ROWS {
                let mut lanes = [0.0f32; 8];
                // SAFETY: lanes は 8 個。
                unsafe { _mm256_storeu_ps(lanes.as_mut_ptr(), acc[q]) };
                let rest = &rows[q][n - tail.len()..];
                y[r + q] = lanes.iter().sum::<f32>()
                    + rest.iter().zip(tail).map(|(p, q)| p * q).sum::<f32>()
                    + self.b[r + q];
            }
        }
        for q in done..self.b.len().min(y.len()) {
            y[q] = dot(&self.w[q * n..(q + 1) * n], x) + self.b[q];
        }
    }
}

/// 集合入力の網の入力 1 本の上限 (幅 128 まで)。
const SET_MAX: usize = 128;

impl SetNet {
    /// 個体の符号化 (ReLU 2 層)。
    fn encode(&self, ids: &[u16], num: &[f32], out: &mut [f32]) {
        let w = self.w;
        let mut x = [0.0f32; SET_MAX];
        self.num.apply(num, &mut x[..w]);
        let mut add = |t: usize, id: u16| {
            if let Some(Some(v)) = self.tab[t].get(id as usize) {
                for (a, b) in x[..w].iter_mut().zip(v.iter()) {
                    *a += b;
                }
            }
        };
        add(0, ids[0]);
        add(1, ids[1]);
        add(2, ids[2]);
        add(5, ids[3].min(15));
        for q in 0..4 {
            if num[22 + 6 * q] > 0.0 {
                add(3, ids[6 + q]);
            }
        }
        add(4, ids[10]);
        x[..w].iter_mut().for_each(|v| *v = v.max(0.0));
        self.mon2.apply(&x[..w], out);
        out.iter_mut().for_each(|v| *v = v.max(0.0));
    }

    /// 最後の全結合の入力 (先頭 7w)。`first` = 並びの先頭の陣営。
    fn pool(
        &self,
        h: &[[f32; SET_MAX]; 6],
        raw: &(Vec<u16>, Vec<f32>),
        first: usize,
        out: &mut [f32],
    ) {
        let w = self.w;
        let num = &raw.1;
        let on = |m: usize| num[m * RAW_MON] > 0.0;
        let me = |i: usize| (first * 3 + i) % 6;
        let op = |j: usize| (first * 3 + 3 + j) % 6;
        out[..7 * w].fill(0.0);
        let mut pa = [[0.0f32; SET_MAX]; 3];
        let mut pb = [[0.0f32; SET_MAX]; 3];
        for i in 0..3 {
            for (m, base) in [(me(i), 0), (op(i), 1)] {
                if !on(m) {
                    continue;
                }
                if i == 0 {
                    out[base * w..(base + 1) * w].copy_from_slice(&h[m][..w]);
                }
                for q in 0..w {
                    out[(2 + base) * w + q] += h[m][q];
                }
            }
            if on(me(i)) {
                self.pa.apply(&h[me(i)][..w], &mut pa[i][..w]);
            }
            if on(op(i)) {
                self.pb.apply(&h[op(i)][..w], &mut pb[i][..w]);
            }
        }
        for i in 0..3 {
            for j in 0..3 {
                if !on(me(i)) || !on(op(j)) {
                    continue;
                }
                let mut d = [0.0f32; 8];
                d[..4].copy_from_slice(&num[me(i) * RAW_MON + 46 + 4 * j..][..4]);
                d[4..].copy_from_slice(&num[op(j) * RAW_MON + 46 + 4 * i..][..4]);
                let mut y = [0.0f32; SET_MAX];
                self.pd.apply(&d, &mut y[..w]);
                for q in 0..w {
                    let v = (y[q] + pa[i][q] + pb[j][q]).max(0.0);
                    if i == 0 && j == 0 {
                        out[4 * w + q] = v;
                    }
                    out[5 * w + q] += v;
                }
            }
        }
        let mut g = [0.0f32; RAW_GLOBAL];
        g.copy_from_slice(&num[6 * RAW_MON..]);
        if first == 1 {
            g[..2 * RAW_SIDE].rotate_left(RAW_SIDE);
        }
        self.glob.apply(&g, &mut out[6 * w..7 * w]);
        out[6 * w..7 * w].iter_mut().for_each(|v| *v = v.max(0.0));
    }
}

impl ValueNet {
    /// 生の盤面 (`raw_board`) も要る網か。
    #[inline]
    pub fn needs_raw(&self) -> bool {
        self.set.is_some()
    }
    /// 重みファイル (同じパスは 1 回だけ読む)。
    pub fn load(path: &str) -> Result<Arc<ValueNet>, String> {
        static CACHE: OnceLock<Mutex<HashMap<String, Arc<ValueNet>>>> = OnceLock::new();
        let mut c = CACHE.get_or_init(Default::default).lock().unwrap();
        if let Some(n) = c.get(path) {
            return Ok(n.clone());
        }
        let s = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        let n = Arc::new(ValueNet::parse(&s).map_err(|e| format!("{path}: {e}"))?);
        c.insert(path.to_string(), n.clone());
        Ok(n)
    }

    /// 空白区切りのテキスト:
    /// `fjvf <版> <陣営の特徴量数> <k> <層の数 L> <出力数 x L>`、`scale` N 個、層ごとに重み (出力×入力)・切片。
    /// 最初の層の入力は `2N` (自分, 相手)。最後の層の出力は 1。隠れ層は ReLU。
    ///
    /// 先頭が `fjvs` なら集合入力の網: `scale` の後に `<RAW_MON> <RAW_GLOBAL> <幅 w>`、表 6 個 (`<行数>` と行ごとの `<ID> w 個`)、
    /// 個体の数値・2 層目・対面 (自分/相手/ダメージ)・場の層 (各 重み・切片) が入り、全結合の最初の入力は `7w + 2N`。
    pub fn parse(s: &str) -> Result<ValueNet, String> {
        let mut it = s.split_ascii_whitespace();
        let mut next = || it.next().ok_or("途中で終わっている");
        let with_set = match next()? {
            "fjvf" => false,
            "fjvs" => true,
            _ => return Err("価値関数の重みではない".into()),
        };
        let int = |s: &str| s.parse::<usize>().map_err(|e| format!("{s:?}: {e}"));
        let ver = int(next()?)?;
        let n = int(next()?)?;
        let version = u32::try_from(ver)
            .ok()
            .and_then(Version::from_number)
            .filter(|v| v.n_side() == n)
            .ok_or_else(|| {
                let known = Version::ALL.map(|v| format!("v{}/{}", v.number(), v.n_side()));
                format!(
                    "特徴量の版が違う (重み v{ver}/{n}、本体 {})",
                    known.join("・")
                )
            })?;
        let k: f32 = next()?.parse().map_err(|_| "k が数値でない")?;
        if !(k.is_finite() && k > 0.0) {
            return Err("k は正の有限値".into());
        }
        let nl = int(next()?)?;
        if !(1..=4).contains(&nl) {
            return Err("層の数は 1..4".into());
        }
        let outs = (0..nl)
            .map(|_| int(next()?))
            .collect::<Result<Vec<_>, _>>()?;
        if outs.last() != Some(&1) || outs.iter().any(|&o| o == 0 || o > 1024) {
            return Err("層の大きさが不正 (最後の出力は 1)".into());
        }
        let mut vec = |m: usize| -> Result<Vec<f32>, String> {
            (0..m)
                .map(|_| {
                    let v: f32 = next()?.parse().map_err(|_| "重みが数値でない")?;
                    if v.is_finite() {
                        Ok(v)
                    } else {
                        Err("重みが有限でない".to_string())
                    }
                })
                .collect()
        };
        let scale = vec(n)?;
        let mut layers = Vec::new();
        let mut n_in = 2 * n;
        let mut set = None;
        if with_set {
            let dims = vec(3)?;
            let w = dims[2] as usize;
            if dims[0] as usize != RAW_MON
                || dims[1] as usize != RAW_GLOBAL
                || w == 0
                || w > SET_MAX
                || 7 * w + n_in > 1024
            {
                return Err(format!("生の盤面の形が違う: {dims:?}"));
            }
            let mut tab: [Vec<Option<Box<[f32]>>>; 6] = Default::default();
            for t in tab.iter_mut() {
                for _ in 0..vec(1)?[0] as usize {
                    let id = vec(1)?[0] as usize;
                    if id > 4096 {
                        return Err("ID が不正".into());
                    }
                    if t.len() <= id {
                        t.resize(id + 1, None);
                    }
                    t[id] = Some(vec(w)?.into_boxed_slice());
                }
            }
            let mut layer = |n_in: usize| -> Result<Layer, String> {
                Ok(Layer {
                    n_in,
                    n_out: w,
                    w: vec(n_in * w)?,
                    b: vec(w)?,
                })
            };
            set = Some(SetNet {
                w,
                tab,
                num: layer(RAW_MON)?,
                mon2: layer(w)?,
                pa: layer(w)?,
                pb: layer(w)?,
                pd: layer(8)?,
                glob: layer(RAW_GLOBAL)?,
            });
            n_in += 7 * w;
        }
        for o in outs {
            layers.push(Layer {
                n_in,
                n_out: o,
                w: vec(n_in * o)?,
                b: vec(o)?,
            });
            n_in = o;
        }
        if it.next().is_some() {
            return Err("余分な値がある".into());
        }
        Ok(ValueNet {
            version,
            k,
            scale,
            layers,
            set,
        })
    }

    fn half(&self, a: &[f32], b: &[f32], pre: &[f32]) -> f32 {
        let mut x = [0.0f32; 1024];
        let (p, m) = (pre.len(), a.len());
        let mut n = p + 2 * m;
        x[..p].copy_from_slice(pre);
        x[p..p + m].copy_from_slice(a);
        x[p + m..n].copy_from_slice(b);
        let mut y = [0.0f32; 1024];
        let last = self.layers.len() - 1;
        for (q, l) in self.layers.iter().enumerate() {
            debug_assert_eq!(l.n_in, n);
            l.apply(&x[..n], &mut y[..l.n_out]);
            n = l.n_out;
            for (a, &v) in x[..n].iter_mut().zip(&y[..n]) {
                *a = if q == last { v } else { v.max(0.0) };
            }
        }
        x[0]
    }

    /// 入力の特徴量の版。
    #[inline]
    pub fn version(&self) -> Version {
        self.version
    }

    /// logit P(勝ち)。`logit(a, b) == -logit(b, a)`。特徴量の数は [`ValueNet::version`] のもの (違えば panic)。
    pub fn logit(&self, me: &[f32], op: &[f32]) -> f32 {
        self.logit_raw(me, op, None)
    }

    /// 生の盤面つきの `logit` (`needs_raw` の網では必須。無ければ生の盤面の分は 0)。
    pub fn logit_raw(&self, me: &[f32], op: &[f32], raw: Option<&(Vec<u16>, Vec<f32>)>) -> f32 {
        let n_side = self.scale.len();
        assert!(me.len() == n_side && op.len() == n_side, "特徴量の数が違う");
        let mut a = [0.0f32; N_SIDE_V2];
        let mut b = [0.0f32; N_SIDE_V2];
        for (q, s) in self.scale.iter().enumerate() {
            a[q] = me[q] * s;
            b[q] = op[q] * s;
        }
        let (a, b) = (&a[..n_side], &b[..n_side]);
        let Some(net) = &self.set else {
            return self.half(a, b, &[]) - self.half(b, a, &[]);
        };
        let mut pre = [[0.0f32; 1024]; 2];
        let n = 7 * net.w;
        if let Some(raw) = raw {
            let mut h = [[0.0f32; SET_MAX]; 6];
            for (m, o) in h.iter_mut().enumerate() {
                let num = &raw.1[m * RAW_MON..(m + 1) * RAW_MON];
                if num[0] > 0.0 {
                    net.encode(&raw.0[m * RAW_IDS..(m + 1) * RAW_IDS], num, &mut o[..net.w]);
                }
            }
            net.pool(&h, raw, 0, &mut pre[0]);
            net.pool(&h, raw, 1, &mut pre[1]);
        }
        self.half(a, b, &pre[0][..n]) - self.half(b, a, &pre[1][..n])
    }

    /// 葉の値 (HP 割合差の単位)。
    #[inline]
    pub fn value(&self, me: &[f32], op: &[f32]) -> f64 {
        (self.logit(me, op) / self.k) as f64
    }

    /// 盤面の葉の値 (HP 割合差の単位)。
    pub fn value_at(&self, b: &Battle, t: &RootTables, phi: &[[f64; 6]; 2]) -> f64 {
        let raw = self.needs_raw().then(|| raw_board(b, t));
        let l = match self.version {
            Version::V1 => {
                let x = features(b, t, phi);
                self.logit_raw(&x[0], &x[1], raw.as_ref())
            }
            Version::V2 => {
                let x = features_v2(b, t, phi);
                self.logit_raw(&x[0], &x[1], raw.as_ref())
            }
        };
        (l / self.k) as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::future_value::{future_value_terms, FvParams};
    use fj_core::fj_data::{Move, Species};
    use fj_core::{BattleOption, PokemonBuild};

    fn text(outs: &[usize], w: impl Fn(usize) -> f32) -> String {
        let mut s = format!("fjvf 1 {N_SIDE} 2.0 {}", outs.len());
        for o in outs {
            s += &format!(" {o}");
        }
        s += &" 1.0".repeat(N_SIDE);
        let (mut n_in, mut c) = (2 * N_SIDE, 0);
        for &o in outs {
            for _ in 0..(n_in * o + o) {
                s += &format!(" {}", w(c));
                c += 1;
            }
            n_in = o;
        }
        s
    }

    fn battle() -> Battle {
        let mon = |s: &str, mv: &[&str]| {
            let mut b = PokemonBuild::new(Species::from_name(s).unwrap());
            b.moves = mv.iter().map(|m| Move::from_name(m).unwrap()).collect();
            Pokemon::new(&b)
        };
        let t0 = [
            mon("ガブリアス", &["じしん", "ドラゴンクロー"]),
            mon("カイリュー", &["しんそく", "りゅうのまい"]),
        ];
        let t1 = [
            mon("ハッサム", &["とんぼがえり", "バレットパンチ"]),
            mon("ミミッキュ", &["かげうち", "じゃれつく"]),
        ];
        let mut b = Battle::new(
            [t0.into_iter().collect(), t1.into_iter().collect()],
            1,
            2,
            BattleOption::default(),
        );
        b.start([&[0, 1], &[0, 1]]);
        b
    }

    fn feats(b: &Battle, me: u8) -> [SideX; 2] {
        let t = RootTables::build(b, me, FvParams::default());
        features(b, &t, &future_value_terms(b, &t).1)
    }

    #[test]
    fn features_swap_with_seat() {
        let mut b = battle();
        b.states[0].team[0].hp = 40;
        b.states[1].team[0].boosts[1] = 2;
        let (x, y) = (feats(&b, 0), feats(&b, 1));
        assert_eq!(x[0], y[1]);
        assert_eq!(x[1], y[0]);
        assert_ne!(x[0], x[1]);
    }

    #[test]
    fn features_basic_values() {
        let mut b = battle();
        b.states[1].team[1].hp = 0;
        b.states[0].team[0].boosts[1] = 2;
        let x = feats(&b, 0);
        let at = |s: usize, n: &str| x[s][SIDE_FEATURES.iter().position(|q| *q == n).unwrap()];
        assert_eq!((at(0, "alive"), at(1, "alive")), (2.0, 1.0));
        assert_eq!((at(0, "alive1"), at(1, "alive1")), (0.0, 1.0));
        assert_eq!((at(0, "b1_on"), at(1, "b1_on")), (1.0, 0.0));
        assert_eq!(at(0, "a_atk"), 1.0);
        assert_eq!(at(0, "a_first"), 0.5);
        assert_eq!(at(0, "a_edge"), -at(1, "a_edge"));
        assert!(at(0, "phi_boost") > 0.0);
    }

    /// まとめて計算する版は、1 個ずつの版とビット一致 (0 の塊・8 で割り切れない大きさを含む)。
    #[test]
    fn layer_batch_matches_each() {
        for (n_in, n_out) in [(172, 32), (32, 1), (19, 11), (8, 8), (5, 9)] {
            let f = |k: usize| ((k * 7919 % 1009) as f32 - 454.0) / 377.0;
            let l = Layer {
                n_in,
                n_out,
                w: (0..n_in * n_out).map(f).collect(),
                b: (0..n_out).map(f).collect(),
            };
            let x: Vec<f32> = (0..n_in)
                .map(|k| if k / 8 % 3 == 1 { 0.0 } else { f(k + 5) })
                .collect();
            let (mut a, mut b) = (vec![0.0f32; n_out], vec![0.0f32; n_out]);
            l.apply(&x, &mut a);
            l.apply_each(&x, &mut b);
            let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
            assert_eq!(bits(&a), bits(&b));
        }
    }

    /// 版 2 の重み: 足した分の係数が 0 なら版 1 と同じ値、0 でなければ残りターンで値が変わる。
    #[test]
    fn version_2_weights_use_the_added_features() {
        let line = |n: usize, w: &dyn Fn(usize) -> f32| {
            let mut s = format!("fjvf {} {n} 2.0 1 1", if n == N_SIDE { 1 } else { 2 });
            s += &" 1.0".repeat(n);
            for q in 0..2 * n {
                s += &format!(" {}", if q < n { w(q) } else { 0.0 });
            }
            ValueNet::parse(&(s + " 0")).unwrap()
        };
        let w = |q: usize| ((q * 7919 % 1009) as f32 - 454.0) / 4000.0;
        let old = line(N_SIDE, &w);
        let same = line(N_SIDE_V2, &|q| if q < N_SIDE { w(q) } else { 0.0 });
        let new = line(N_SIDE_V2, &w);
        assert_eq!((old.version(), new.version()), (Version::V1, Version::V2));
        let mut b = battle();
        let at = |net: &ValueNet, b: &Battle| {
            let t = RootTables::build(b, 0, FvParams::default());
            net.value_at(b, &t, &future_value_terms(b, &t).1)
        };
        b.set_weather(Weather::Sandstorm, 4);
        let (o4, s4, n4) = (at(&old, &b), at(&same, &b), at(&new, &b));
        b.set_weather(Weather::Rain, 1);
        b.set_weather(Weather::Sandstorm, 2);
        assert_eq!(o4, at(&old, &b));
        assert!((o4 - s4).abs() < 1e-5);
        assert_ne!(n4, at(&new, &b));
    }

    #[test]
    fn net_is_antisymmetric_and_checks_format() {
        let x = feats(&battle(), 0);
        for outs in [&[1usize][..], &[8, 1], &[16, 8, 1]] {
            let s = text(outs, |c| ((c * 7919 % 1009) as f32 - 454.0) / 4000.0);
            let n = ValueNet::parse(&s).unwrap();
            let l = n.logit(&x[0], &x[1]);
            assert!(l != 0.0);
            assert_eq!(l, -n.logit(&x[1], &x[0]));
            assert_eq!(n.value(&x[0], &x[1]), (l / 2.0) as f64);
            assert!(ValueNet::parse(&(s.clone() + " 1")).is_err());
            assert!(ValueNet::parse(&s[..s.len() - 10]).is_err());
        }
        // 集合入力の網 (幅 8): 席の入れ替えで反対称、個体の ID の表が値に効く
        let x = feats(&battle(), 0);
        let set = |tab: f32| {
            let mut c = 0usize;
            let mut s = format!("fjvs 1 {N_SIDE} 2.0 2 4 1{}", " 1.0".repeat(N_SIDE));
            s += &format!(" {RAW_MON} {RAW_GLOBAL} 8 1 {}", Species::Garchomp as u16);
            s += &format!(" {tab}").repeat(8);
            s += " 0 0 0 0 0";
            let ins = [RAW_MON, 8, 8, 8, 8, RAW_GLOBAL];
            let n: usize =
                ins.iter().map(|i| i * 8 + 8).sum::<usize>() + (56 + 2 * N_SIDE) * 4 + 4 + 5;
            for _ in 0..n {
                c += 1;
                s += &format!(" {}", ((c * 7919 % 1009) as f32 - 454.0) / 4000.0);
            }
            ValueNet::parse(&s).unwrap()
        };
        let (a, z) = (set(0.0), set(0.5));
        assert!(a.needs_raw());
        let b = battle();
        let raw = |me: u8| raw_board(&b, &RootTables::build(&b, me, FvParams::default()));
        let l = z.logit_raw(&x[0], &x[1], Some(&raw(0)));
        assert_eq!(l, -z.logit_raw(&x[1], &x[0], Some(&raw(1))));
        assert_ne!(l, a.logit_raw(&x[0], &x[1], Some(&raw(0))));
        // 版と特徴量の数の組が合わない重みは読まない
        assert!(ValueNet::parse(&text(&[1], |_| 0.0).replacen("fjvf 1", "fjvf 2", 1)).is_err());
        assert!(ValueNet::parse("fjvf 999 1 1 1 1").is_err());
        assert!(ValueNet::parse("x").is_err());
    }
}
