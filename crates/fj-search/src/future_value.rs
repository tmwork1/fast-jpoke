//! 状態ベースの将来価値 Φ (bot `future_value.py` @ ffaa10f の移植)。所有: T7。
//!
//! 葉の評価 V = HP割合差 + FV_W * (Φ(自分) - Φ(相手))。Φ は「その陣営が今の状態から先 H ターンで得る/失う
//! HP 割合」の見込み (能力ランク・状態異常・ねむけ・設置・壁・挑発・生存数)。設計は bot
//! `docs/reports/status-move-eval-design-2026-12-21.md` §3.2。
//!
//! - [`RootTables::build`]: 根で 1 回だけ前計算する表 (簡易式のダメージ割合・素早さ・技の有無・設置の相性)。
//!   個体は (陣営, 手持ち添字) で引く。
//! - [`future_value`]: Φ(自分) - Φ(相手)。葉では表を引くだけ。
//!
//! 浮動小数の演算順は Python 参照実装と同じにしてある (パリティ: `tests/search/test_future_value.py`)。
//! Python の 2 引数 `min(a, b)` / `max(a, b)` は第 1 引数を優先する ([`pmin`] / [`pmax`])。

use arrayvec::ArrayVec;
use fj_core::fj_data::{
    type_effectiveness, Ailment, MoveCategory, MoveData, SideField, Type, Volatile,
};
use fj_core::{Battle, Pokemon};

/// 重み (bot TUNABLE `FV_*`。既定は設計書 §3.2 の推奨初期値 = bot `DEFAULT_PARAMS`)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FvParams {
    pub horizon: f64,
    pub boost_w: f64,
    pub status_w: f64,
    pub yawn_w: f64,
    pub yawn_stay: f64,
    pub hazard_w: f64,
    pub hazard_switches: f64,
    pub screen_w: f64,
    pub taunt_w: f64,
    pub speed_value: f64,
    pub counter_disc: f64,
    pub alive_w: f64,
    /// 0 以外なら、ねむり・こおり・ねむけ の損を「倒されるまでのターン数」でも頭打ちにする (0 = 従来)。
    pub sleep_hp: f64,
}

impl Default for FvParams {
    fn default() -> Self {
        FvParams {
            horizon: 3.0,
            boost_w: 1.0,
            status_w: 1.0,
            yawn_w: 1.0,
            yawn_stay: 0.5,
            hazard_w: 1.0,
            hazard_switches: 1.0,
            screen_w: 1.0,
            taunt_w: 1.0,
            speed_value: 0.5,
            counter_disc: 0.5,
            alive_w: 0.0,
            sleep_hp: 0.0,
        }
    }
}

impl FvParams {
    /// bot の TUNABLE 名 (`FV_HORIZON` ...) で 1 つ設定する。未知の名前は false。
    pub fn set(&mut self, key: &str, v: f64) -> bool {
        let slot = match key {
            "FV_HORIZON" => &mut self.horizon,
            "FV_BOOST_W" => &mut self.boost_w,
            "FV_STATUS_W" => &mut self.status_w,
            "FV_YAWN_W" => &mut self.yawn_w,
            "FV_YAWN_STAY" => &mut self.yawn_stay,
            "FV_HAZARD_W" => &mut self.hazard_w,
            "FV_HAZARD_SWITCHES" => &mut self.hazard_switches,
            "FV_SCREEN_W" => &mut self.screen_w,
            "FV_TAUNT_W" => &mut self.taunt_w,
            "FV_SPEED_VALUE" => &mut self.speed_value,
            "FV_COUNTER_DISC" => &mut self.counter_disc,
            "FV_ALIVE_W" => &mut self.alive_w,
            "FV_SLEEP_HP" => &mut self.sleep_hp,
            _ => return false,
        };
        *slot = v;
        true
    }
}

