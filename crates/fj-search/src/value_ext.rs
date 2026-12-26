//! 価値関数の特徴量の版 2 で、版 1 ([`value_net::SIDE_FEATURES`]) の後ろに足す分。
//!
//! 版 1 は「何が付いているか」だけで「あと何ターンか」を持たないので、ターンを稼ぐ価値を表せない。ここでは
//! - 場の個体の残りターン (ほろび・アンコール・バインド など)、まもる系の連続使用、選べる技
//! - 次のターン終了時の HP の増減 (どく・やけど・回復・天候 など。もうどく は段階どおり)
//! - 天候・フィールド・トリックルームの残りターンと、それが今あることで対面表がどれだけ良くなっているか
//!
//! を、エンジンの規則から機械的に求める。種族名や、手で決めた評価の重みは使わない (重みは学習で決まる)。
//!
//! [`value_net::SIDE_FEATURES`]: crate::value_net::SIDE_FEATURES

use fj_core::fj_data::{
    Ability, Ailment, GlobalField, HandlerFn, Item, Move, MoveCategory, MoveFlag, SideField,
    Terrain, Type, Volatile, Weather,
};
use fj_core::{Battle, Pokemon};

use crate::future_value::RootTables;
use crate::value_net::{dmg_slots, edge, move_type, speed, Ctx, Mid};

/// 足す特徴量の数。
pub const N_EXT: usize = EXT_FEATURES.len();

/// 足す特徴量の名前 (並び = 版 1 の後ろの添字)。a_ は場の個体 (居なければ 0)、`*_turns` は残りターン。
pub const EXT_FEATURES: [&str; 31] = [
    // ほろびのうた: 倒れるまでのターン終了の回数 (1 / 2 / 3 以上。付与直後の 4 は 3 以上に入る。
    // 使ったターンの終了で 3 になるので、ターンの境目では 3・2・1)
    "a_perish1",
    "a_perish2",
    "a_perish3",
    // まもる系: 選べる技に有る / 直前に成功したので次は必ず失敗する
    "a_protect",
    "a_protect_spent",
    // 封じの残り (ちょうはつ の残りは版 1 の phi_taunt に入っている)
    "a_encore_turns",
    "a_disable_turns",
    "a_healblock_turns",
    "a_throat_turns",
    "a_bind_turns",
    // 選べる技の割合と、選べない技のせいで下がっている最良のダメージ割合 (版 1 の a_dmg は選べない技も数える)
    "a_open",
    "a_dmg_sealed",
    // ねむり・こおり の経過
    "a_slp_elapsed",
    // 次のターン終了時の HP の増減 (最大 HP 比。残り HP と満タンで頭打ち) と、減る分が残り HP に占める割合
    "a_eot",
    "a_eot_life",
    // 予約された回復とダメージ (最大 HP 比)、ダメージまでのターン
    "wish",
    "future_hit",
    "future_turns",
    // 天候: 残り、有ることでの対面の値の差 x 残り (場の個体どうし / 全体の平均)、残りの間の HP の増減 (場の個体 / 陣営の平均)
    "wx_turns",
    "a_wx_gain",
    "wx_gain_mean",
    "a_wx_chip",
    "wx_chip_mean",
    // フィールド: 同じ
    "tt_turns",
    "a_tt_gain",
    "tt_gain_mean",
    "a_tt_chip",
    "tt_chip_mean",
    // トリックルーム: 同じ (HP の増減は無い)
    "tr_turns",
    "a_tr_gain",
    "tr_gain_mean",
];

type Table = [[f64; 3]; 3];

/// 場の効果の 1 種類 (天候・フィールド・トリックルーム) の残りと、有ることでの対面表の差 (陣営 0 から見た値)。
#[derive(Clone, Copy, Default)]
struct Gain {
    turns: f64,
    active: f64,
    mean: f64,
}

/// 両陣営に共通の前計算。
pub(crate) struct Shared {
    weather: Weather,
    terrain: Terrain,
    /// 残りの間に天候・フィールドの HP の増減が起きる回数 (天候は減ってから、フィールドは減る前に働く)。
    chips: (f64, f64),
    gains: [Gain; 3],
}

fn has_vol(m: &Pokemon, v: Volatile) -> bool {
    m.volatiles.iter().any(|w| w.id == v)
}

/// 揮発状態の残りターン (無ければ 0)。
fn vol_turns(m: &Pokemon, v: Volatile) -> f64 {
    m.volatiles
        .iter()
        .find(|w| w.id == v)
        .and_then(|w| w.count)
        .map_or(0.0, |c| c.max(0) as f64)
}

/// 個体に働く天候 (ばんのうがさ は晴れ・雨を受けない)。
fn weather_for(m: &Pokemon, w: Weather) -> Weather {
    if w != Weather::Sandstorm && w != Weather::Snow && m.item.name() == Item::UtilityUmbrella {
        Weather::None
    } else {
        w
    }
}

fn grounded(b: &Battle, m: &Pokemon, active: bool) -> bool {
    let vol = |v| active && has_vol(m, v);
    if b.global.slots[GlobalField::Gravity as usize].is_active()
        || m.item.name() == Item::IronBall
        || vol(Volatile::SmackDown)
        || vol(Volatile::Ingrain)
    {
        return true;
    }
    !(m.has_type(Type::Flying)
        || m.ability.name() == Ability::Levitate
        || m.item.name() == Item::AirBalloon
        || vol(Volatile::MagnetRise))
}

