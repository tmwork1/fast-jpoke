//! 致死率計算ハンドラ (Phase 6, jpoke `handlers/lethal.py`)。
//!
//! シグネチャ: `pub fn <名前>(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist`。
//! 呼び出しは `lethal::call_lethal` (LethalFn → 関数の match)。`b` は calc_lethal 内の複製。
//! jpoke どおり、状態異常・揮発状態の付与はマネージャーを通さず直接代入する (ハンドラ登録なし)。

use fj_data::{
    Ability, Ailment, Item, Move, MoveCategory, MoveFlag, Nature, Type, Volatile, Weather,
};

use crate::event::AttackCtx;
use crate::handlers::common::{berry_heal_amount, is_ripen, BerryHeal};
use crate::lethal::{add_dist, DamageFromHp, Dist, LState, LethalCtx};
use crate::py::clamp_stats;
use crate::state::{ActiveMove, AilmentState, Battle, MonRef, Stat, VolatileInit, VolatileState};

// ---- 共通ヘルパ (jpoke `handlers/lethal.py:17-180`) ------------------------------

/// `_damage`: 全状態に固定ダメージ (0 未満にならない)。
fn damage(d: Dist, v: i32) -> Dist {
    d.map_states(|s| LState::new((s.value - v).max(0), s.ability_enabled, s.item_enabled))
}

/// `int(max_hp * r)` の最低 1。
fn ratio_amount(max_hp: u16, r: f64) -> i32 {
    ((max_hp as f64 * r) as i64).max(1) as i32
}

/// `_heal(hp_dist, target, v, r)`: かいふくふうじなら回復しない。r 指定 (非 0) が優先。
fn heal(b: &Battle, d: Dist, target: MonRef, v: i32, r: f64) -> Dist {
    let m = b.mon(target);
    if m.has_volatile(Volatile::HealBlock) {
        return d;
    }
    let max_hp = m.max_hp();
    let amount = if r != 0.0 { ratio_amount(max_hp, r) } else { v };
    add_dist(&d, &Dist::point(amount), None, Some(max_hp as i32))
}

/// `_heal_at_pinch` の `heal_with`。
#[derive(Clone, Copy, PartialEq, Eq)]
enum HealWith {
    Item,
}

/// `_heal_at_pinch`: HP が閾値以下の状態にのみ回復 (きのみ)。
fn heal_at_pinch(
    b: &Battle,
    d: Dist,
    target: MonRef,
    v: i32,
    r: f64,
    threshold_rate: f64,
    heal_with: Option<HealWith>,
    consume: bool,
) -> Dist {
    let m = b.mon(target);
    if m.has_volatile(Volatile::HealBlock) {
        return d;
    }
    let max_hp = m.max_hp() as i32;
    let amount = if r != 0.0 {
        ratio_amount(m.max_hp(), r)
    } else {
        v
    };
    let threshold = ((max_hp as f64 * threshold_rate) as i64).max(1) as i32;
    d.map_states(|s| {
        if heal_with == Some(HealWith::Item) && !s.item_enabled {
            return s;
        }
        if s.value > threshold {
            return s;
        }
        let keep_item = !(heal_with == Some(HealWith::Item) && consume);
        LState::new(
            (s.value + amount).min(max_hp),
            s.ability_enabled,
            s.item_enabled && keep_item,
        )
    })
}

/// `_survive_at_full_hp`: 満タン枝で HP0 になった状態を HP1 に (consume_item=true で item_enabled を落とす)。
fn survive_at_full_hp(d: Dist, consume_item: bool) -> Dist {
    d.map_states(|s| {
        let flag = if consume_item {
            s.item_enabled
        } else {
            s.ability_enabled
        };
        if s.value == 0 && flag {
            LState::new(
                1,
                s.ability_enabled,
                if consume_item { false } else { s.item_enabled },
            )
        } else {
            s
        }
    })
}

/// item_enabled=True の状態を消費済み (False) にする。
fn consume_item_flag(d: Dist) -> Dist {
    d.map_states(|s| LState::new(s.value, s.ability_enabled, false))
}

/// `_is_immune`: タイプ相性 0 倍、またはふしぎなまもりで抜群でない (固定ダメージ技用)。
fn is_immune(b: &mut Battle, c: &LethalCtx) -> bool {
    let data = c.mv.data();
    if data.category == MoveCategory::Status || data.type_ == Type::None {
        return false;
    }
    let mut ctx = AttackCtx::new(c.attacker, Some(c.defender), ActiveMove::temp(c.mv, false));
    ctx.critical = c.critical;
    let m = b.calc_def_type_modifier(&mut ctx);
    if m == 0 {
        return true;
    }
    let ab = &b.mon(c.defender).ability;
    ab.name() == Ability::WonderGuard && ab.enabled() && m <= 4096
}

