//! 致死率計算 (Phase 6, DESIGN §10, jpoke `core/lethal.py`)。
//!
//! 技 (列) を最大 `max_attack` 回撃ち込んだときの防御側 HP 分布 (`Dist`) を、
//! 特性・道具・状態異常・揮発状態・場・技の致死率専用ハンドラ (`LethalFn`, `handlers::lethal`) で加工しながら求める。
//! 対戦状態は複製して計算するので `&self` (jpoke も `deepcopy(battle)`)。
//!
//! jpoke との対応:
//! - `StateDist` → [`Dist`] (キー昇順の Vec)、頻度は任意精度 [`Freq`] (Python int)。
//! - `LethalContext` → [`LethalCtx`]。`damage_from_hp` の lambda は [`DamageFromHp`] の列挙。
//! - `LethalHitResult` → [`LethalHitResult`]、`LethalMonitor` → [`LethalMonitor`] (計算後の攻撃側・防御側の複製)。

pub mod dist;
pub mod freq;

#[cfg(test)]
mod tests;

pub use dist::{add_dist, subtract_dist, Dist, LState};
pub use freq::Freq;

use fj_data::{
    AbilityFlag, DisableReason, GlobalField, LethalEvent, LethalFn, LethalHandlerDecl,
    LethalSubject, Move, SideField,
};

use crate::handlers::lethal as h;
use crate::state::{Battle, MonRef, Pokemon};

/// `ctx.damage_from_hp`: 枝ごとの防御側 HP からダメージを決める関数 (jpoke の lambda / クロージャ)。
#[derive(Clone, Debug, PartialEq)]
pub enum DamageFromHp {
    /// `lambda hp: 0` (タイプ無効)。
    Zero,
    /// `max(1, hp // 2)` (いかりのまえば・カタストロフィ)。
    Half,
    /// `hp` (一撃必殺技)。
    Ohko,
    /// `max(0, hp - 攻撃側HP)` (がむしゃら。攻撃側 HP は設定時点の値)。
    Endeavor(i32),
    /// みねうち: 呼び出し時点の `ctx.damage_dist` を `hp-1` でキャップ (hp<=1 は 0)。
    FalseSwipe,
    /// おやこあいの 2 ヒット目合成 (`_with_second_hit`)。bool = みねうち (合成後も hp-1 でキャップ)。
    SecondHit(Box<DamageFromHp>, bool),
}

impl DamageFromHp {
    /// `to_dist(damage_from_hp(hp))` (フラグは既定 True)。
    pub fn eval(&self, hp: i32, damage_dist: &Dist) -> Dist {
        match self {
            DamageFromHp::Zero => Dist::point(0),
            DamageFromHp::Half => Dist::point((hp.div_euclid(2)).max(1)),
            DamageFromHp::Ohko => Dist::point(hp),
            DamageFromHp::Endeavor(atk) => Dist::point((hp - atk).max(0)),
            DamageFromHp::FalseSwipe => {
                if hp <= 1 {
                    return Dist::point(0);
                }
                let cap = hp - 1;
                Dist::from_entries(
                    damage_dist
                        .iter()
                        .map(|(s, f)| (LState::hp(s.value.min(cap)), f.clone()))
                        .collect(),
                )
            }
            DamageFromHp::SecondHit(inner, never_kills) => {
                let base = inner.eval(hp, damage_dist);
                let cap = if hp > 1 { hp - 1 } else { 0 };
                Dist::from_entries(
                    base.iter()
                        .map(|(s, f)| {
                            let v = s.value;
                            let mut b = v + if v > 0 { (v.div_euclid(4)).max(1) } else { 0 };
                            if *never_kills {
                                b = b.min(cap);
                            }
                            (LState::hp(b), f.clone())
                        })
                        .collect(),
                )
            }
        }
    }
}