/// 天候による、技のダメージの倍率。
fn weather_mult(w: Weather, att: &Pokemon, dfn: &Pokemon, mv: Move, ty: Type, phys: bool) -> f64 {
    let (wa, wd) = (weather_for(att, w), weather_for(dfn, w));
    let mut f = match (wd, ty) {
        (Weather::DesolateLand, Type::Water) | (Weather::PrimordialSea, Type::Fire) => 0.0,
        (Weather::Sun | Weather::DesolateLand, Type::Fire)
        | (Weather::Rain | Weather::PrimordialSea, Type::Water) => 1.5,
        (Weather::Sun, Type::Water) | (Weather::Rain, Type::Fire) => 0.5,
        (Weather::Sandstorm, _) if !phys && dfn.has_type(Type::Rock) => 1.0 / 1.5,
        (Weather::Snow, _) if phys && dfn.has_type(Type::Ice) => 1.0 / 1.5,
        _ => 1.0,
    };
    let acc = mv.data().accuracy.map_or(1.0, |a| a as f64 / 100.0);
    f *= match (mv, wd) {
        (Move::Thunder | Move::Hurricane, Weather::Rain | Weather::PrimordialSea)
        | (Move::Blizzard, Weather::Snow) => 1.0 / acc,
        (Move::Thunder | Move::Hurricane, Weather::Sun | Weather::DesolateLand) => 0.5 / acc,
        _ => 1.0,
    };
    f * match (att.ability.name(), wa) {
        (Ability::SolarPower, Weather::Sun | Weather::DesolateLand) if !phys => 1.5,
        (Ability::SandForce, Weather::Sandstorm)
            if matches!(ty, Type::Rock | Type::Ground | Type::Steel) =>
        {
            1.3
        }
        _ => 1.0,
    }
}

/// フィールドによる、技のダメージの倍率。`ga` / `gd` = 使う側・受ける側が接地しているか。
fn terrain_mult(
    t: Terrain,
    dfn: &Pokemon,
    (ga, gd): (bool, bool),
    mv: Move,
    ty: Type,
    phys: bool,
) -> f64 {
    let up = match t {
        Terrain::ElectricTerrain => Type::Electric,
        Terrain::GrassyTerrain => Type::Grass,
        Terrain::PsychicTerrain => Type::Psychic,
        Terrain::MistyTerrain => return if gd && ty == Type::Dragon { 0.5 } else { 1.0 },
        Terrain::None => return 1.0,
    };
    let mut f = if ga && ty == up { 1.3 } else { 1.0 };
    if t == Terrain::GrassyTerrain {
        if gd && matches!(mv, Move::Earthquake | Move::Bulldoze) {
            f *= 0.5;
        }
        if phys && dfn.ability.name() == Ability::GrassPelt {
            f /= 1.5;
        }
    }
    f
}

/// 天候による 1 回あたりの HP の増減 (最大 HP 比)。
fn weather_chip(m: &Pokemon, w: Weather) -> f64 {
    let ab = m.ability.name();
    match (weather_for(m, w), ab) {
        (Weather::Sandstorm, _) => {
            let free = matches!(
                ab,
                Ability::SandRush
                    | Ability::SandVeil
                    | Ability::SandForce
                    | Ability::Overcoat
                    | Ability::MagicGuard
            ) || m.item.name() == Item::SafetyGoggles
                || m.types()
                    .iter()
                    .any(|t| matches!(t, Type::Rock | Type::Ground | Type::Steel));
            if free {
                0.0
            } else {
                -1.0 / 16.0
            }
        }
        (Weather::Rain | Weather::PrimordialSea, Ability::RainDish)
        | (Weather::Snow, Ability::IceBody) => 1.0 / 16.0,
        (Weather::Rain | Weather::PrimordialSea, Ability::DrySkin) => 1.0 / 8.0,
        (Weather::Sun | Weather::DesolateLand, Ability::DrySkin | Ability::SolarPower) => {
            -1.0 / 8.0
        }
        _ => 0.0,
    }
}

fn terrain_chip(b: &Battle, m: &Pokemon, active: bool, t: Terrain) -> f64 {
    if t == Terrain::GrassyTerrain && grounded(b, m, active) {
        1.0 / 16.0
    } else {
        0.0
    }
}