/// `_zero_damage`: ダメージ分布・満タン用・枝依存関数をまとめて 0 に。
fn zero_damage(c: &mut LethalCtx) {
    c.damage_dist = Dist::point(0);
    c.damage_dist_full = Some(Dist::point(0));
    c.damage_from_hp = None;
}

/// `boosts[stat] = clamp_stats(boosts[stat] + delta)`。
fn boost(b: &mut Battle, mon: MonRef, stat: Stat, delta: i32) {
    let m = b.mon_mut(mon);
    let i = stat.idx();
    m.boosts[i] = clamp_stats(m.boosts[i] as i32 + delta) as i8;
}

/// `mon.ailment = Ailment(name)` (直接代入)。
fn set_ailment(b: &mut Battle, mon: MonRef, a: Ailment) {
    b.mon_mut(mon).ailment = AilmentState::new(a, None);
}

/// `mon.volatiles[name] = Volatile(name, count=count)` (未付与のときのみ呼ぶ, 末尾追加)。
fn add_volatile(b: &mut Battle, mon: MonRef, v: Volatile, count: Option<i16>) {
    let init = VolatileInit {
        count,
        ..VolatileInit::default()
    };
    b.mon_mut(mon).volatiles.push(VolatileState::new(v, &init));
}

/// `mon.volatiles.pop(name, None)` (挿入順を保つ)。
fn pop_volatile(b: &mut Battle, mon: MonRef, v: Volatile) {
    let vs = &mut b.mon_mut(mon).volatiles;
    if let Some(i) = vs.iter().position(|x| x.id == v) {
        vs.remove(i);
    }
}

fn max_hp(b: &Battle, mon: MonRef) -> i32 {
    b.mon(mon).max_hp() as i32
}

// ---- 固定ダメージ技 -------------------------------------------------------------

/// `level_fixed_damage` (ナイトヘッド・ちきゅうなげ): 使用者レベル固定。
pub fn level_fixed_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    c.damage_dist = if is_immune(b, c) {
        Dist::point(0)
    } else {
        Dist::point(b.mon(c.attacker).level as i32)
    };
    d
}

/// `half_damage` (いかりのまえば・カタストロフィ): 枝の HP×1/2 (最低 1)。
pub fn half_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    c.damage_from_hp = Some(if is_immune(b, c) {
        DamageFromHp::Zero
    } else {
        DamageFromHp::Half
    });
    d
}

/// `ohko_damage` (一撃必殺技): 枝の HP そのもの。ぜったいれいど⇔こおりタイプは無効。
pub fn ohko_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    let ice_blocked = c.mv == Move::SheerCold && b.mon(c.defender).has_type(Type::Ice);
    c.damage_from_hp = Some(if ice_blocked || is_immune(b, c) {
        DamageFromHp::Zero
    } else {
        DamageFromHp::Ohko
    });
    d
}

/// `いのちがけ_modify_damage`: 使用者の現在 HP を与え、使用者の HP を 0 に (直接代入)。
pub fn いのちがけ_modify_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    let hp_cost = b.mon(c.attacker).hp as i32;
    b.mon_mut(c.attacker).hp = 0;
    c.damage_dist = if is_immune(b, c) {
        Dist::point(0)
    } else {
        Dist::point(hp_cost)
    };
    d
}

/// `カウンター_modify_damage`: 直近の物理被ダメ×2 (無ければ 0)。
pub fn カウンター_modify_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    let dmg = last_damage(b, c.attacker, Some(MoveCategory::Physical));
    c.damage_dist = if dmg <= 0 || is_immune(b, c) {
        Dist::point(0)
    } else {
        Dist::point(dmg * 2)
    };
    d
}

/// `ミラーコート_modify_damage`: 直近の特殊被ダメ×2 (無ければ 0)。
pub fn ミラーコート_modify_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    let dmg = last_damage(b, c.attacker, Some(MoveCategory::Special));
    c.damage_dist = if dmg <= 0 || is_immune(b, c) {
        Dist::point(0)
    } else {
        Dist::point(dmg * 2)
    };
    d
}

/// `ほうふく_modify_damage`: 直近の被ダメ×1.5 (切り捨て)。
pub fn ほうふく_modify_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    revenge_like(b, c, d)
}

/// `メタルバースト_modify_damage`: ほうふくと同式。
pub fn メタルバースト_modify_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    revenge_like(b, c, d)
}

fn revenge_like(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    let dmg = last_damage(b, c.attacker, None);
    c.damage_dist = if dmg <= 0 || is_immune(b, c) {
        Dist::point(0)
    } else {
        Dist::point((dmg as f64 * 1.5) as i32)
    };
    d
}