/// bot の `FvParams` のキー (FV_W を除く 13 個、bot `_FV_KEYS` と同順)。
pub const FV_KEYS: [&str; 13] = [
    "FV_HORIZON",
    "FV_BOOST_W",
    "FV_STATUS_W",
    "FV_YAWN_W",
    "FV_YAWN_STAY",
    "FV_HAZARD_W",
    "FV_HAZARD_SWITCHES",
    "FV_SCREEN_W",
    "FV_TAUNT_W",
    "FV_SPEED_VALUE",
    "FV_COUNTER_DISC",
    "FV_ALIVE_W",
    "FV_SLEEP_HP",
];

const TAUNT_UNIT: f64 = 0.1;
const ACTIVE_HAZARD_SHARE: f64 = 0.3;
const EPS: f64 = 1e-3;
const AVG_ROLL: f64 = 0.925;

const COUNTER_MOVES: [&str; 7] = [
    "ほえる",
    "ふきとばし",
    "ドラゴンテール",
    "ともえなげ",
    "くろいきり",
    "クリアスモッグ",
    "あくび",
];
const SCREEN_BREAK_MOVES: [&str; 3] = ["かわらわり", "サイコファング", "レイジングブル"];
const ABILITY_IMMUNE: [(&str, &str); 9] = [
    ("ふゆう", "じめん"),
    ("もらいび", "ほのお"),
    ("ちょすい", "みず"),
    ("かんそうはだ", "みず"),
    ("ひらいしん", "でんき"),
    ("ちくでん", "でんき"),
    ("でんきエンジン", "でんき"),
    ("そうしょく", "くさ"),
    ("よびみず", "みず"),
];

// boosts の添字 (Stat 順: hp, atk, def, spa, spd, spe, ...)
const ATK: usize = 1;
const DEF: usize = 2;
const SPA: usize = 3;
const SPD: usize = 4;
const SPE: usize = 5;

/// Python `min(a, b)` (b が厳密に小さいときだけ b)。
#[inline]
fn pmin(a: f64, b: f64) -> f64 {
    if b < a {
        b
    } else {
        a
    }
}

/// Python `max(a, b)` (b が厳密に大きいときだけ b)。
#[inline]
fn pmax(a: f64, b: f64) -> f64 {
    if b > a {
        b
    } else {
        a
    }
}

/// 能力ランクの倍率 ((2+s)/2、負なら 2/(2-s))。
#[inline]
pub fn rank_mult(stage: i8) -> f64 {
    let s = stage as i32;
    if s >= 0 {
        (2 + s) as f64 / 2.0
    } else {
        2.0 / (2 - s) as f64
    }
}

/// att の技 md が dfn に与える期待ダメージ割合 (bot `damage_fraction`。簡易式・ランク 0・平均乱数・命中率込み)。
pub fn damage_fraction(att: &Pokemon, dfn: &Pokemon, md: &MoveData) -> f64 {
    let power = md.power.unwrap_or(0);
    if power == 0 || md.category == MoveCategory::Status {
        return 0.0;
    }
    let phys = md.category == MoveCategory::Physical;
    let a = att.stats[if phys { ATK } else { SPA }] as i64;
    let d = (dfn.stats[if phys { DEF } else { SPD }] as i64).max(1);
    // Python: 22 * power * a (int) / d / 50 + 2
    let base = (22 * power as i64 * a) as f64 / d as f64 / 50.0 + 2.0;
    let att_types = att.types();
    let stab = if att_types.contains(&md.type_) {
        if att.ability.name().name() == "てきおうりょく" {
            2.0
        } else {
            1.5
        }
    } else {
        1.0
    };
    let dab = dfn.ability.name().name();
    if ABILITY_IMMUNE
        .iter()
        .any(|&(ab, t)| ab == dab && t == md.type_.name())
    {
        return 0.0;
    }
    let eff = type_effectiveness(md.type_, &dfn.types());
    let acc = match md.accuracy {
        Some(a) => a as f64 / 100.0,
        None => 1.0,
    };
    let hits = match md.multi_hit {
        Some(mh) if mh.min != 0 && mh.max != 0 => (mh.min as i32 + mh.max as i32) as f64 / 2.0,
        _ => 1.0,
    };
    base * stab * eff * acc * AVG_ROLL * hits / (dfn.max_hp() as f64).max(1.0)
}

type Row = [f64; 6];