/// 場の個体 `m` の、次のターン終了時の HP の増減 (最大 HP 比。頭打ちの前)。`foe` = 相手の場の個体。
fn end_of_turn(b: &Battle, sh: &Shared, m: &Pokemon, foe: Option<&Pokemon>) -> f64 {
    let (ab, item) = (m.ability.name(), m.item.name());
    let (mut up, mut down) = (0.0, 0.0);
    let mut add = |v: f64| {
        if v > 0.0 {
            up += v
        } else {
            down -= v
        }
    };
    if sh.chips.0 >= 1.0 {
        add(weather_chip(m, sh.weather));
    }
    add(terrain_chip(b, m, true, sh.terrain));
    let step = (1 + m.ailment.elapsed_turns).min(15) as f64 / 16.0;
    match m.ailment.name() {
        Ailment::Poison | Ailment::Toxic if ab == Ability::PoisonHeal => add(1.0 / 8.0),
        Ailment::Poison => add(-1.0 / 8.0),
        Ailment::Toxic => add(-step),
        Ailment::Burn if ab == Ability::Heatproof => add(-1.0 / 32.0),
        Ailment::Burn => add(-1.0 / 16.0),
        Ailment::Sleep if foe.is_some_and(|f| f.ability.name() == Ability::BadDreams) => {
            add(-1.0 / 8.0)
        }
        _ => {}
    }
    match item {
        Item::Leftovers => add(1.0 / 16.0),
        Item::BlackSludge if m.has_type(Type::Poison) => add(1.0 / 16.0),
        Item::BlackSludge | Item::StickyBarb => add(-1.0 / 8.0),
        _ => {}
    }
    let root = |m: &Pokemon| {
        if m.item.name() == Item::BigRoot {
            1.3
        } else {
            1.0
        }
    };
    for v in m.volatiles.iter() {
        match v.id {
            Volatile::AquaRing | Volatile::Ingrain => add(root(m) / 16.0),
            Volatile::LeechSeed if foe.is_some() => add(-1.0 / 8.0),
            Volatile::Curse => add(-1.0 / 4.0),
            Volatile::SaltCure if m.has_type(Type::Water) || m.has_type(Type::Steel) => {
                add(-1.0 / 8.0)
            }
            Volatile::SaltCure => add(-1.0 / 16.0),
            // 残りを減らしてから働くので、最後の 1 ターンは減らない
            Volatile::PartiallyTrapped if v.count.is_none_or(|c| c > 1) => {
                add(-v.bind_damage_ratio)
            }
            _ => {}
        }
    }
    // 相手に付けた やどりぎのタネ
    if let Some(f) = foe.filter(|f| {
        has_vol(f, Volatile::LeechSeed) && f.ability.name() != Ability::MagicGuard && f.hp > 0
    }) {
        let v = f.max_hp() as f64 / 8.0 * root(m) / (m.max_hp() as f64).max(1.0);
        add(if f.ability.name() == Ability::LiquidOoze {
            -v
        } else {
            v
        });
    }
    if has_vol(m, Volatile::HealBlock) {
        up = 0.0;
    }
    if ab == Ability::MagicGuard {
        down = 0.0;
    }
    up - down
}

/// 場の個体が選べる技 (PP・封じ・固定)。エンジンの ON_MODIFY_COMMAND_OPTIONS と同じ規則。
fn selectable(m: &Pokemon) -> [bool; 4] {
    let mut ok = [false; 4];
    for (o, sl) in ok.iter_mut().zip(m.moves.iter()) {
        *o = sl.pp > 0;
    }
    let mut keep = |f: &dyn Fn(&fj_core::MoveSlot) -> bool| {
        for (o, sl) in ok.iter_mut().zip(m.moves.iter()) {
            *o &= f(sl);
        }
    };
    let last = m.last_move.as_ref().map(|l| l.id);
    for v in m.volatiles.iter() {
        match v.id {
            Volatile::ChoiceLock if !m.item.enabled() => {}
            Volatile::ChoiceLock | Volatile::GorillaTactics | Volatile::Encore => {
                keep(&|s| Some(s.id) == v.move_name)
            }
            Volatile::Disable => keep(&|s| Some(s.id) != v.move_name),
            Volatile::Torment => keep(&|s| Some(s.id) != last),
            Volatile::Taunt => keep(&|s| s.category != MoveCategory::Status),
            Volatile::HealBlock => keep(&|s| !s.id.data().has_flag(MoveFlag::Heal)),
            Volatile::ThroatChop => keep(&|s| !s.id.data().has_flag(MoveFlag::Sound)),
            Volatile::GigatonHammer => keep(&|s| s.id != Move::GigatonHammer),
            Volatile::BloodMoon => keep(&|s| s.id != Move::BloodMoon),
            Volatile::Recharge => keep(&|_| false),
            id if id
                .data()
                .handlers
                .iter()
                .any(|h| h.func == HandlerFn::VolForceCommand) =>
            {
                keep(&|s| Some(s.id) == v.move_name.or(last))
            }
            _ => {}
        }
    }
    if m.item.name() == Item::AssaultVest {
        keep(&|s| s.category != MoveCategory::Status);
    }
    ok
}