/// `LethalContext` (`core/lethal.py:49-67`)。
#[derive(Clone, Debug)]
pub struct LethalCtx {
    pub attacker: MonRef,
    pub defender: MonRef,
    /// `ctx.move` (データ値の技。jpoke は `Move(name)`、問い合わせ後に type/category/base_power を戻す)。
    pub mv: Move,
    pub critical: bool,
    pub move_secondary: bool,
    pub attack_count: u32,
    pub hit_count: u32,
    /// このヒットで与えたダメージ分布。
    pub damage_dist: Dist,
    /// HP 満タン枝専用 (マルチスケイル等で満タン時と差があるときのみ)。
    pub damage_dist_full: Option<Dist>,
    pub damage_from_hp: Option<DamageFromHp>,
}

impl LethalCtx {
    pub fn new(
        attacker: MonRef,
        defender: MonRef,
        mv: Move,
        critical: bool,
        move_secondary: bool,
    ) -> Self {
        LethalCtx {
            attacker,
            defender,
            mv,
            critical,
            move_secondary,
            attack_count: 1,
            hit_count: 1,
            damage_dist: Dist::point(0),
            damage_dist_full: None,
            damage_from_hp: None,
        }
    }
}

/// `LethalHitResult` (`core/lethal.py:70-142`)。
#[derive(Clone, Debug, PartialEq)]
pub struct LethalHitResult {
    pub initial_hp: i32,
    pub mv: Move,
    pub attack_count: u32,
    pub hit_count: u32,
    pub hp_dist: Dist,
    pub damage_dist: Dist,
}

impl LethalHitResult {
    /// HP 値 → 頻度 (値昇順、フラグ無視)。
    pub fn hp_counter(&self) -> Vec<(i32, Freq)> {
        self.hp_dist.counter()
    }
    /// ダメージ値 → 頻度 (値昇順、フラグ無視)。
    pub fn damage_counter(&self) -> Vec<(i32, Freq)> {
        self.damage_dist.counter()
    }
    pub fn min_damage(&self) -> i32 {
        self.damage_dist
            .min_value()
            .expect("min() arg is an empty sequence")
    }
    pub fn max_damage(&self) -> i32 {
        self.damage_dist
            .iter()
            .map(|e| e.0.value)
            .max()
            .expect("max() arg is an empty sequence")
    }
    /// HP が 0 になる確率 (Python の int / int と同じ丸め)。
    pub fn lethal_probability(&self) -> f64 {
        let zero = self
            .hp_counter()
            .into_iter()
            .find(|(v, _)| *v == 0)
            .map_or(Freq::ZERO, |e| e.1);
        Freq::ratio(&zero, &self.hp_dist.total())
    }
    /// `__add__`: other.initial_hp から other.hp_dist を引いた分布を追加ダメージとみなして self.hp_dist から引く。
    pub fn add(&self, other: &LethalHitResult) -> LethalHitResult {
        let other_dmg = subtract_dist(&Dist::point(other.initial_hp), &other.hp_dist, None, None);
        LethalHitResult {
            initial_hp: self.initial_hp,
            mv: other.mv,
            attack_count: self.attack_count + other.attack_count,
            hit_count: 1,
            hp_dist: subtract_dist(&self.hp_dist, &other_dmg, None, None),
            damage_dist: add_dist(&self.damage_dist, &other.damage_dist, None, None),
        }
    }
}

/// `LethalMonitor` (テスト・デバッグ用): 計算終了時点の攻撃側・防御側 (複製内の実体のコピー)。
#[derive(Clone, Debug)]
pub struct LethalMonitor {
    pub attacker: Pokemon,
    pub defender: Pokemon,
}