/// `last_damage_received` / `last_physical_damage_received` / `last_special_damage_received`。
fn last_damage(b: &Battle, mon: MonRef, cat: Option<MoveCategory>) -> i32 {
    let (dmg, c) = b.mon(mon).mem_turn.last_damage_taken;
    match cat {
        None => dmg as i32,
        Some(k) if c == Some(k) => dmg as i32,
        Some(_) => 0,
    }
}

/// `がむしゃら_modify_damage`: 枝の HP − 攻撃側 HP (最低 0)。
pub fn がむしゃら_modify_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    c.damage_from_hp = Some(if is_immune(b, c) {
        DamageFromHp::Zero
    } else {
        DamageFromHp::Endeavor(b.mon(c.attacker).hp as i32)
    });
    d
}

/// `みねうち_modify_damage`: 通常ダメージを枝の HP-1 でキャップ (遅延参照)。
pub fn みねうち_modify_damage(_b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    c.damage_from_hp = Some(DamageFromHp::FalseSwipe);
    d
}

// ---- 特性 -----------------------------------------------------------------------

/// `アイスボディ_heal`: ゆきで 1/16 回復。
pub fn アイスボディ_heal(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    if b.weather() != Weather::Snow {
        return d;
    }
    heal(b, d, c.defender, 0, 1.0 / 16.0)
}

/// `あめうけざら_heal`: あめ・おおあめで 1/16 回復。
pub fn あめうけざら_heal(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    if !is_rainy(b.weather_for(c.defender)) {
        return d;
    }
    heal(b, d, c.defender, 0, 1.0 / 16.0)
}

fn is_rainy(w: Weather) -> bool {
    matches!(w, Weather::Rain | Weather::PrimordialSea)
}

fn is_sunny(w: Weather) -> bool {
    matches!(w, Weather::Sun | Weather::DesolateLand)
}

/// `かんそうはだ_weather_hp`: 雨 1/8 回復、晴れ 1/8 ダメージ。
pub fn かんそうはだ_weather_hp(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    let w = b.weather_for(c.defender);
    if is_rainy(w) {
        return heal(b, d, c.defender, 0, 1.0 / 8.0);
    }
    if is_sunny(w) {
        return damage(d, (max_hp(b, c.defender) / 8).max(1));
    }
    d
}

/// `サンパワー_take_sun_damage`: 晴れで 1/8 ダメージ。
pub fn サンパワー_take_sun_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    if is_sunny(b.weather_for(c.defender)) {
        return damage(d, (max_hp(b, c.defender) / 8).max(1));
    }
    d
}

/// `がんじょう_survive_lethal`: 満タンから瀕死なら HP1 (何度でも)。
pub fn がんじょう_survive_lethal(_b: &mut Battle, _c: &mut LethalCtx, d: Dist) -> Dist {
    survive_at_full_hp(d, false)
}

/// `じきゅうりょく_boost_def`: 被弾で ぼうぎょ+1。
pub fn じきゅうりょく_boost_def(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    if b.mon(c.defender).boosts[Stat::Def.idx()] >= 6 {
        return d;
    }
    boost(b, c.defender, Stat::Def, 1);
    d
}

/// `ばけのかわ_block_damage`: 攻撃を無効化し、変身解除ダメージ (max_hp/8) を与える。
pub fn ばけのかわ_block_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    if !d.iter().any(|e| e.0.ability_enabled) {
        return d;
    }
    zero_damage(c);
    let dmg = ((max_hp(b, c.defender) as f64 / 8.0) as i64).max(1) as i32;
    d.map_states(|s| {
        if s.ability_enabled {
            LState::new((s.value - dmg).max(0), false, s.item_enabled)
        } else {
            s
        }
    })
}

/// `ポイズンヒール_heal`: どく・もうどくで 1/8 回復。
pub fn ポイズンヒール_heal(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    if !matches!(
        b.mon(c.defender).ailment.name(),
        Ailment::Poison | Ailment::Toxic
    ) {
        return d;
    }
    heal(b, d, c.defender, 0, 1.0 / 8.0)
}

/// `おやこあい_boost_damage`: 単発攻撃技に 2 ヒット目 (1/4, 最低 1) を加算。
pub fn おやこあい_boost_damage(_b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    if matches!(c.mv, Move::Endeavor | Move::FinalGambit | Move::Rollout) {
        return d;
    }
    let data = c.mv.data();
    let max_hits = data.multi_hit.as_ref().map_or(1, |h| h.max);
    if data.category == MoveCategory::Status || max_hits != 1 {
        return d;
    }
    if let Some(orig) = c.damage_from_hp.take() {
        let never_kills = c.mv == Move::FalseSwipe;
        c.damage_from_hp = Some(DamageFromHp::SecondHit(Box::new(orig), never_kills));
        return d;
    }
    c.damage_dist = add_second_hit(&c.damage_dist);
    if let Some(full) = &c.damage_dist_full {
        c.damage_dist_full = Some(add_second_hit(full));
    }
    d
}