/// 根で前計算する表 (bot `RootTables`)。陣営 0 = 自分 (me)、1 = 相手。添字は手持ち添字。
#[derive(Clone, Debug, PartialEq)]
pub struct RootTables {
    /// 陣営ごとの手持ち添字の並び (選出、見えている分)。
    pub sel: [ArrayVec<u8, 6>; 2],
    /// `dp[s][i][j]`: s の i の最良の物理技が相手の j に与える割合 (相手の選出外は 0)。
    pub dp: [[Row; 6]; 2],
    pub ds: [[Row; 6]; 2],
    pub spe: [Row; 2],
    pub physical: [[bool; 6]; 2],
    pub status_frac: [Row; 2],
    pub rock: [Row; 2],
    pub grounded: [[bool; 6]; 2],
    pub hazard_immune: [[bool; 6]; 2],
    pub poison_immune: [[bool; 6]; 2],
    pub counter: [[bool; 6]; 2],
    pub screen_break: [[bool; 6]; 2],
    /// 陣営 s の席番号 (`seats[0] = me`)。
    pub seats: [u8; 2],
    pub params: FvParams,
}

impl RootTables {
    /// bot `RootTables.build(battle, me, opp, params)`。
    pub fn build(b: &Battle, me: u8, params: FvParams) -> RootTables {
        let seats = [me, 1 - me];
        let teams = [&b.state(seats[0]).team, &b.state(seats[1]).team];
        let mut sel: [ArrayVec<u8, 6>; 2] = Default::default();
        for s in 0..2 {
            for &i in b.state(seats[s]).selected.iter() {
                if (i as usize) < teams[s].len() {
                    sel[s].push(i);
                }
            }
        }
        let mut t = RootTables {
            sel: sel.clone(),
            dp: [[[0.0; 6]; 6]; 2],
            ds: [[[0.0; 6]; 6]; 2],
            spe: [[0.0; 6]; 2],
            physical: [[false; 6]; 2],
            status_frac: [[0.0; 6]; 2],
            rock: [[0.0; 6]; 2],
            grounded: [[false; 6]; 2],
            hazard_immune: [[false; 6]; 2],
            poison_immune: [[false; 6]; 2],
            counter: [[false; 6]; 2],
            screen_break: [[false; 6]; 2],
            seats,
            params,
        };
        for s in 0..2 {
            let o = 1 - s;
            for &i in sel[s].iter() {
                let iu = i as usize;
                let m = &teams[s][iu];
                let moves: ArrayVec<&'static MoveData, 4> =
                    m.moves.iter().map(|sl| sl.id.data()).collect();
                for &j in sel[o].iter() {
                    let tgt = &teams[o][j as usize];
                    let (mut bp, mut bs) = (0.0f64, 0.0f64);
                    for md in moves.iter() {
                        let v = damage_fraction(m, tgt, md);
                        match md.category {
                            MoveCategory::Physical => bp = pmax(bp, v),
                            MoveCategory::Special => bs = pmax(bs, v),
                            MoveCategory::Status => {}
                        }
                    }
                    t.dp[s][iu][j as usize] = bp;
                    t.ds[s][iu][j as usize] = bs;
                }
                t.spe[s][iu] = m.stats[SPE] as f64;
                let n_o = sel[o].len().max(1) as f64;
                let (mut sp, mut ss, mut any_p) = (0.0f64, 0.0f64, false);
                for &j in sel[o].iter() {
                    let (p, q) = (t.dp[s][iu][j as usize], t.ds[s][iu][j as usize]);
                    sp += p;
                    ss += q;
                    any_p |= p != 0.0;
                }
                t.physical[s][iu] = sp / n_o >= ss / n_o && any_p;
                t.status_frac[s][iu] = if moves.is_empty() {
                    0.0
                } else {
                    moves
                        .iter()
                        .filter(|md| md.category == MoveCategory::Status)
                        .count() as f64
                        / moves.len() as f64
                };
                let types = m.types();
                t.rock[s][iu] = type_effectiveness(Type::Rock, &types);
                let ab = m.ability.name().name();
                let item = m.item.name().name();
                t.grounded[s][iu] =
                    !(types.contains(&Type::Flying) || ab == "ふゆう" || item == "ふうせん");
                t.hazard_immune[s][iu] = item == "あつぞこブーツ" || ab == "マジックガード";
                t.poison_immune[s][iu] =
                    types.contains(&Type::Poison) || types.contains(&Type::Steel);
                let has = |names: &[&str]| moves.iter().any(|md| names.contains(&md.id.name()));
                t.counter[s][iu] = has(&COUNTER_MOVES);
                t.screen_break[s][iu] = has(&SCREEN_BREAK_MOVES);
            }
        }
        t
    }
}