/// 致死率ハンドラの呼び出し (`handler.func(battle, ctx, hp_dist)`)。
pub fn call_lethal(f: LethalFn, b: &mut Battle, c: &mut LethalCtx, d: Dist) -> Dist {
    match f {
        LethalFn::LethalIceBodyHeal => h::アイスボディ_heal(b, c, d),
        LethalFn::LethalRainDishHeal => h::あめうけざら_heal(b, c, d),
        LethalFn::LethalParentalBondBoostDamage => h::おやこあい_boost_damage(b, c, d),
        LethalFn::LethalDrySkinWeatherHp => h::かんそうはだ_weather_hp(b, c, d),
        LethalFn::LethalSturdySurviveLethal => h::がんじょう_survive_lethal(b, c, d),
        LethalFn::LethalSolarPowerTakeSunDamage => h::サンパワー_take_sun_damage(b, c, d),
        LethalFn::LethalStaminaBoostDef => h::じきゅうりょく_boost_def(b, c, d),
        LethalFn::LethalDisguiseBlockDamage => h::ばけのかわ_block_damage(b, c, d),
        LethalFn::LethalPoisonHealHeal => h::ポイズンヒール_heal(b, c, d),
        LethalFn::LethalKeeBerryBoostDef => h::アッキのみ_boost_def(b, c, d),
        LethalFn::LethalIapapaBerryHeal => h::イアのみ_heal(b, c, d),
        LethalFn::LethalPasshoBerryResistWater => h::イトケのみ_resist_water(b, c, d),
        LethalFn::LethalWikiBerryHeal => h::ウイのみ_heal(b, c, d),
        LethalFn::LethalPayapaBerryResistPsychic => h::ウタンのみ_resist_psychic(b, c, d),
        LethalFn::LethalOccaBerryResistFire => h::オッカのみ_resist_fire(b, c, d),
        LethalFn::LethalSitrusBerryHeal => h::オボンのみ_heal(b, c, d),
        LethalFn::LethalOranBerryHeal => h::オレンのみ_heal(b, c, d),
        LethalFn::LethalKasibBerryResistGhost => h::カシブのみ_resist_ghost(b, c, d),
        LethalFn::LethalFocusSashSurviveOhko => h::きあいのタスキ_survive_ohko(b, c, d),
        LethalFn::LethalBlackSludgeRecoverOrDamage => {
            h::くろいヘドロ_recover_or_damage(b, c, d)
        }
        LethalFn::LethalShucaBerryResistGround => h::シュカのみ_resist_ground(b, c, d),
        LethalFn::LethalWacanBerryResistElectric => h::ソクノのみ_resist_electric(b, c, d),
        LethalFn::LethalLeftoversHeal => h::たべのこし_heal(b, c, d),
        LethalFn::LethalMarangaBerryBoostSpd => h::タラプのみ_boost_spd(b, c, d),
        LethalFn::LethalTangaBerryResistBug => h::タンガのみ_resist_bug(b, c, d),
        LethalFn::LethalColburBerryResistDark => h::ナモのみ_resist_dark(b, c, d),
        LethalFn::LethalHabanBerryResistDragon => h::ハバンのみ_resist_dragon(b, c, d),
        LethalFn::LethalCobaBerryResistFlying => h::バコウのみ_resist_flying(b, c, d),
        LethalFn::LethalAguavBerryHeal => h::バンジのみ_heal(b, c, d),
        LethalFn::LethalKebiaBerryResistPoison => h::ビアーのみ_resist_poison(b, c, d),
        LethalFn::LethalFigyBerryHeal => h::フィラのみ_heal(b, c, d),
        LethalFn::LethalChilanBerryResistNormal => h::ホズのみ_resist_normal(b, c, d),
        LethalFn::LethalMagoBerryHeal => h::マゴのみ_heal(b, c, d),
        LethalFn::LethalYacheBerryResistIce => h::ヤチェのみ_resist_ice(b, c, d),
        LethalFn::LethalChopleBerryResistFighting => h::ヨプのみ_resist_fighting(b, c, d),
        LethalFn::LethalChartiBerryResistRock => h::ヨロギのみ_resist_rock(b, c, d),
        LethalFn::LethalBabiriBerryResistSteel => h::リリバのみ_resist_steel(b, c, d),
        LethalFn::LethalRindoBerryResistGrass => h::リンドのみ_resist_grass(b, c, d),
        LethalFn::LethalRoseliBerryResistFairy => h::ロゼルのみ_resist_fairy(b, c, d),
        LethalFn::LethalGravAppleLowerDef => h::Gのちから_lower_def(b, c, d),
        LethalFn::LethalVCreateLowerAttackerDefSpdSpe => {
            h::Vジェネレート_lower_attacker_def_spd_spe(b, c, d)
        }
        LethalFn::LethalAcidSprayReduceSpd => h::アシッドボム_reduce_spd(b, c, d),
        LethalFn::LethalHalfDamage => h::half_damage(b, c, d),
        LethalFn::LethalHyperspaceFuryLowerAttackerDef => {
            h::いじげんラッシュ_lower_attacker_def(b, c, d)
        }
        LethalFn::LethalFinalGambitModifyDamage => h::いのちがけ_modify_damage(b, c, d),
        LethalFn::LethalApplyBind => h::_apply_bind(b, c, d),
        LethalFn::LethalSparklingAriaCureDefenderBurn => {
            h::うたかたのアリア_cure_defender_burn(b, c, d)
        }
        LethalFn::LethalElectroShotBoostSpa => h::エレクトロビーム_boost_spa(b, c, d),
        LethalFn::LethalOverheatLowerAttackerSpa => {
            h::オーバーヒート_lower_attacker_spa(b, c, d)
        }
        LethalFn::LethalCounterModifyDamage => h::カウンター_modify_damage(b, c, d),
        LethalFn::LethalEndeavorModifyDamage => h::がむしゃら_modify_damage(b, c, d),
        LethalFn::LethalMortalSpinApplyPoison => h::キラースピン_apply_どく(b, c, d),
        LethalFn::LethalClearSmogResetDefenderRank => {
            h::クリアスモッグ_reset_defender_rank(b, c, d)
        }
        LethalFn::LethalPowerUpPunchBoostAttackerAtk => {
            h::グロウパンチ_boost_attacker_atk(b, c, d)
        }
        LethalFn::LethalMakeItRainLowerSpa => h::ゴールドラッシュ_lower_spa(b, c, d),
        LethalFn::LethalPsychicNoiseApplyVolatile => h::サイコノイズ_apply_volatile(b, c, d),
        LethalFn::LethalPsychoBoostLowerSpa => h::サイコブースト_lower_spa(b, c, d),
        LethalFn::LethalSaltCureApplyVolatile => h::しおづけ_apply_volatile(b, c, d),
        LethalFn::LethalBurningJealousyApplyBurnToDefender => {
            h::しっとのほのお_apply_burn_to_defender(b, c, d)
        }
        LethalFn::LethalMysticalPowerBoostSpa => h::しんぴのちから_boost_spa(b, c, d),
        LethalFn::LethalOhkoDamage => h::ohko_damage(b, c, d),
        LethalFn::LethalLevelFixedDamage => h::level_fixed_damage(b, c, d),
        LethalFn::LethalChargeBeamBoostSpa => h::チャージビーム_boost_spa(b, c, d),
        LethalFn::LethalTeraBlastLowerAttackerAtkSpa => {
            h::テラバースト_lower_attacker_atk_spa(b, c, d)
        }
        LethalFn::LethalFlingApplyItemEffect => h::なげつける_apply_item_effect(b, c, d),
        LethalFn::LethalSpitUpResetStockpile => h::はきだす_reset_stockpile(b, c, d),
        LethalFn::LethalSuperpowerLowerAtkDef => h::ばかぢから_lower_atk_def(b, c, d),
        LethalFn::LethalFleurCannonLowerSpa => h::フルールカノン_lower_spa(b, c, d),
        LethalFn::LethalTorchSongBoostSpa => h::フレアソング_boost_spa(b, c, d),
        LethalFn::LethalSpinOutSharplyLowerAttackerSpe => {
            h::ホイールスピン_sharply_lower_attacker_spe(b, c, d)
        }
        LethalFn::LethalComeuppanceModifyDamage => h::ほうふく_modify_damage(b, c, d),
        LethalFn::LethalFieryDanceBoostSpa => h::ほのおのまい_boost_spa(b, c, d),
        LethalFn::LethalFireLashLowerDef => h::ほのおのムチ_lower_def(b, c, d),
        LethalFn::LethalFalseSwipeModifyDamage => h::みねうち_modify_damage(b, c, d),
        LethalFn::LethalMirrorCoatModifyDamage => h::ミラーコート_modify_damage(b, c, d),
        LethalFn::LethalAlluringVoiceApplyConfusionToDefender => {
            h::みわくのボイス_apply_confusion_to_defender(b, c, d)
        }
        LethalFn::LethalMetalBurstModifyDamage => h::メタルバースト_modify_damage(b, c, d),
        LethalFn::LethalMeteorBeamBoostSpa => h::メテオビーム_boost_spa(b, c, d),
        LethalFn::LethalDracoMeteorLowerSpa => h::りゅうせいぐん_lower_spa(b, c, d),
        LethalFn::LethalAppleAcidLowerSpd => h::りんごさん_lower_spd(b, c, d),
        LethalFn::LethalLuminaCrashLowerSpd => h::ルミナコリジョン_lower_spd(b, c, d),
        LethalFn::LethalInfernoApplyBurn => h::れんごく_apply_やけど(b, c, d),
        LethalFn::LethalSandstormDamage => h::すなあらし_damage(b, c, d),
        LethalFn::LethalGrassyTerrainHeal => h::グラスフィールド_heal(b, c, d),
        LethalFn::LethalPoisonDamage => h::どく_damage(b, c, d),
        LethalFn::LethalToxicDamage => h::もうどく_damage(b, c, d),
        LethalFn::LethalBurnDamage => h::やけど_damage(b, c, d),
        LethalFn::LethalAquaRingHeal => h::アクアリング_heal(b, c, d),
        LethalFn::LethalSaltCureDamage => h::しおづけ_damage(b, c, d),
        LethalFn::LethalIngrainHeal => h::ねをはる_heal(b, c, d),
        LethalFn::LethalCurseDamage => h::のろい_damage(b, c, d),
        LethalFn::LethalPartiallyTrappedDamage => h::バインド_damage(b, c, d),
        LethalFn::LethalLeechSeedDamage => h::やどりぎのタネ_damage(b, c, d),
    }
}