/// `_add_second_hit`。
fn add_second_hit(d: &Dist) -> Dist {
    d.map_states(|s| {
        let second = if s.value > 0 {
            s.value.div_euclid(4).max(1)
        } else {
            0
        };
        LState::new(s.value + second, s.ability_enabled, s.item_enabled)
    })
}

// ---- 道具 -----------------------------------------------------------------------

/// `たべのこし_heal`: 1/16 回復。
pub fn たべのこし_heal(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    heal(b, d, c.defender, 0, 1.0 / 16.0)
}

/// `くろいヘドロ_recover_or_damage`: どくタイプは 1/16 回復、それ以外 1/8 ダメージ。
pub fn くろいヘドロ_recover_or_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    if b.mon(c.defender).has_type(Type::Poison) {
        return heal(b, d, c.defender, 0, 1.0 / 16.0);
    }
    let amount = ((max_hp(b, c.defender) as f64 / 8.0) as i64).max(1) as i32;
    damage(d, amount)
}

/// `きあいのタスキ_survive_ohko`: 満タンから瀕死なら HP1 で耐えて消費。
pub fn きあいのタスキ_survive_ohko(_b: &mut Battle, _c: &mut LethalCtx, d: Dist) -> Dist {
    survive_at_full_hp(d, true)
}

fn pinch_berry(b: &mut Battle, c: &mut LethalCtx, d: Dist, v: i32, r: f64, threshold: f64) -> Dist {
    heal_at_pinch(
        b,
        d,
        c.defender,
        v,
        r,
        threshold,
        Some(HealWith::Item),
        true,
    )
}

/// `オボンのみ_heal`: 1/2 以下で 1/4 回復。
pub fn オボンのみ_heal(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    pinch_berry(b, c, d, 0, 1.0 / 4.0, 1.0 / 2.0)
}
/// `オレンのみ_heal`: 1/2 以下で 10 回復。
pub fn オレンのみ_heal(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    pinch_berry(b, c, d, 10, 0.0, 1.0 / 2.0)
}
/// `イアのみ_heal`: 1/4 以下で 1/3 回復。
pub fn イアのみ_heal(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    pinch_berry(b, c, d, 0, 1.0 / 3.0, 1.0 / 4.0)
}
/// `ウイのみ_heal`。
pub fn ウイのみ_heal(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    pinch_berry(b, c, d, 0, 1.0 / 3.0, 1.0 / 4.0)
}
/// `バンジのみ_heal`。
pub fn バンジのみ_heal(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    pinch_berry(b, c, d, 0, 1.0 / 3.0, 1.0 / 4.0)
}
/// `フィラのみ_heal`。
pub fn フィラのみ_heal(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    pinch_berry(b, c, d, 0, 1.0 / 3.0, 1.0 / 4.0)
}
/// `マゴのみ_heal`。
pub fn マゴのみ_heal(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    pinch_berry(b, c, d, 0, 1.0 / 3.0, 1.0 / 4.0)
}

/// アッキのみ / タラプのみ 共通: 分類一致の技を受けた直後にランク+1して消費。
fn rank_berry(b: &mut Battle, c: &mut LethalCtx, d: Dist, cat: MoveCategory, stat: Stat) -> Dist {
    if c.mv.data().category != cat {
        return d;
    }
    if b.mon(c.attacker).ability.name() == Ability::SheerForce
        && c.mv.data().has_flag(MoveFlag::SecondaryEffect)
    {
        return d;
    }
    if !d.iter().any(|e| e.0.item_enabled) {
        return d;
    }
    if b.mon(c.defender).boosts[stat.idx()] >= 6 {
        return d;
    }
    boost(b, c.defender, stat, 1);
    consume_item_flag(d)
}

/// `アッキのみ_boost_def`: 物理技を受けた直後に ぼうぎょ+1 して消費。
pub fn アッキのみ_boost_def(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    rank_berry(b, c, d, MoveCategory::Physical, Stat::Def)
}

/// `タラプのみ_boost_spd`: 特殊技を受けた直後に とくぼう+1 して消費。
pub fn タラプのみ_boost_spd(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    rank_berry(b, c, d, MoveCategory::Special, Stat::Spd)
}

/// `_type_resist_berry`: 半減自体は calc_damages 内。ここでは消費と item_enabled 更新のみ。
fn type_resist_berry(
    b: &mut Battle,
    c: &mut LethalCtx,
    d: Dist,
    ty: Type,
    super_effective_only: bool,
) -> Dist {
    if c.mv.data().type_ != ty {
        return d;
    }
    if super_effective_only && b.dmg.def_type_modifier.unwrap_or(0) <= 4096 {
        return d;
    }
    if !d.iter().any(|e| e.0.item_enabled) {
        return d;
    }
    b.consume_item(c.defender, true);
    consume_item_flag(d)
}