/// 両陣営に共通の前計算。天候もフィールドも無ければダメージ表は計算し直さない。
pub(crate) fn shared(b: &Battle, t: &RootTables, m: &Mid) -> Shared {
    let on = |s: usize, i: u8| m.act[s] == Some(i);
    let mon = |s: usize, k: usize| &m.teams[s][m.idx[s][k] as usize];
    let raw = b.raw_weather();
    let blocked = (0..2).any(|s| {
        m.has_active(s)
            && matches!(
                mon(s, 0).ability.name(),
                Ability::CloudNine | Ability::AirLock
            )
    });
    let weather = if blocked || raw == Weather::DeltaStream {
        Weather::None
    } else {
        raw
    };
    let terrain = b.terrain();
    // 強い天候は数えて減らない (常に count 1) ので、ふつうの天候の最大と同じに扱う
    let wx_turns = match weather {
        Weather::None => 0.0,
        Weather::DesolateLand | Weather::PrimordialSea => 5.0,
        w => b.weather.slots[w as usize].count.max(0) as f64,
    };
    let strong = matches!(weather, Weather::DesolateLand | Weather::PrimordialSea);
    let tt_turns = match terrain {
        Terrain::None => 0.0,
        x => b.terrain.slots[x as usize].count.max(0) as f64,
    };
    let tr_turns = b.global.slots[GlobalField::TrickRoom as usize].count.max(0) as f64;
    let mut sh = Shared {
        weather,
        terrain,
        chips: (
            if strong {
                5.0
            } else {
                (wx_turns - 1.0).max(0.0)
            },
            tt_turns,
        ),
        gains: Default::default(),
    };
    sh.gains[0].turns = wx_turns;
    sh.gains[1].turns = tt_turns;
    sh.gains[2].turns = tr_turns;
    let (n0, n1) = (m.idx[0].len(), m.idx[1].len());
    let field = weather != Weather::None || terrain != Terrain::None;
    if n0 == 0 || n1 == 0 || !(field || m.trick) {
        return sh;
    }

    // d[表][陣営][攻撃側][受ける側]。表 0 = 今の場、1 = 天候なし、2 = フィールドなし
    let mut d = [[[[0.0f64; 3]; 3]; 2]; 3];
    if field {
        for s in 0..2 {
            for i in 0..m.idx[s].len() {
                for j in 0..m.idx[1 - s].len() {
                    let (a, f) = (mon(s, i), mon(1 - s, j));
                    let (aa, fa) = (on(s, m.idx[s][i]), on(1 - s, m.idx[1 - s][j]));
                    let g = (grounded(b, a, aa), grounded(b, f, fa));
                    let c = Ctx {
                        att_active: aa,
                        def_active: fa,
                        weather: Weather::None,
                        screen: m.screens[1 - s],
                    };
                    let mut best = [0.0f64; 3];
                    dmg_slots(a, f, &c, |k, v, _| {
                        let id = a.moves[k].id;
                        let md = id.data();
                        let phys = md.category == MoveCategory::Physical;
                        let ty = move_type(a.ability.name(), md.type_).0;
                        let w = weather_mult(weather, a, f, id, ty, phys);
                        let t = terrain_mult(terrain, f, g, id, ty, phys);
                        for (x, y) in best.iter_mut().zip([v * w * t, v * t, v * w]) {
                            *x = x.max(y);
                        }
                    });
                    for q in 0..3 {
                        d[q][s][i][j] = best[q];
                    }
                }
            }
        }
    } else {
        for s in 0..2 {
            for i in 0..3 {
                for j in 0..3 {
                    d[0][s][i][j] = m.d[s][i][j].0;
                }
            }
        }
    }
    // spd[天候あり][フィールドあり][陣営][個体]
    let mut spd = [[[[0.0f64; 3]; 2]; 2]; 2];
    for s in 0..2 {
        let tail = b.sides[t.seats[s] as usize].slots[SideField::Tailwind as usize].count > 0;
        for k in 0..m.idx[s].len() {
            let p = mon(s, k);
            let act = on(s, m.idx[s][k]);
            let w = match weather_for(p, weather) {
                Weather::DesolateLand => Weather::Sun,
                Weather::PrimordialSea => Weather::Rain,
                w => w,
            };
            let surf =
                terrain == Terrain::ElectricTerrain && p.ability.name() == Ability::SurgeSurfer;
            for (q, w) in [Weather::None, w].into_iter().enumerate() {
                let v = speed(p, act, w, tail);
                spd[q][0][s][k] = v;
                spd[q][1][s][k] = if surf { v * 2.0 } else { v };
            }
        }
    }
    let table = |d: &[Table; 2], v: &[[f64; 3]; 2], trick: bool| -> Table {
        let mut e = [[0.0; 3]; 3];
        for i in 0..n0 {
            for j in 0..n1 {
                let (a, c) = (v[0][i], v[1][j]);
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
                e[i][j] = edge(&m.units[0][i], &m.units[1][j], d[0][i][j], d[1][j][i], f);
            }
        }
        e
    };
    let now = table(&d[0], &spd[1][1], m.trick);
    let both = m.has_active(0) && m.has_active(1);
    let mut set = |q: usize, without: Table| {
        let g = &mut sh.gains[q];
        let mut sum = 0.0;
        for i in 0..n0 {
            for j in 0..n1 {
                sum += now[i][j] - without[i][j];
            }
        }
        g.mean = sum / (n0 * n1) as f64;
        if both {
            g.active = now[0][0] - without[0][0];
        }
    };
    if weather != Weather::None {
        set(0, table(&d[1], &spd[0][1], m.trick));
    }
    if terrain != Terrain::None {
        set(1, table(&d[2], &spd[1][0], m.trick));
    }
    if m.trick {
        set(2, table(&d[0], &spd[1][1], false));
    }
    sh
}