/// `_get_handlers` 等の候補: データ行の `lethal_handlers.get(event)` と主体フィルタ。
fn pick(
    decls: &'static [LethalHandlerDecl],
    ev: LethalEvent,
    subject: Option<LethalSubject>,
    out: &mut Vec<(i16, LethalFn)>,
) {
    if let Some(d) = decls.iter().find(|d| d.event == ev) {
        if subject.is_none() || d.subject.is_none() || d.subject == subject {
            out.push((d.priority, d.func));
        }
    }
}

/// `_get_pokemon_handlers` (`:574-585`): 特性・道具・状態異常・揮発状態 (データは有効/無効を問わない)。
fn pokemon_handlers(
    b: &Battle,
    ev: LethalEvent,
    mon: MonRef,
    subject: LethalSubject,
    out: &mut Vec<(i16, LethalFn)>,
) {
    let m = b.mon(mon);
    let s = Some(subject);
    pick(m.ability.id.data().lethal_handlers, ev, s, out);
    pick(m.item.id.data().lethal_handlers, ev, s, out);
    pick(m.ailment.id.data().lethal_handlers, ev, s, out);
    for v in &m.volatiles {
        pick(v.id.data().lethal_handlers, ev, s, out);
    }
}

/// `_get_handlers` (`:613-626`): 全ハンドラを priority の安定ソートで。
pub(crate) fn get_handlers(b: &mut Battle, ev: LethalEvent, c: &LethalCtx) -> Vec<(i16, LethalFn)> {
    let mut out = Vec::new();
    pokemon_handlers(b, ev, c.attacker, LethalSubject::Attacker, &mut out);
    pokemon_handlers(b, ev, c.defender, LethalSubject::Defender, &mut out);
    pick(c.mv.data().lethal_handlers, ev, None, &mut out);
    // 天候 (WeatherManager.active)・地形・全体の場 (is_active = count > 0)
    let w = b.weather();
    if w != fj_data::Weather::None && b.weather.slots[w as usize].is_active() {
        pick(w.field().data().lethal_handlers, ev, None, &mut out);
    }
    let t = b.terrain.current;
    if b.terrain.slots[t as usize].is_active() {
        pick(t.field().data().lethal_handlers, ev, None, &mut out);
    }
    for g in GlobalField::ALL {
        if b.global.slots[g as usize].is_active() {
            pick(g.field().data().lethal_handlers, ev, None, &mut out);
        }
    }
    for (seat, subject) in [
        (c.attacker.seat(), LethalSubject::Attacker),
        (c.defender.seat(), LethalSubject::Defender),
    ] {
        for sf in SideField::ALL {
            if b.sides[seat as usize].slots[sf as usize].is_active() {
                pick(
                    sf.field().data().lethal_handlers,
                    ev,
                    Some(subject),
                    &mut out,
                );
            }
        }
    }
    out.sort_by_key(|e| e.0); // 安定ソート
    out
}