/// 呼び出しは `pub fn 名前(タイプ);` 形式 (gen_core の移植済み判定が `pub fn 名前(` を拾うため)。
macro_rules! resist_berry {
    ($(pub fn $name:ident($ty:ident);)*) => {
        $(
            #[doc = concat!("`", stringify!($name), "`: 効果バツグンの技を半減して消費。")]
            pub fn $name(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
                type_resist_berry(b, c, d, Type::$ty, true)
            }
        )*
    };
}

resist_berry! {
    pub fn イトケのみ_resist_water(Water);
    pub fn ウタンのみ_resist_psychic(Psychic);
    pub fn オッカのみ_resist_fire(Fire);
    pub fn カシブのみ_resist_ghost(Ghost);
    pub fn シュカのみ_resist_ground(Ground);
    pub fn ソクノのみ_resist_electric(Electric);
    pub fn タンガのみ_resist_bug(Bug);
    pub fn ナモのみ_resist_dark(Dark);
    pub fn ハバンのみ_resist_dragon(Dragon);
    pub fn バコウのみ_resist_flying(Flying);
    pub fn ビアーのみ_resist_poison(Poison);
    pub fn ヤチェのみ_resist_ice(Ice);
    pub fn ヨプのみ_resist_fighting(Fighting);
    pub fn ヨロギのみ_resist_rock(Rock);
    pub fn リリバのみ_resist_steel(Steel);
    pub fn リンドのみ_resist_grass(Grass);
    pub fn ロゼルのみ_resist_fairy(Fairy);
}

/// `ホズのみ_resist_normal`: ノーマル技全般を半減して消費 (抜群不要)。
pub fn ホズのみ_resist_normal(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    type_resist_berry(b, c, d, Type::Normal, false)
}

// ---- 技 (命中後のランク変化・状態付与) --------------------------------------------