/// 陣営 `s` の足す分。
pub(crate) fn side(b: &Battle, t: &RootTables, m: &Mid, sh: &Shared, s: usize) -> [f32; N_EXT] {
    let mut x = [0.0f32; N_EXT];
    let mut k = 0usize;
    let mut put = |v: f64| {
        x[k] = v as f32;
        k += 1;
    };
    let flag = |c: bool| if c { 1.0 } else { 0.0 };
    let o = 1 - s;
    let mon = |s: usize, k: usize| &m.teams[s][m.idx[s][k] as usize];
    let foe = m.has_active(o).then(|| mon(o, 0));
    let me = m.has_active(s).then(|| mon(s, 0));
    if let Some(p) = me {
        let u = &m.units[s][0];
        let perish = p
            .volatiles
            .iter()
            .find(|v| v.id == Volatile::PerishSong)
            .map(|v| v.count.unwrap_or(1));
        put(flag(perish.is_some_and(|c| c <= 1)));
        put(flag(perish == Some(2)));
        put(flag(perish.is_some_and(|c| c >= 3)));
        let open = selectable(p);
        let protects = |id: Move| id.data().has_flag(MoveFlag::Protect);
        put(flag(
            p.moves.iter().zip(open).any(|(q, on)| on && protects(q.id)),
        ));
        put(flag(
            p.last_move.as_ref().is_some_and(|l| protects(l.id))
                && !p.mem_switch.failed_or_immobile,
        ));
        for v in [
            Volatile::Encore,
            Volatile::Disable,
            Volatile::HealBlock,
            Volatile::ThroatChop,
            Volatile::PartiallyTrapped,
        ] {
            put(vol_turns(p, v).min(8.0) / 4.0);
        }
        let n_open = open.iter().filter(|&&q| q).count();
        put(n_open as f64 / p.moves.len().max(1) as f64);
        put(match foe {
            Some(f) if n_open < p.moves.len() => {
                let c = Ctx {
                    att_active: true,
                    def_active: true,
                    weather: b.raw_weather_id(),
                    screen: m.screens[o],
                };
                let mut best = 0.0f64;
                dmg_slots(p, f, &c, |k, v, _| {
                    if open[k] {
                        best = best.max(v);
                    }
                });
                m.d[s][0][0].0.min(1.5) - best.min(1.5)
            }
            _ => 0.0,
        });
        put(if matches!(u.ail, Ailment::Sleep | Ailment::Freeze) {
            p.ailment.elapsed_turns.min(4) as f64 / 4.0
        } else {
            0.0
        });
        let e = end_of_turn(b, sh, p, foe).clamp(-u.hp, 1.0 - u.hp);
        put(e);
        put((-e / u.hp).max(0.0));
    } else {
        for _ in 0..15 {
            put(0.0);
        }
    }
    // 予約された回復・ダメージは、その時に場に居る個体が受ける (今の場の個体、居なければ次の生存個体の最大 HP で割る)
    let side = &b.sides[t.seats[s] as usize];
    let max = if m.idx[s].is_empty() {
        1.0
    } else {
        (mon(s, 0).max_hp() as f64).max(1.0)
    };
    let slot = |f: SideField| &side.slots[f as usize];
    let wish = slot(SideField::Wish);
    put(if wish.is_active() {
        (wish.heal as f64 / max).min(1.0)
    } else {
        0.0
    });
    let (mut hit, mut turns) = (0.0, 0.0f64);
    for f in [SideField::FutureSight, SideField::DoomDesire] {
        let q = slot(f);
        if q.is_active() {
            hit += q.damage as f64 / max;
            turns = turns.max(q.count as f64);
        }
    }
    put(hit.min(1.5));
    put(turns.min(3.0) / 3.0);
    let sign = if s == 0 { 1.0 } else { -1.0 };
    let n = m.idx[s].len();
    let mean = |f: &dyn Fn(&Pokemon, bool) -> f64| {
        (0..n)
            .map(|k| f(mon(s, k), k == 0 && me.is_some()))
            .sum::<f64>()
            / n.max(1) as f64
    };
    for (q, g) in sh.gains.iter().enumerate() {
        let w = g.turns / 5.0;
        put(w);
        put(sign * g.active * w);
        put(sign * g.mean * w);
        let (cw, ct) = sh.chips;
        match q {
            0 => {
                put(me.map_or(0.0, |p| weather_chip(p, sh.weather)) * cw);
                put(mean(&|p, _| weather_chip(p, sh.weather)) * cw);
            }
            1 => {
                put(me.map_or(0.0, |p| terrain_chip(b, p, true, sh.terrain)) * ct);
                put(mean(&|p, a| terrain_chip(b, p, a, sh.terrain)) * ct);
            }
            _ => {}
        }
    }
    debug_assert_eq!(k, N_EXT);
    x
}

#[cfg(test)]
mod tests {
    use fj_core::fj_data::Species;
    use fj_core::{BattleOption, Command, LastMove, PokemonBuild, VolatileInit, VolatileState};

    use super::*;
    use crate::future_value::{future_value_terms, FvParams};
    use crate::value_net::{features, features_v2, SideX2, Version, N_SIDE};