/// `_apply_handlers` (`:629-646`): 生存枝に順に適用し、HP0 枝は後続から除外。
fn apply_handlers(b: &mut Battle, hs: &[(i16, LethalFn)], c: &mut LethalCtx, hp: Dist) -> Dist {
    let mut dead = Dist::empty();
    let mut hp = hp;
    for &(_, f) in hs {
        let (alive, nd) = hp.split_fainted();
        dead = dead.merge(nd);
        hp = alive;
        if hp.is_empty() {
            break;
        }
        hp = call_lethal(f, b, c, hp);
    }
    hp.merge(dead)
}

/// `_update_hp`: 分布内の最小 HP を防御側の hp にセット。
fn update_hp(b: &mut Battle, c: &LethalCtx, hp: &Dist) {
    let v = hp.min_value().expect("min() arg is an empty sequence");
    b.mon_mut(c.defender).hp = v.max(0) as u16;
}

/// `_emit` (`:655-688`)。
fn emit(
    b: &mut Battle,
    ev: LethalEvent,
    c: &mut LethalCtx,
    hp: Dist,
    every: &[(i16, LethalFn)],
) -> Dist {
    let (alive, mut dead) = hp.split_fainted();
    if alive.is_empty() {
        return dead;
    }
    update_hp(b, c, &alive);
    let hs = get_handlers(b, ev, c);
    let hp = apply_handlers(b, &hs, c, alive);
    let (alive, nd) = hp.split_fainted();
    dead = dead.merge(nd);
    if alive.is_empty() {
        return dead;
    }
    update_hp(b, c, &alive);
    let hp = apply_handlers(b, every, c, alive);
    let (alive, nd) = hp.split_fainted();
    dead = dead.merge(nd);
    if alive.is_empty() {
        return dead;
    }
    update_hp(b, c, &alive);
    alive.merge(dead)
}