/// 攻撃側/防御側のランク変化 (追加効果条件付き) をまとめて定義する。
/// 呼び出しは `pub fn 名前(対象, secondary=..., [(ランク, 変化)...]);` 形式 (移植済み判定用)。
macro_rules! stat_move {
    ($($(#[$m:meta])* pub fn $name:ident($who:ident, secondary=$sec:literal, [$(($stat:ident, $delta:expr)),*]);)*) => {
        $(
            $(#[$m])*
            pub fn $name(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
                if $sec && !c.move_secondary {
                    return d;
                }
                let mon = c.$who;
                $( boost(b, mon, Stat::$stat, $delta); )*
                d
            }
        )*
    };
}

stat_move! {
    /// `Gのちから_lower_def`: (追加効果) 防御側 ぼうぎょ-1。
    pub fn Gのちから_lower_def(defender, secondary=true, [(Def, -1)]);
    /// `アシッドボム_reduce_spd`: 防御側 とくぼう-2。
    pub fn アシッドボム_reduce_spd(defender, secondary=false, [(Spd, -2)]);
    /// `Vジェネレート_lower_attacker_def_spd_spe`: (追加効果) 攻撃側 B/D/S-1。
    pub fn Vジェネレート_lower_attacker_def_spd_spe(attacker, secondary=true, [(Def, -1), (Spd, -1), (Spe, -1)]);
    /// `いじげんラッシュ_lower_attacker_def`: 攻撃側 ぼうぎょ-1。
    pub fn いじげんラッシュ_lower_attacker_def(attacker, secondary=false, [(Def, -1)]);
    /// `エレクトロビーム_boost_spa`: (追加効果) 攻撃側 とくこう+1。
    pub fn エレクトロビーム_boost_spa(attacker, secondary=true, [(Spa, 1)]);
    /// `オーバーヒート_lower_attacker_spa`: 攻撃側 とくこう-2。
    pub fn オーバーヒート_lower_attacker_spa(attacker, secondary=false, [(Spa, -2)]);
    /// `グロウパンチ_boost_attacker_atk`: (追加効果) 攻撃側 こうげき+1。
    pub fn グロウパンチ_boost_attacker_atk(attacker, secondary=true, [(Atk, 1)]);
    /// `ゴールドラッシュ_lower_spa`: 攻撃側 とくこう-2。
    pub fn ゴールドラッシュ_lower_spa(attacker, secondary=false, [(Spa, -2)]);
    /// `サイコブースト_lower_spa`: 攻撃側 とくこう-2。
    pub fn サイコブースト_lower_spa(attacker, secondary=false, [(Spa, -2)]);
    /// `しんぴのちから_boost_spa`: (追加効果) 攻撃側 とくこう+1。
    pub fn しんぴのちから_boost_spa(attacker, secondary=true, [(Spa, 1)]);
    /// `チャージビーム_boost_spa`: (追加効果) 攻撃側 とくこう+1。
    pub fn チャージビーム_boost_spa(attacker, secondary=true, [(Spa, 1)]);
    /// `ばかぢから_lower_atk_def`: 攻撃側 こうげき・ぼうぎょ-1。
    pub fn ばかぢから_lower_atk_def(attacker, secondary=false, [(Atk, -1), (Def, -1)]);
    /// `フルールカノン_lower_spa`: 攻撃側 とくこう-2。
    pub fn フルールカノン_lower_spa(attacker, secondary=false, [(Spa, -2)]);
    /// `フレアソング_boost_spa`: (追加効果) 攻撃側 とくこう+1。
    pub fn フレアソング_boost_spa(attacker, secondary=true, [(Spa, 1)]);
    /// `ホイールスピン_sharply_lower_attacker_spe`: 攻撃側 すばやさ-2。
    pub fn ホイールスピン_sharply_lower_attacker_spe(attacker, secondary=false, [(Spe, -2)]);
    /// `ほのおのまい_boost_spa`: (追加効果) 攻撃側 とくこう+1。
    pub fn ほのおのまい_boost_spa(attacker, secondary=true, [(Spa, 1)]);
    /// `ほのおのムチ_lower_def`: (追加効果) 防御側 ぼうぎょ-1。
    pub fn ほのおのムチ_lower_def(defender, secondary=true, [(Def, -1)]);
    /// `りゅうせいぐん_lower_spa`: 攻撃側 とくこう-2。
    pub fn りゅうせいぐん_lower_spa(attacker, secondary=false, [(Spa, -2)]);
    /// `りんごさん_lower_spd`: (追加効果) 防御側 とくぼう-1。
    pub fn りんごさん_lower_spd(defender, secondary=true, [(Spd, -1)]);
    /// `ルミナコリジョン_lower_spd`: (追加効果) 防御側 とくぼう-2。
    pub fn ルミナコリジョン_lower_spd(defender, secondary=true, [(Spd, -2)]);
}

/// `メテオビーム_boost_spa`: (追加効果) 攻撃側 とくこう+1 (jpoke はクランプしない)。
pub fn メテオビーム_boost_spa(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    if c.move_secondary {
        let m = b.mon_mut(c.attacker);
        m.boosts[Stat::Spa.idx()] += 1;
    }
    d
}

/// `テラバースト_lower_attacker_atk_spa`: ステラテラスタル時に攻撃側 A/C-1。
pub fn テラバースト_lower_attacker_atk_spa(
    b: &mut Battle,
    c: &mut LethalCtx,
    d: Dist,
) -> Dist {
    if b.mon(c.attacker).active_tera_type() != Some(Type::Stellar) {
        return d;
    }
    boost(b, c.attacker, Stat::Atk, -1);
    boost(b, c.attacker, Stat::Spa, -1);
    d
}

/// `クリアスモッグ_reset_defender_rank`: 防御側のランクを全て 0。
pub fn クリアスモッグ_reset_defender_rank(
    b: &mut Battle,
    c: &mut LethalCtx,
    d: Dist,
) -> Dist {
    b.mon_mut(c.defender).boosts = [0; 8];
    d
}

/// `はきだす_reset_stockpile`: たくわえる分の B/D を戻して解除。
pub fn はきだす_reset_stockpile(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    let mon = c.attacker;
    let Some(v) = b.mon(mon).get_volatile(Volatile::Stockpile) else {
        return d;
    };
    let count = v.count.unwrap_or(0) as i32;
    if count == 0 {
        return d;
    }
    boost(b, mon, Stat::Def, -count);
    boost(b, mon, Stat::Spd, -count);
    pop_volatile(b, mon, Volatile::Stockpile);
    d
}

/// `_apply_bind`: バインド状態を付与 (未付与なら, count=4)。
pub fn _apply_bind(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    if !b.mon(c.defender).has_volatile(Volatile::PartiallyTrapped) {
        add_volatile(b, c.defender, Volatile::PartiallyTrapped, Some(4));
    }
    d
}

/// `うたかたのアリア_cure_defender_burn`: (追加効果) 防御側のやけどを治す。
pub fn うたかたのアリア_cure_defender_burn(
    b: &mut Battle,
    c: &mut LethalCtx,
    d: Dist,
) -> Dist {
    if c.move_secondary && b.mon(c.defender).ailment.name() == Ailment::Burn {
        set_ailment(b, c.defender, Ailment::None);
    }
    d
}

/// 追加効果で防御側に状態異常 (状態異常でなければ)。
fn inflict(b: &mut Battle, c: &LethalCtx, a: Ailment) {
    if c.move_secondary && !b.mon(c.defender).ailment.is_active() {
        set_ailment(b, c.defender, a);
    }
}

/// `キラースピン_apply_どく`: (追加効果) どく。
pub fn キラースピン_apply_どく(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    inflict(b, c, Ailment::Poison);
    d
}

/// `れんごく_apply_やけど`: (追加効果) やけど。
pub fn れんごく_apply_やけど(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    inflict(b, c, Ailment::Burn);
    d
}

/// `しっとのほのお_apply_burn_to_defender`: (追加効果) このターンにランクが上がった相手をやけど。
pub fn しっとのほのお_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut LethalCtx,
    d: Dist,
) -> Dist {
    if b.mon(c.defender).mem_turn.stat_raised {
        inflict(b, c, Ailment::Burn);
    }
    d
}

/// `みわくのボイス_apply_confusion_to_defender`: (追加効果) このターンにランクが上がった相手をこんらん。
pub fn みわくのボイス_apply_confusion_to_defender(
    b: &mut Battle,
    c: &mut LethalCtx,
    d: Dist,
) -> Dist {
    let m = b.mon(c.defender);
    if c.move_secondary && m.mem_turn.stat_raised && !m.has_volatile(Volatile::Confusion) {
        add_volatile(b, c.defender, Volatile::Confusion, Some(2));
    }
    d
}

/// `サイコノイズ_apply_volatile`: (追加効果) かいふくふうじ (2 ターン)。
pub fn サイコノイズ_apply_volatile(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    if c.move_secondary && !b.mon(c.defender).has_volatile(Volatile::HealBlock) {
        add_volatile(b, c.defender, Volatile::HealBlock, Some(2));
    }
    d
}

/// `しおづけ_apply_volatile`: (追加効果) しおづけ。
pub fn しおづけ_apply_volatile(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    if c.move_secondary && !b.mon(c.defender).has_volatile(Volatile::SaltCure) {
        add_volatile(b, c.defender, Volatile::SaltCure, None);
    }
    d
}

/// `なげつける_apply_item_effect`: (追加効果) 投げた道具の効果 (状態異常・回復・ランク) を防御側へ。
pub fn なげつける_apply_item_effect(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    if !c.move_secondary {
        return d;
    }
    let item = b.mon(c.attacker).item.id;
    let def = c.defender;
    let ailment = b.mon(def).ailment;
    let mut d = d;
    let set_if_none = |b: &mut Battle, a: Ailment| {
        if !b.mon(def).ailment.is_active() {
            set_ailment(b, def, a);
        }
    };
    let rank = |b: &mut Battle, stat: Stat| {
        let n = if is_ripen(b, def) { 2 } else { 1 };
        boost(b, def, stat, n);
    };
    match item {
        Item::LightBall => set_if_none(b, Ailment::Paralysis),
        Item::FlameOrb => set_if_none(b, Ailment::Burn),
        Item::PoisonBarb => set_if_none(b, Ailment::Poison),
        Item::ToxicOrb => set_if_none(b, Ailment::Toxic),
        Item::WhiteHerb => {
            for v in b.mon_mut(def).boosts.iter_mut() {
                if *v < 0 {
                    *v = 0;
                }
            }
        }
        Item::MentalHerb => {
            for v in [
                Volatile::Attract,
                Volatile::Encore,
                Volatile::Torment,
                Volatile::Disable,
                Volatile::Taunt,
                Volatile::HealBlock,
            ] {
                pop_volatile(b, def, v);
            }
        }
        Item::LumBerry => {
            if ailment.is_active() {
                set_ailment(b, def, Ailment::None);
            }
            pop_volatile(b, def, Volatile::Confusion);
        }
        Item::CheriBerry if ailment.name() == Ailment::Paralysis => {
            set_ailment(b, def, Ailment::None)
        }
        Item::ChestoBerry if ailment.name() == Ailment::Sleep => set_ailment(b, def, Ailment::None),
        Item::PechaBerry if matches!(ailment.name(), Ailment::Poison | Ailment::Toxic) => {
            set_ailment(b, def, Ailment::None)
        }
        Item::RawstBerry if ailment.name() == Ailment::Burn => set_ailment(b, def, Ailment::None),
        Item::AspearBerry if ailment.name() == Ailment::Freeze => {
            set_ailment(b, def, Ailment::None)
        }
        Item::PersimBerry => pop_volatile(b, def, Volatile::Confusion),
        Item::OranBerry => {
            let v = berry_heal_amount(b, def, BerryHeal::Value(10));
            d = heal(b, d, def, v, 0.0);
        }
        Item::SitrusBerry => {
            let v = berry_heal_amount(b, def, BerryHeal::Ratio(1.0 / 4.0));
            d = heal(b, d, def, v, 0.0);
        }
        Item::FigyBerry
        | Item::WikiBerry
        | Item::MagoBerry
        | Item::AguavBerry
        | Item::IapapaBerry => {
            let v = berry_heal_amount(b, def, BerryHeal::Ratio(1.0 / 3.0));
            d = heal(b, d, def, v, 0.0);
            let natures: [Nature; 4] = match item {
                Item::FigyBerry => [Nature::Bold, Nature::Modest, Nature::Calm, Nature::Timid],
                Item::WikiBerry => [
                    Nature::Adamant,
                    Nature::Impish,
                    Nature::Jolly,
                    Nature::Careful,
                ],
                Item::MagoBerry => [Nature::Brave, Nature::Relaxed, Nature::Quiet, Nature::Sassy],
                Item::AguavBerry => [Nature::Naughty, Nature::Lax, Nature::Rash, Nature::Naive],
                _ => [Nature::Lonely, Nature::Mild, Nature::Gentle, Nature::Hasty],
            };
            let m = b.mon(def);
            if natures.contains(&m.nature) && !m.has_volatile(Volatile::Confusion) {
                add_volatile(b, def, Volatile::Confusion, Some(2));
            }
        }
        Item::LiechiBerry => rank(b, Stat::Atk),
        Item::GanlonBerry | Item::KeeBerry => rank(b, Stat::Def),
        Item::SalacBerry => rank(b, Stat::Spe),
        Item::PetayaBerry => rank(b, Stat::Spa),
        Item::ApicotBerry | Item::MarangaBerry => rank(b, Stat::Spd),
        Item::StarfBerry => {
            let cands: Vec<Stat> = [Stat::Atk, Stat::Def, Stat::Spa, Stat::Spd, Stat::Spe]
                .into_iter()
                .filter(|s| b.mon(def).boosts[s.idx()] < 6)
                .collect();
            if !cands.is_empty() {
                let stat = *b.rng().choice(&cands);
                let n = if is_ripen(b, def) { 4 } else { 2 };
                boost(b, def, stat, n);
            }
        }
        _ => {}
    }
    d
}

// ---- 状態異常・揮発状態・場 (ターン終了時) -----------------------------------------

/// `どく_damage`: 1/8 (ポイズンヒールは無し)。
pub fn どく_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    if b.mon(c.defender).ability.id == Ability::PoisonHeal {
        return d;
    }
    damage(d, (max_hp(b, c.defender) / 8).max(1))
}

/// `もうどく_damage`: 経過ターン (毎回 tick) に応じて増加 (ポイズンヒールは tick のみ)。
pub fn もうどく_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    let m = b.mon_mut(c.defender);
    m.ailment.tick();
    let turns = (m.ailment.elapsed_turns as i32).min(15);
    if m.ability.id == Ability::PoisonHeal {
        return d;
    }
    damage(d, (m.max_hp() as i32 * turns / 16).max(1))
}