/// 陣営の見え方 (bot `_side_view`): 場の個体の添字と、生存個体の HP 割合 (選出順)。
struct View<'a> {
    team: &'a [Pokemon],
    active: Option<u8>,
    hp: ArrayVec<(u8, f64), 6>,
}

impl View<'_> {
    fn hp_of(&self, i: u8) -> f64 {
        self.hp.iter().find(|(k, _)| *k == i).map_or(0.0, |x| x.1)
    }
    fn total(&self) -> f64 {
        self.hp.iter().fold(0.0, |acc, x| acc + x.1)
    }
}

fn side_view<'a>(b: &'a Battle, seat: u8, sel: &[u8]) -> View<'a> {
    let st = b.state(seat);
    let team: &[Pokemon] = &st.team;
    let act = st.active;
    let mut v = View {
        team,
        active: None,
        hp: ArrayVec::new(),
    };
    for &i in sel {
        let m = &team[i as usize];
        if m.hp > 0 {
            v.hp.push((i, m.hp as f64 / m.max_hp() as f64));
            if act == Some(i) {
                v.active = Some(i);
            }
        }
    }
    v
}

/// もうどくの段階 n から t ターン (端数は按分) で受ける割合の和 (bot `_toxic_sum`)。
fn toxic_sum(n: i64, t: f64) -> f64 {
    let mut total = 0.0;
    let mut k: i64 = 0;
    while (k as f64) < t {
        let w = pmin(1.0, t - k as f64);
        total += w * (15.min(n + 1 + k)) as f64 / 16.0;
        k += 1;
    }
    total
}

fn spikes_frac(layers: i8) -> f64 {
    match layers.min(3) {
        1 => 1.0 / 8.0,
        2 => 1.0 / 6.0,
        3 => 1.0 / 4.0,
        _ => 0.25,
    }
}