/// `_calc_damage_dist` (`:383-426`)。
fn calc_damage_dist(b: &mut Battle, c: &mut LethalCtx, hp: &Dist) {
    c.damage_from_hp = None;
    let def = c.defender;
    let max_hp = b.mon(def).max_hp() as i32;
    let needs_split = b
        .mon(def)
        .ability
        .has_flag(AbilityFlag::FullHpDamageModifier)
        && hp.has_value(max_hp);
    if !needs_split {
        let d = b.query_calc_damages(c.attacker, def, c.mv, c.critical);
        c.damage_dist = Dist::from_values(d);
        c.damage_dist_full = None;
        return;
    }
    let saved = b.mon(def).hp;
    b.mon_mut(def).hp = max_hp as u16;
    let full = b.query_calc_damages(c.attacker, def, c.mv, c.critical);
    b.mon_mut(def).hp = saved;
    b.mon_mut(def)
        .ability
        .disabled
        .insert(DisableReason::LethalCalculation);
    let damages = b.query_calc_damages(c.attacker, def, c.mv, c.critical);
    b.mon_mut(def)
        .ability
        .disabled
        .remove(DisableReason::LethalCalculation);
    c.damage_dist = Dist::from_values(damages.iter().copied());
    c.damage_dist_full = if full != damages {
        Some(Dist::from_values(full))
    } else {
        None
    };
}