/// `やけど_damage`: 1/16。
pub fn やけど_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    damage(d, (max_hp(b, c.defender) / 16).max(1))
}

/// `アクアリング_heal`: 1/16 回復。
pub fn アクアリング_heal(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    heal(b, d, c.defender, 0, 1.0 / 16.0)
}

/// `ねをはる_heal`: 1/16 回復。
pub fn ねをはる_heal(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    heal(b, d, c.defender, 0, 1.0 / 16.0)
}

/// `しおづけ_damage`: みず・はがね 1/8、それ以外 1/16。
pub fn しおづけ_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    let m = b.mon(c.defender);
    let hp = m.max_hp() as i32;
    let dmg = if m.has_type(Type::Water) || m.has_type(Type::Steel) {
        (hp / 8).max(1)
    } else {
        (hp / 16).max(1)
    };
    damage(d, dmg)
}

/// `のろい_damage`: 1/4。
pub fn のろい_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    damage(d, (max_hp(b, c.defender) / 4).max(1))
}

/// `バインド_damage`: max_hp × bind_damage_ratio。
pub fn バインド_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    let m = b.mon(c.defender);
    let Some(v) = m.get_volatile(Volatile::PartiallyTrapped) else {
        return d;
    };
    let dmg = ((m.max_hp() as f64 * v.bind_damage_ratio) as i64).max(1) as i32;
    damage(d, dmg)
}

/// `やどりぎのタネ_damage`: 1/8。
pub fn やどりぎのタネ_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    damage(d, (max_hp(b, c.defender) / 8).max(1))
}

/// `すなあらし_damage`: いわ・じめん・はがね以外に 1/16。
pub fn すなあらし_damage(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    let m = b.mon(c.defender);
    if m.has_type(Type::Rock) || m.has_type(Type::Ground) || m.has_type(Type::Steel) {
        return d;
    }
    damage(d, (m.max_hp() as i32 / 16).max(1))
}

/// `グラスフィールド_heal`: 接地していれば 1/16 回復。
pub fn グラスフィールド_heal(b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    if b.is_floating(c.defender) {
        return d;
    }
    heal(b, d, c.defender, 0, 1.0 / 16.0)
}