/// 陣営 s の Φ (得 - 損)。bot `side_value`。
///
/// `terms` には項ごとの寄与 (符号つき: 得 = +、損 = -) を足す ([能力ランク, 状態異常, ねむけ, 設置, 壁, 挑発]。
/// 学習価値関数の特徴量用。返り値の計算には使わない)。
fn side_value(
    b: &Battle,
    s: usize,
    t: &RootTables,
    views: &[View<'_>; 2],
    terms: &mut [f64; 6],
) -> f64 {
    let p = &t.params;
    let o = 1 - s;
    let (team, a, hp) = (views[s].team, views[s].active, &views[s]);
    let (oteam, f, ohp) = (views[o].team, views[o].active, &views[o]);
    if hp.hp.is_empty() {
        return 0.0;
    }
    let h = p.horizon;
    let spd_v = p.speed_value;
    let (dp_s, ds_s, dp_o, ds_o) = (&t.dp[s], &t.ds[s], &t.dp[o], &t.ds[o]);
    let o_alive: ArrayVec<u8, 6> = ohp.hp.iter().map(|x| x.0).collect();
    let cap_o = ohp.total();

    // i (陣営 s) が相手の場の個体 (倒れていれば生存個体の平均) に与える割合
    let out = |tab: &[Row; 6], i: u8| -> f64 {
        let row = &tab[i as usize];
        if let Some(f) = f {
            return row[f as usize];
        }
        if o_alive.is_empty() {
            return 0.0;
        }
        o_alive.iter().fold(0.0, |acc, &j| acc + row[j as usize]) / o_alive.len() as f64
    };
    // 相手の場の個体 (倒れていれば平均) から i が受ける割合
    let inc = |tab: &[Row; 6], i: u8| -> f64 {
        if let Some(f) = f {
            return tab[f as usize][i as usize];
        }
        if o_alive.is_empty() {
            return 0.0;
        }
        o_alive
            .iter()
            .fold(0.0, |acc, &j| acc + tab[j as usize][i as usize])
            / o_alive.len() as f64
    };
    let turns = |i: u8, bench: bool| -> f64 {
        let d = pmax(inc(dp_o, i), inc(ds_o, i));
        let tt = pmin(h, hp.hp_of(i) / pmax(d, EPS));
        if bench {
            tt / 2.0
        } else {
            tt
        }
    };

    // 眠って動けないターン数の上限 (倒されるまで。残り HP の少ない個体を眠らせておく価値を過大に見ない)
    let asleep = |i: u8, n: f64| -> f64 {
        let n = pmin(n, h);
        if p.sleep_hp != 0.0 {
            pmin(n, turns(i, false))
        } else {
            n
        }
    };

    let mut gain = 0.0;
    let mut loss = 0.0;

    // 1. 能力ランク (場の個体)
    if let Some(a) = a {
        if p.boost_w != 0.0 {
            let bo = &team[a as usize].boosts;
            if [ATK, DEF, SPA, SPD, SPE].iter().any(|&k| bo[k] != 0) {
                let t_a = turns(a, false);
                let off = pmax(
                    out(dp_s, a) * (rank_mult(bo[ATK]) - 1.0),
                    out(ds_s, a) * (rank_mult(bo[SPA]) - 1.0),
                ) * t_a;
                let off = pmax(-cap_o, pmin(cap_o, off));
                let (ip, is_) = (inc(dp_o, a), inc(ds_o, a));
                let ha = hp.hp_of(a);
                let dfn =
                    (pmax(ip, is_) - pmax(ip / rank_mult(bo[DEF]), is_ / rank_mult(bo[SPD]))) * t_a;
                let dfn = pmax(-ha, pmin(ha, dfn));
                let mut sp = 0.0;
                if let Some(f) = f {
                    if bo[SPE] != 0 {
                        let s0 = t.spe[s][a as usize];
                        let s1 = s0 * rank_mult(bo[SPE]);
                        let sf = t.spe[o][f as usize] * rank_mult(oteam[f as usize].boosts[SPE]);
                        let hit = pmin(
                            pmax(dp_s[a as usize][f as usize], ds_s[a as usize][f as usize]),
                            ohp.hp_of(f),
                        );
                        if s0 <= sf && sf < s1 {
                            sp = spd_v * hit;
                        } else if s1 <= sf && sf < s0 {
                            sp = -spd_v * hit;
                        }
                    }
                }
                let any_counter = o_alive.iter().any(|&j| t.counter[o][j as usize]);
                let keep = 1.0 - p.counter_disc * if any_counter { 1.0 } else { 0.0 };
                let v = p.boost_w * pmax(0.0, keep) * (off + dfn + sp);
                gain += v;
                terms[0] += v;
            }
        }
    }

    // 2. 状態異常 / 3. ねむけ (生存個体ごと。控えは T を半分)
    let (w_st, w_y) = (p.status_w, p.yawn_w);
    if w_st != 0.0 || w_y != 0.0 {
        for &(i, hh) in hp.hp.iter() {
            let m = &team[i as usize];
            let name = m.ailment.name();
            let bench = Some(i) != a;
            if name != Ailment::None {
                if w_st == 0.0 {
                    continue;
                }
                let tt = turns(i, bench);
                let d_best = pmax(out(dp_s, i), out(ds_s, i));
                let mut v = 0.0;
                match name {
                    Ailment::Poison => v = pmin(hh, tt / 8.0),
                    Ailment::Toxic => v = pmin(hh, toxic_sum(m.ailment.elapsed_turns as i64, tt)),
                    Ailment::Burn => {
                        v = pmin(hh, tt / 16.0);
                        if t.physical[s][i as usize] {
                            v += pmin(cap_o, 0.5 * out(dp_s, i) * tt);
                        }
                    }
                    Ailment::Paralysis => {
                        v = pmin(cap_o, 0.25 * d_best * tt);
                        if let (false, Some(f)) = (bench, f) {
                            let s0 = t.spe[s][i as usize] * rank_mult(m.boosts[SPE]);
                            let sf =
                                t.spe[o][f as usize] * rank_mult(oteam[f as usize].boosts[SPE]);
                            if s0 * 0.5 <= sf && sf < s0 {
                                v += spd_v
                                    * pmin(
                                        pmax(
                                            dp_s[i as usize][f as usize],
                                            ds_s[i as usize][f as usize],
                                        ),
                                        ohp.hp_of(f),
                                    );
                            }
                        }
                    }
                    Ailment::Sleep | Ailment::Freeze => {
                        let r = match (name, m.ailment.count) {
                            (Ailment::Sleep, Some(c)) => c as f64,
                            _ => 2.0,
                        };
                        v = pmin(cap_o, asleep(i, r) * d_best);
                    }
                    _ => {}
                }
                loss += w_st * v;
                terms[1] -= w_st * v;
            } else if w_y != 0.0
                && !bench
                && m.volatiles.iter().any(|x| x.id == Volatile::YawnState)
            {
                let d_best = pmax(out(dp_s, i), out(ds_s, i));
                let v = w_y * p.yawn_stay * pmin(cap_o, asleep(i, 2.0) * d_best);
                loss += v;
                terms[2] -= v;
            }
        }
    }

    // 4. 設置 (陣営 s の場にあるもの = s の損)
    let side = &b.sides[t.seats[s] as usize];
    let cnt = |f: SideField| side.slots[f as usize].count;
    if p.hazard_w != 0.0 {
        let rock_on = cnt(SideField::StealthRock) > 0;
        let spikes = cnt(SideField::Spikes);
        let tspikes = cnt(SideField::ToxicSpikes);
        if rock_on || spikes != 0 || tspikes != 0 {
            let e_sw = p.hazard_switches;
            let mut hz = 0.0;
            for &(i, hh) in hp.hp.iter() {
                let iu = i as usize;
                if t.hazard_immune[s][iu] {
                    continue;
                }
                let e = e_sw
                    * if Some(i) == a {
                        ACTIVE_HAZARD_SHARE
                    } else {
                        1.0
                    };
                let mut v = 0.0;
                if rock_on {
                    v += pmin(hh, t.rock[s][iu] / 8.0);
                }
                if t.grounded[s][iu] {
                    if spikes != 0 {
                        v += pmin(hh, spikes_frac(spikes));
                    }
                    if tspikes != 0
                        && !t.poison_immune[s][iu]
                        && team[iu].ailment.name() == Ailment::None
                    {
                        let tt = h / 2.0;
                        v += pmin(
                            hh,
                            if tspikes == 1 {
                                tt / 8.0
                            } else {
                                toxic_sum(0, tt)
                            },
                        );
                    }
                }
                hz += pmin(hh, v) * e;
            }
            loss += p.hazard_w * hz;
            terms[3] -= p.hazard_w * hz;
        }
    }

    // 5. 壁 (陣営 s の場にあるもの = s の得)
    if p.screen_w != 0.0 && !o_alive.is_empty() {
        let (c_r, c_l, c_a) = (
            cnt(SideField::Reflect),
            cnt(SideField::LightScreen),
            cnt(SideField::AuroraVeil),
        );
        if c_r != 0 || c_l != 0 || c_a != 0 {
            let defs: ArrayVec<u8, 6> = match a {
                Some(a) => std::iter::once(a).collect(),
                None => hp.hp.iter().map(|x| x.0).collect(),
            };
            let nd = defs.len() as f64;
            let ip = defs.iter().fold(0.0, |acc, &i| acc + inc(dp_o, i)) / nd;
            let is_ = defs.iter().fold(0.0, |acc, &i| acc + inc(ds_o, i)) / nd;
            let mut v = 0.0;
            if c_a != 0 {
                v = pmin(c_a as f64, h) * 0.5 * pmax(ip, is_);
            } else {
                if c_r != 0 {
                    v += pmin(c_r as f64, h) * 0.5 * ip;
                }
                if c_l != 0 {
                    v += pmin(c_l as f64, h) * 0.5 * is_;
                }
            }
            if o_alive.iter().any(|&j| t.screen_break[o][j as usize]) {
                v *= 0.5;
            }
            let v = p.screen_w * pmin(hp.total(), v);
            gain += v;
            terms[4] += v;
        }
    }

    // 6. 挑発 (陣営 s の場の個体にかかっているもの = s の損)
    if let (true, Some(a)) = (p.taunt_w != 0.0, a) {
        if let Some(vol) = team[a as usize]
            .volatiles
            .iter()
            .find(|x| x.id == Volatile::Taunt)
        {
            let c = vol.count.map_or(3.0, |c| c as f64);
            let v = p.taunt_w * pmin(c, h) * TAUNT_UNIT * t.status_frac[s][a as usize];
            loss += v;
            terms[5] -= v;
        }
    }

    // 7. 生存数
    if p.alive_w != 0.0 {
        gain += p.alive_w * hp.hp.len() as f64;
    }
    gain - loss
}

/// Φ(自分) - Φ(相手) (bot `future_value`)。`t` は根の盤面で作った表 (`t.seats[0]` = 自分)。
pub fn future_value(b: &Battle, t: &RootTables) -> f64 {
    future_value_terms(b, t).0
}

/// [`future_value`] と、陣営ごと (0 = 自分) の項別の寄与。
pub fn future_value_terms(b: &Battle, t: &RootTables) -> (f64, [[f64; 6]; 2]) {
    let views = [
        side_view(b, t.seats[0], &t.sel[0]),
        side_view(b, t.seats[1], &t.sel[1]),
    ];
    let mut terms = [[0.0; 6]; 2];
    let [t0, t1] = &mut terms;
    let v = side_value(b, 0, t, &views, t0) - side_value(b, 1, t, &views, t1);
    (v, terms)
}

/// 探索で使う Φ の文脈 (根の表・重み・根の Φ)。
#[derive(Clone, Debug)]
pub struct FvCtx {
    pub tables: RootTables,
    pub w: f64,
    /// 根の Φ(自分) - Φ(相手) (同点の決め手 E 用の増分の基準)。
    pub root: f64,
}

impl FvCtx {
    /// 根の盤面 (観測) から作る。
    pub fn new(root: &Battle, me: u8, w: f64, params: FvParams) -> FvCtx {
        let tables = RootTables::build(root, me, params);
        let r = future_value(root, &tables);
        FvCtx { tables, w, root: r }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rank_mult_values() {
        assert_eq!(rank_mult(0), 1.0);
        assert_eq!(rank_mult(2), 2.0);
        assert_eq!(rank_mult(-1), 2.0 / 3.0);
        assert_eq!(rank_mult(6), 4.0);
    }

    #[test]
    fn toxic_sum_matches_python() {
        // Python: _toxic_sum(0, 1.5) = 1*1/16 + 0.5*2/16
        assert_eq!(toxic_sum(0, 1.5), 1.0 * 1.0 / 16.0 + 0.5 * 2.0 / 16.0);
        assert_eq!(toxic_sum(14, 2.0), 15.0 / 16.0 + 15.0 / 16.0);
        assert_eq!(toxic_sum(0, 0.0), 0.0);
    }

    #[test]
    fn python_min_max_prefer_first() {
        assert!(pmin(0.0, -0.0).is_sign_positive());
        assert!(pmax(-0.0, 0.0).is_sign_negative());
        assert_eq!(pmin(2.0, 1.0), 1.0);
        assert_eq!(pmax(1.0, 2.0), 2.0);
    }

    #[test]
    fn params_set_by_name() {
        let mut p = FvParams::default();
        for k in FV_KEYS {
            assert!(p.set(k, 7.0), "{k}");
        }
        assert!(!p.set("FV_W", 1.0));
        assert_eq!(p.horizon, 7.0);
        assert_eq!(p.alive_w, 7.0);
    }
}