/// `_apply_damage_by_branch` (`:429-479`)。
fn apply_damage_by_branch(b: &mut Battle, c: &mut LethalCtx, hp: Dist) -> Dist {
    let max_hp = b.mon(c.defender).max_hp() as i32;
    let full_handlers = get_handlers(b, LethalEvent::OnApplyDamage, c);
    let dfh = c.damage_from_hp.clone().expect("damage_from_hp");
    let mut result = Vec::new();
    let mut recorded = Vec::new();
    for (state, freq) in hp.into_entries() {
        let branch = dfh.eval(state.value, &c.damage_dist);
        let one = Dist::from_entries(vec![(state, freq.clone())]);
        let mut sub = subtract_dist(&one, &branch, Some(0), None);
        if state.value == max_hp {
            for &(_, f) in &full_handlers {
                sub = call_lethal(f, b, c, sub);
            }
        }
        result.extend(sub.into_entries());
        for (d, f) in branch.into_entries() {
            recorded.push((d, f.mul(&freq)));
        }
    }
    c.damage_dist = Dist::from_entries(recorded);
    Dist::from_entries(result)
}

/// `_apply_damage` (`:482-528`)。
fn apply_damage(b: &mut Battle, c: &mut LethalCtx, hp: Dist) -> Dist {
    if c.damage_from_hp.is_some() {
        return apply_damage_by_branch(b, c, hp);
    }
    let max_hp = b.mon(c.defender).max_hp() as i32;
    let (full, other): (Vec<_>, Vec<_>) = hp
        .into_entries()
        .into_iter()
        .partition(|e| e.0.value == max_hp);
    let (full, other) = (Dist::from_entries(full), Dist::from_entries(other));
    let baseline = c.damage_dist.clone();
    let full_dmg = c
        .damage_dist_full
        .clone()
        .unwrap_or_else(|| baseline.clone());
    let mut result = Dist::empty();
    if !full.is_empty() {
        let mut fr = subtract_dist(&full, &full_dmg, Some(0), None);
        let hs = get_handlers(b, LethalEvent::OnApplyDamage, c);
        for &(_, f) in &hs {
            fr = call_lethal(f, b, c, fr);
        }
        result = result.merge(fr);
    }
    if !other.is_empty() {
        result = result.merge(subtract_dist(&other, &baseline, Some(0), None));
    }
    if !full.is_empty() && !other.is_empty() {
        c.damage_dist = full_dmg.merge(baseline);
    } else if !full.is_empty() {
        c.damage_dist = full_dmg;
    }
    result
}

/// `_run_move` (`:531-564`)。
fn run_move(b: &mut Battle, c: &mut LethalCtx, hp: Dist, every: &[(i16, LethalFn)]) -> Dist {
    let (alive, mut dead) = hp.split_fainted();
    if alive.is_empty() {
        c.damage_dist = Dist::point(0);
        return dead;
    }
    update_hp(b, c, &alive);
    calc_damage_dist(b, c, &alive);
    let hp = emit(b, LethalEvent::OnBeforeHit, c, alive, every);
    let hp = apply_damage(b, c, hp);
    let (alive, nd) = hp.split_fainted();
    dead = dead.merge(nd);
    if alive.is_empty() {
        return dead;
    }
    update_hp(b, c, &alive);
    let hp = emit(b, LethalEvent::OnHit, c, alive, every);
    hp.merge(dead)
}

/// `_lethal_loop` (`:290-372`)。
fn lethal_loop(
    b: &mut Battle,
    initial_hp: i32,
    mut hp: Dist,
    ctxs: &mut [(u32, LethalCtx)],
    max_attack: u32,
    attack_offset: u32,
) -> Vec<LethalHitResult> {
    let mut results: Vec<LethalHitResult> = Vec::new();
    for atk in 1..=max_attack {
        for (n_hits, c) in ctxs.iter_mut() {
            c.attack_count = atk + attack_offset;
            let every = get_handlers(b, LethalEvent::OnEveryEvent, c);
            hp = emit(b, LethalEvent::OnBeforeMove, c, hp, &every);
            let mut attacker_fainted = false;
            for hit in 1..=*n_hits {
                c.hit_count = hit;
                hp = run_move(b, c, hp, &every);
                results.push(LethalHitResult {
                    initial_hp,
                    mv: c.mv,
                    attack_count: c.attack_count,
                    hit_count: c.hit_count,
                    hp_dist: hp.clone(),
                    damage_dist: c.damage_dist.clone(),
                });
                if b.mon(c.attacker).fainted() {
                    attacker_fainted = true;
                    break;
                }
            }
            if hp.has_value(0) {
                return results;
            }
            if attacker_fainted {
                break;
            }
            hp = emit(b, LethalEvent::OnTurnEnd, c, hp, &every);
            if let Some(last) = results.last_mut() {
                last.hp_dist = hp.clone();
            }
            if hp.has_value(0) {
                return results;
            }
        }
    }
    results
}