    struct M(
        &'static str,
        &'static str,
        &'static str,
        &'static [&'static str],
    );

    fn mon(m: &M) -> Pokemon {
        let mut b = PokemonBuild::new(Species::from_name(m.0).unwrap());
        b.ability = Ability::from_name(m.1).unwrap_or(Ability::None);
        b.item = Item::from_name(m.2).unwrap_or(Item::None);
        b.moves = m.3.iter().map(|m| Move::from_name(m).unwrap()).collect();
        Pokemon::new(&b)
    }

    fn battle(t0: &[M], t1: &[M]) -> Battle {
        let team = |t: &[M]| t.iter().map(mon).collect();
        let n = t0.len() as u8;
        let mut b = Battle::new([team(t0), team(t1)], 1, n, BattleOption::default());
        let sel: Vec<u8> = (0..n).collect();
        b.start([&sel, &sel]);
        b
    }

    /// カビゴン・カイリュー 対 ハッサム・ミミッキュ (どちらの先発も すなあらし を受けるのは カビゴン だけ)。
    fn plain() -> Battle {
        battle(
            &[
                M("カビゴン", "", "", &["のしかかり", "まもる", "はねる"]),
                M("カイリュー", "", "", &["しんそく", "かみなり"]),
            ],
            &[
                M("ハッサム", "", "", &["バレットパンチ", "はねる"]),
                M("ミミッキュ", "", "", &["かげうち", "はねる"]),
            ],
        )
    }

    fn feats(b: &Battle, me: u8) -> [SideX2; 2] {
        let t = RootTables::build(b, me, FvParams::default());
        let phi = future_value_terms(b, &t).1;
        let x = features_v2(b, &t, &phi);
        let old = features(b, &t, &phi);
        for s in 0..2 {
            assert_eq!(x[s][..N_SIDE], old[s][..], "先頭は版 1 と同じ");
            assert!(x[s].iter().all(|v| v.is_finite()));
        }
        x
    }

    fn at(x: &[SideX2; 2], s: usize, n: &str) -> f32 {
        x[s][Version::V2.names().iter().position(|q| *q == n).unwrap()]
    }

    fn vol(b: &mut Battle, s: usize, v: Volatile, count: i16, mv: Option<Move>) {
        let init = VolatileInit {
            count: Some(count),
            move_name: mv,
            ..Default::default()
        };
        let vs = &mut b.states[s].team[0].volatiles;
        vs.retain(|w| w.id != v);
        vs.push(VolatileState::new(v, &init));
    }

    /// 版 1 の部分を変えずに、陣営 `s` の `names` (と両陣営に共通の `*_turns`) の値だけが変わること。
    fn changes(a: &Battle, b: &Battle, s: usize, names: &[&str]) {
        let (x, y) = (feats(a, 0), feats(b, 0));
        for q in 0..2 {
            assert_eq!(x[q][..N_SIDE], y[q][..N_SIDE], "版 1 の部分");
            for n in EXT_FEATURES {
                let same = at(&x, q, n) == at(&y, q, n);
                let shared = ["wx_turns", "tt_turns", "tr_turns"].contains(&n);
                let want = !((q == s || shared) && names.contains(&n));
                assert_eq!(same, want, "{n} 陣営 {q}");
            }
        }
    }

    #[test]
    fn remaining_turns_show_only_in_the_new_part() {
        let with = |v, c, mv| {
            let mut b = plain();
            vol(&mut b, 0, v, c, mv);
            b
        };
        let slam = Some(Move::BodySlam);
        let perish = |c| with(Volatile::PerishSong, c, None);
        changes(&perish(3), &perish(2), 0, &["a_perish3", "a_perish2"]);
        changes(&perish(2), &perish(1), 0, &["a_perish2", "a_perish1"]);
        for (v, name) in [
            (Volatile::Encore, "a_encore_turns"),
            (Volatile::Disable, "a_disable_turns"),
            (Volatile::HealBlock, "a_healblock_turns"),
            (Volatile::ThroatChop, "a_throat_turns"),
            (Volatile::PartiallyTrapped, "a_bind_turns"),
        ] {
            changes(&with(v, 3, slam), &with(v, 2, slam), 0, &[name]);
        }
    }

    /// ほろびのうた を使ってから倒れるまで、残りの 3 個の印が順に立つこと。
    #[test]
    fn perish_song_counts_down_to_the_faint() {
        let mut b = battle(
            &[M("カビゴン", "", "", &["ほろびのうた", "はねる"])],
            &[M("ハッサム", "", "", &["はねる"])],
        );
        let names = ["a_perish1", "a_perish2", "a_perish3"];
        let mut seen = vec![];
        for t in 0..4 {
            let cmd = Command::Move(u8::from(t > 0));
            b.try_step([cmd, Command::Move(0)]).unwrap();
            let x = feats(&b, 0);
            seen.push(names.map(|n| at(&x, 1, n)));
        }
        let on = |q: usize| std::array::from_fn(|i| if i == q { 1.0 } else { 0.0 });
        assert_eq!(seen, [on(2), on(1), on(0), [0.0; 3]]);
        assert_eq!(b.states[1].team[0].hp, 0);
        // 付与直後の 4 も「3 以上」
        let mut b = plain();
        vol(&mut b, 0, Volatile::PerishSong, 4, None);
        assert_eq!(at(&feats(&b, 0), 0, "a_perish3"), 1.0);
    }

    #[test]
    fn protect_state_follows_the_engine() {
        let mut b = plain();
        let x = feats(&b, 0);
        assert_eq!((at(&x, 0, "a_protect"), at(&x, 1, "a_protect")), (1.0, 0.0));
        assert_eq!(at(&x, 0, "a_protect_spent"), 0.0);
        // 成功した まもる の次は失敗する。失敗の次はまた使える
        b.try_step([Command::Move(1), Command::Move(0)]).unwrap();
        assert_eq!(at(&feats(&b, 0), 0, "a_protect_spent"), 1.0);
        assert_eq!(b.states[0].team[0].hp, b.states[0].team[0].max_hp());
        b.try_step([Command::Move(1), Command::Move(0)]).unwrap();
        assert!(b.states[0].team[0].hp < b.states[0].team[0].max_hp());
        assert_eq!(at(&feats(&b, 0), 0, "a_protect_spent"), 0.0);
        // ちょうはつ の間は選べない
        vol(&mut b, 0, Volatile::Taunt, 2, None);
        assert_eq!(at(&feats(&b, 0), 0, "a_protect"), 0.0);
    }

    #[test]
    fn locked_moves_count_as_sealed_damage() {
        let mut b = plain();
        let free = feats(&b, 0);
        assert_eq!(
            (at(&free, 0, "a_open"), at(&free, 0, "a_dmg_sealed")),
            (1.0, 0.0)
        );
        vol(&mut b, 0, Volatile::Encore, 2, Some(Move::Splash));
        let x = feats(&b, 0);
        assert!((at(&x, 0, "a_open") - 1.0 / 3.0).abs() < 1e-6);
        assert_eq!(at(&x, 0, "a_dmg_sealed"), at(&x, 0, "a_dmg"));
        // こだわり: 持ち物が無効なら制限しない (エンジンと同じ)
        vol(&mut b, 1, Volatile::ChoiceLock, 0, Some(Move::Splash));
        assert_eq!(at(&feats(&b, 0), 1, "a_open"), 0.5);
    }

    /// 封じの判定がエンジンの選べる手と一致すること。
    #[test]
    fn selectable_matches_available_commands() {
        let mv = Some(Move::Protect);
        for (v, last) in [
            (Volatile::Taunt, None),
            (Volatile::Encore, None),
            (Volatile::Disable, None),
            (Volatile::ChoiceLock, None),
            (Volatile::Torment, mv),
            (Volatile::HealBlock, None),
            (Volatile::ThroatChop, None),
        ] {
            let mut b = battle(
                &[M(
                    "カビゴン",
                    "",
                    "こだわりハチマキ",
                    &["ハイパーボイス", "まもる", "ねむる", "のしかかり"],
                )],
                &[M("ハッサム", "", "", &["はねる"])],
            );
            b.phase = fj_core::Phase::Action;
            let me = b.active(0).unwrap();
            let init = VolatileInit {
                count: Some(3),
                move_name: mv,
                ..Default::default()
            };
            assert!(b.apply_volatile(me, v, init), "{v:?}");
            b.states[0].team[0].last_move = last.map(|id| LastMove { id, slot: None });
            let cmds = b.available_commands(0);
            let want: [bool; 4] = std::array::from_fn(|i| cmds.contains(&Command::Move(i as u8)));
            assert_eq!(selectable(&b.states[0].team[0]), want, "{v:?}");
            assert_ne!(want, [true; 4]);
        }
    }

    /// `a_eot` が、何も起きない 1 ターンを打ったときの実際の HP の変化と一致すること。
    #[test]
    fn end_of_turn_matches_the_engine() {
        type Setup = fn(&mut Battle);
        let poison: Setup = |b| b.states[0].team[0].ailment = ail(Ailment::Poison, 0);
        let cases: Vec<(&str, &str, &str, &str, Setup)> = vec![
            ("たべのこし", "カビゴン", "", "たべのこし", |_| {}),
            ("ヘドロ", "カビゴン", "", "くろいヘドロ", |_| {}),
            ("どく", "カビゴン", "", "", poison),
            ("どく+たべのこし", "カビゴン", "", "たべのこし", poison),
            ("ポイズンヒール", "カビゴン", "ポイズンヒール", "", poison),
            ("マジックガード", "カビゴン", "マジックガード", "", poison),
            ("もうどく", "カビゴン", "", "", |b| {
                b.states[0].team[0].ailment = ail(Ailment::Toxic, 3)
            }),
            ("やけど", "カビゴン", "", "", |b| {
                b.states[0].team[0].ailment = ail(Ailment::Burn, 0)
            }),
            ("すなあらし", "カビゴン", "", "", |b| {
                b.set_weather(Weather::Sandstorm, 3);
            }),
            (
                "すなあらし (今ターンで終わる)",
                "カビゴン",
                "",
                "",
                |b| {
                    b.set_weather(Weather::Sandstorm, 1);
                },
            ),
            (
                "すなあらし (はがね)",
                "ハガネール",
                "",
                "",
                |b| {
                    b.set_weather(Weather::Sandstorm, 3);
                },
            ),
            (
                "あめうけざら",
                "カビゴン",
                "あめうけざら",
                "",
                |b| {
                    b.set_weather(Weather::Rain, 3);
                },
            ),
            (
                "サンパワー",
                "カビゴン",
                "サンパワー",
                "",
                |b| {
                    b.set_weather(Weather::Sun, 3);
                },
            ),
            ("グラスフィールド", "カビゴン", "", "", |b| {
                b.set_terrain(Terrain::GrassyTerrain, 1);
            }),
            (
                "グラスフィールド (浮いている)",
                "カイリュー",
                "",
                "",
                |b| {
                    b.set_terrain(Terrain::GrassyTerrain, 3);
                },
            ),
            ("しおづけ", "カビゴン", "", "", |b| {
                apply(b, 0, Volatile::SaltCure, 3)
            }),
            ("のろい", "カビゴン", "", "", |b| {
                apply(b, 0, Volatile::Curse, 3)
            }),
            ("バインド", "カビゴン", "", "", |b| {
                apply(b, 0, Volatile::PartiallyTrapped, 3)
            }),
            ("バインド (最後)", "カビゴン", "", "", |b| {
                apply(b, 0, Volatile::PartiallyTrapped, 1)
            }),
            ("やどりぎ", "カビゴン", "", "", |b| {
                apply(b, 0, Volatile::LeechSeed, 3)
            }),
            ("やどりぎで吸う", "カビゴン", "", "", |b| {
                apply(b, 1, Volatile::LeechSeed, 3)
            }),
            (
                "かいふくふうじ",
                "カビゴン",
                "",
                "たべのこし",
                |b| apply(b, 0, Volatile::HealBlock, 3),
            ),
        ];
        for (name, sp, ab, item, setup) in cases {
            let mut b = Battle::new(
                [
                    [mon(&M(sp, ab, item, &["はねる"]))].into_iter().collect(),
                    [mon(&M("ハッサム", "", "", &["はねる"]))]
                        .into_iter()
                        .collect(),
                ],
                1,
                1,
                BattleOption::default(),
            );
            b.start([&[0], &[0]]);
            for st in b.states.iter_mut() {
                let m = &mut st.team[0];
                m.hp = m.max_hp() / 2;
            }
            let hp = b.states[0].team[0].hp as f64;
            setup(&mut b);
            reregister(&mut b);
            let x = feats(&b, 0);
            let max = b.states[0].team[0].max_hp() as f64;
            b.try_step([Command::Move(0), Command::Move(0)]).unwrap();
            let real = (b.states[0].team[0].hp as f64 - hp) / max;
            let got = at(&x, 0, "a_eot") as f64;
            assert!((got - real).abs() < 1.5 / max, "{name}: {got} と {real}");
            let life = at(&x, 0, "a_eot_life") as f64;
            assert!((life - (-got * max / hp).max(0.0)).abs() < 1e-5, "{name}");
        }
    }

    fn ail(a: Ailment, elapsed: u8) -> fj_core::AilmentState {
        let mut s = fj_core::AilmentState::new(a, None);
        s.elapsed_turns = elapsed;
        s
    }

    fn apply(b: &mut Battle, s: u8, v: Volatile, count: i16) {
        let m = b.active(s).unwrap();
        let init = VolatileInit {
            count: Some(count),
            source: b.active(1 - s),
            ..Default::default()
        };
        assert!(b.apply_volatile(m, v, init), "{v:?}");
    }

    /// 直接書き換えた状態異常のハンドラを登録する。
    fn reregister(b: &mut Battle) {
        let a = b.states[0].team[0].ailment;
        if a.id != Ailment::None {
            let m = b.active(0).unwrap();
            b.register_effect(
                fj_core::event::EffectRef::Ailment(a.id),
                true,
                fj_core::Subject::Mon(m),
            );
        }
    }

    #[test]
    fn field_turns_carry_who_gains() {
        // すなあらし: 残りが長いほど、カビゴン の減りが大きい。ハッサム (はがね) は減らず、控えの ミミッキュ は減る
        let sand = |n| {
            let mut b = plain();
            b.set_weather(Weather::Sandstorm, n);
            feats(&b, 0)
        };
        let (x, y) = (sand(4), sand(3));
        for s in 0..2 {
            assert_eq!(x[s][..N_SIDE], y[s][..N_SIDE]);
            assert!(at(&x, s, "wx_turns") > at(&y, s, "wx_turns"));
            assert!(at(&x, s, "wx_chip_mean") < at(&y, s, "wx_chip_mean"));
        }
        assert!(at(&x, 0, "a_wx_chip") < at(&y, 0, "a_wx_chip"));
        assert_eq!(at(&x, 1, "a_wx_chip"), 0.0);
    }

    #[test]
    fn weather_and_terrain_gain_point_to_the_side_they_help() {
        let duel = |mv: &'static [&'static str], ab, item| {
            battle(
                &[M("カビゴン", ab, item, mv)],
                &[M("ハッサム", "", "", &["バレットパンチ"])],
            )
        };
        let gain = |b: &Battle, n: &str| {
            let x = feats(b, 0);
            assert_eq!(at(&x, 0, n), -at(&x, 1, n), "左右で符号だけ逆");
            at(&x, 0, n)
        };
        let wx = |ab, item, w, n| {
            let mut b = duel(&["かえんほうしゃ"], ab, item);
            b.set_weather(w, n);
            gain(&b, "a_wx_gain")
        };
        let sun = wx("", "", Weather::Sun, 4);
        assert!(sun >= 0.0 && wx("", "", Weather::Rain, 4) < 0.0);
        assert!(wx("", "", Weather::Rain, 2) > wx("", "", Weather::Rain, 4));
        assert_eq!(wx("ノーてんき", "", Weather::Rain, 4), 0.0);
        // すいすい: 雨の間だけ先に動ける
        let swim = wx("すいすい", "", Weather::Rain, 4);
        assert!(swim > wx("", "", Weather::Rain, 4));
        let mut b = duel(&["10まんボルト"], "", "");
        b.set_terrain(Terrain::ElectricTerrain, 3);
        assert!(gain(&b, "tt_gain_mean") >= 0.0);
        // トリックルーム: 遅い カビゴン が先に動ける
        let tr = |n| {
            let mut b = duel(&["のしかかり"], "", "");
            b.activate_global(GlobalField::TrickRoom, n);
            gain(&b, "a_tr_gain")
        };
        assert!(tr(4) > tr(2) && tr(2) > 0.0);
    }

    #[test]
    fn seats_are_symmetric() {
        let mut b = plain();
        vol(&mut b, 0, Volatile::PerishSong, 2, None);
        vol(&mut b, 1, Volatile::Taunt, 2, None);
        b.set_weather(Weather::Sandstorm, 3);
        b.set_terrain(Terrain::GrassyTerrain, 2);
        b.activate_global(GlobalField::TrickRoom, 3);
        b.activate_side(1, SideField::Wish, 1);
        b.sides[1].slots[SideField::Wish as usize].heal = 50;
        let (x, y) = (feats(&b, 0), feats(&b, 1));
        assert_eq!(x[0], y[1]);
        assert_eq!(x[1], y[0]);
        assert!(at(&x, 1, "wish") > 0.0 && at(&x, 0, "wish") == 0.0);
    }

    #[test]
    fn reserved_damage_and_sleep_are_seen() {
        let mut b = plain();
        let q = &mut b.sides[0].slots[SideField::FutureSight as usize];
        (q.count, q.damage) = (2, 60);
        b.states[0].team[0].ailment = ail(Ailment::Sleep, 1);
        let x = feats(&b, 0);
        assert!(at(&x, 0, "future_hit") > 0.0);
        assert!((at(&x, 0, "future_turns") - 2.0 / 3.0).abs() < 1e-6);
        assert_eq!(at(&x, 0, "a_slp_elapsed"), 0.25);
        // 場の個体が居なくても落ちない
        b.states[0].team[0].hp = 0;
        assert_eq!(at(&feats(&b, 0), 0, "a_open"), 0.0);
    }
}