impl Battle {
    /// `Battle.calc_lethal` (`core/battle.py:698-750`, `core/lethal.py:183-257`)。
    ///
    /// `seat` の場のポケモンが `moves` ((技, ヒット数) の列。1 攻撃回で先頭から順に 1 回ずつ使う) を
    /// 最大 `max_attack` 回撃ち込んだときの各ヒット後の結果 (致死枝が出た攻撃回で打ち切り)。
    /// `resume_from` を渡すとその結果の HP 分布・起点 HP・攻撃回数から再開 (ランク等は引き継がない)。
    pub fn calc_lethal(
        &self,
        seat: u8,
        moves: &[(Move, u32)],
        critical: bool,
        move_secondary: bool,
        max_attack: u32,
        resume_from: Option<&LethalHitResult>,
    ) -> Vec<LethalHitResult> {
        self.calc_lethal_impl(
            seat,
            moves,
            critical,
            move_secondary,
            max_attack,
            resume_from,
            false,
        )
        .0
    }

    /// `calc_lethal(..., monitor=LethalMonitor())` 相当: 結果と計算終了時点の攻撃側・防御側。
    pub fn calc_lethal_monitor(
        &self,
        seat: u8,
        moves: &[(Move, u32)],
        critical: bool,
        move_secondary: bool,
        max_attack: u32,
        resume_from: Option<&LethalHitResult>,
    ) -> (Vec<LethalHitResult>, LethalMonitor) {
        let (r, m) = self.calc_lethal_impl(
            seat,
            moves,
            critical,
            move_secondary,
            max_attack,
            resume_from,
            true,
        );
        (r, m.expect("monitor"))
    }

    fn calc_lethal_impl(
        &self,
        seat: u8,
        moves: &[(Move, u32)],
        critical: bool,
        move_secondary: bool,
        max_attack: u32,
        resume_from: Option<&LethalHitResult>,
        monitor: bool,
    ) -> (Vec<LethalHitResult>, Option<LethalMonitor>) {
        // deepcopy (RNG 状態ごと, `_clone(reseed=False)`)。処理区間の一時フラグは引き継がない。
        let mut b = self.clone();
        b.late_field_activation = false;
        let attacker = b
            .active(seat)
            .expect("calc_lethal: 攻撃側の席に場のポケモンが居ない");
        let defender = b.foe(attacker);
        let (initial_hp, hp, offset) = match resume_from {
            Some(r) => {
                let v = r
                    .hp_dist
                    .min_value()
                    .expect("min() arg is an empty sequence");
                b.mon_mut(defender).hp = v.max(0) as u16;
                (r.initial_hp, r.hp_dist.clone(), r.attack_count)
            }
            None => {
                let d = b.mon(defender);
                let hp = d.hp as i32;
                (
                    hp,
                    Dist::point_flags(hp, d.ability.enabled(), d.item.enabled()),
                    0,
                )
            }
        };
        let mut ctxs: Vec<(u32, LethalCtx)> = moves
            .iter()
            .map(|&(mv, n)| {
                (
                    n,
                    LethalCtx::new(attacker, defender, mv, critical, move_secondary),
                )
            })
            .collect();
        let results = lethal_loop(&mut b, initial_hp, hp, &mut ctxs, max_attack, offset);
        let mon = monitor.then(|| LethalMonitor {
            attacker: b.mon(attacker).clone(),
            defender: b.mon(defender).clone(),
        });
        (results, mon)
    }
}
