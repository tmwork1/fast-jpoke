//! `handlers/ability.py`: 先頭が「ta」行の関数 (H-ab2)。
//!
//! ストリーム内 (ta/ha/ma) で共有する private ヘルパは `pub(super)` で本ファイルに置く
//! (`pub fn` は gen_core の移植済み判定に使われるため付けない)。共通化候補は PROGRESS の H-ab2 節を参照。

#[allow(unused_imports)]
use crate::handlers::prelude::*;
use crate::state::{Gender, HpPolicy};

use super::common::{_announce_ability_triggered, _modify_by_move_condition, _prevent_volatile};

// ---------------------------------------------------------------------------
// ストリーム内共有ヘルパ (jpoke ability.py の private 関数。共通化候補)
// ---------------------------------------------------------------------------

/// `_apply_type_absorb` (`handlers/ability.py:220`, ON_BEFORE_APPLY_MOVE)。
pub(super) fn _apply_type_absorb(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
    move_type: Type,
    heal_ratio: f64,
    stats: Option<&[(Stat, i8)]>,
) -> HR<bool> {
    if c.mv.id.data().target != MoveTarget::Foe || c.mv.ty != move_type {
        return HR::cont(v);
    }
    let defender = c.defender.expect("_apply_type_absorb: defender が無い");
    _announce_ability_triggered(b, defender);
    let payload = Payload::Failure {
        mv: Some(c.mv.id),
        reason: ReasonStr::Ability(b.mon(defender).ability.id),
    };
    b.log(LogSrc::Mon(c.attacker), LogCode::MoveImmuned, payload);
    if heal_ratio > 0.0 {
        b.modify_hp(defender, HpDelta::Ratio(heal_ratio), None, HpReason::None);
    }
    if let Some(stats) = stats {
        b.modify_stats(defender, stats, Some(c.attacker), StatReason::None);
    }
    HR::stop(false)
}

/// `_SKIN_ALWAYS_EXEMPT_MOVES` (`:2100`)。しぜんのめぐみ・マルチアタックは fj-data に技が無い (到達しない)。
const _SKIN_ALWAYS_EXEMPT_MOVES: [Move; 4] = [
    Move::WeatherBall,
    Move::Judgment,
    Move::TerrainPulse,
    Move::RevelationDance,
];
/// `_SKIN_TERA_EXEMPT_MOVES` (`:2104`)。
const _SKIN_TERA_EXEMPT_MOVES: [Move; 2] = [Move::TeraBlast, Move::TeraStarstorm];

/// `_skin_is_exempt` (`:2109`)。
fn _skin_is_exempt(b: &Battle, c: &AttackCtx) -> bool {
    let name = c.mv.id;
    if _SKIN_ALWAYS_EXEMPT_MOVES.contains(&name) {
        return true;
    }
    _SKIN_TERA_EXEMPT_MOVES.contains(&name) && b.mon(c.attacker).is_terastallized
}

/// `_skin_modify_move_type` (`:2122`, ON_MODIFY_MOVE_TYPE)。
pub(super) fn _skin_modify_move_type(
    b: &Battle,
    c: &AttackCtx,
    v: Type,
    from_type: Type,
    to_type: Type,
) -> HR<Type> {
    if _skin_is_exempt(b, c) {
        return HR::cont(v);
    }
    HR::cont(if v == from_type { to_type } else { v })
}

/// `_skin_boost_power` (`:2130`, ON_CALC_POWER_MODIFIER): `move.data.type` (元のタイプ) で判定。
pub(super) fn _skin_boost_power(b: &Battle, c: &AttackCtx, v: i32, trigger_type: Type) -> HR<i32> {
    if _skin_is_exempt(b, c) {
        return HR::cont(v);
    }
    let mut v = v;
    if c.mv.id.data().type_ == trigger_type {
        v = apply_fixed_modifier(v as i64, 4915) as i32;
    }
    HR::cont(v)
}

/// `_cure_ailment_on_enable` (`:371`, ON_ABILITY_ENABLED)。
pub(super) fn _cure_ailment_on_enable(b: &mut Battle, c: &EventCtx, blocked: &[Ailment]) -> HR<()> {
    let Some(mon) = c.source else {
        return HR::cont(());
    };
    if blocked.contains(&b.mon(mon).ailment.name()) && b.remove_ailment(mon) {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(())
}

/// `_cure_volatile_on_enable` (`:393`, ON_ABILITY_ENABLED)。
pub(super) fn _cure_volatile_on_enable(
    b: &mut Battle,
    c: &EventCtx,
    blocked: &[Volatile],
) -> HR<()> {
    let Some(mon) = c.source else {
        return HR::cont(());
    };
    for &v in blocked {
        if b.mon(mon).has_volatile(v) && b.remove_volatile(mon, v, ReasonStr::Empty) {
            _announce_ability_triggered(b, mon);
        }
    }
    HR::cont(())
}

/// `_apply_contact_counter_ailment` (`:172`)。[R] 接触反応なら `random()` 1 回。
pub(super) fn _apply_contact_counter_ailment(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
    ailment: Ailment,
    chance: f64,
) -> HR<PyVal> {
    let defender = c
        .defender
        .expect("_apply_contact_counter_ailment: defender が無い");
    if b.is_contact_reaction(c) && b.rng().random() < chance {
        let opts = AilmentOpts {
            source: Some(defender),
            ..Default::default()
        };
        if b.apply_ailment(c.attacker, ailment, opts) {
            _announce_ability_triggered(b, defender);
        }
    }
    HR::cont(v)
}

/// `_deactivate_strong_weather` (`:282`)。
pub(super) fn _deactivate_strong_weather(b: &mut Battle, c: &EventCtx, weather: Weather) -> HR<()> {
    let source = c.source.expect("_deactivate_strong_weather: source が無い");
    let foe = b.foe(source);
    if b.weather() == weather && b.mon(foe).ability.name() != b.mon(source).ability.name() {
        b.remove_weather();
    }
    HR::cont(())
}

/// `_overwrite_ability_on_contact` (`:4310`)。書き換えたら true。
pub(super) fn _overwrite_ability_on_contact(
    b: &mut Battle,
    c: &mut AttackCtx,
    new_ability: Ability,
) -> bool {
    let attacker = c.attacker;
    if !b.is_contact_reaction(c) {
        return false;
    }
    let a = &b.mon(attacker).ability;
    if a.has_flag(AbilityFlag::Uncopyable)
        && !(a.id == Ability::NeutralizingGas && b.mon(attacker).has_volatile(Volatile::NoAbility))
    {
        return false;
    }
    if b.mon(attacker).ability.name() == new_ability {
        return false;
    }
    b.change_ability(attacker, new_ability);
    true
}

/// ON_HIT / ON_MOVE_KO の値 (int or bool) を Python の int として読む。
pub(super) fn _pyval_int(v: &PyVal) -> i64 {
    v.as_int().expect("int/bool 以外の値")
}

// ---------------------------------------------------------------------------
// ハンドラ
// ---------------------------------------------------------------------------

/// `たいねつ_reduce_burn_damage` (`handlers/ability.py:2467`, ON_MODIFY_NON_MOVE_DAMAGE)。
pub fn たいねつ_reduce_burn_damage(_b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if c.hp_reason == HpReason::Burn {
        v = -(apply_fixed_modifier(-(v as i64), 2048).max(1) as i32);
    }
    HR::cont(v)
}

/// `たいねつ_reduce_fire` (`:2474`, ON_CALC_ATK_MODIFIER)。
pub fn たいねつ_reduce_fire(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _modify_by_move_condition(&c.mv, v, 2048, Some(Type::Fire), None)
}

/// `たんじゅん_double_stat` (`:2481`, ON_BEFORE_MODIFY_STAT)。
pub fn たんじゅん_double_stat(
    _b: &mut Battle,
    _c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    HR::cont(v.into_iter().map(|(s, d)| (s, d * 2)).collect())
}

/// `ダウンロード_raise_stat` (`:2486`, ON_SWITCH_IN)。
pub fn ダウンロード_raise_stat(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("ダウンロード: source が無い");
    let foe = b.foe(mon);
    let f = b.mon(foe);
    let (foe_def, foe_spd) = if b.global.slots[GlobalField::WonderRoom as usize].is_active() {
        (
            f.stats[Stat::Def.idx()] as f64 * f.rank_modifier(Stat::Spd),
            f.stats[Stat::Spd.idx()] as f64 * f.rank_modifier(Stat::Def),
        )
    } else {
        (
            (f.stats[Stat::Def.idx()] as f64 * f.rank_modifier(Stat::Def)) as i64 as f64,
            (f.stats[Stat::Spd.idx()] as f64 * f.rank_modifier(Stat::Spd)) as i64 as f64,
        )
    };
    let boost = if foe_def < foe_spd {
        Stat::Atk
    } else {
        Stat::Spa
    };
    if !b
        .modify_stats(mon, &[(boost, 1)], Some(mon), StatReason::None)
        .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `だっぴ_cure_ailment` (`:2511`, ON_TURN_END)。[R] 状態異常中なら `random()` 1 回。
pub fn だっぴ_cure_ailment(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("だっぴ: source が無い");
    if !b.mon(mon).ailment.is_active() {
        return HR::cont(v);
    }
    if b.rng().random() >= 0.3 {
        return HR::cont(v);
    }
    if b.remove_ailment(mon) {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `ダルマモード_revert_form` (`:2533`, ON_SWITCH_OUT)。
pub fn ダルマモード_revert_form(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("ダルマモード: source が無い");
    if b.mon(mon).species == Species::DarmanitanZen {
        b.mon_mut(mon)
            .set_form(Species::Darmanitan, HpPolicy::KeepAbsolute);
    }
    HR::cont(v)
}

/// `ダルマモード_update_form` (`:2545`, ON_TURN_END)。
pub fn ダルマモード_update_form(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("ダルマモード: source が無い");
    let m = b.mon(mon);
    let to = if (m.hp as i32) * 2 <= m.max_hp() as i32 {
        (m.species == Species::Darmanitan).then_some(Species::DarmanitanZen)
    } else {
        (m.species == Species::DarmanitanZen).then_some(Species::Darmanitan)
    };
    if let Some(to) = to {
        b.mon_mut(mon).set_form(to, HpPolicy::KeepAbsolute);
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `ダークオーラ_boost_power` (`:2567`, ON_CALC_POWER_MODIFIER)。
pub fn ダークオーラ_boost_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if c.mv.ty != Type::Dark {
        return HR::cont(v);
    }
    let def = c.defender.expect("ダークオーラ: defender が無い");
    let aura_break = b.mon(c.attacker).ability.name() == Ability::AuraBreak
        || b.mon(def).ability.name() == Ability::AuraBreak;
    let m = if aura_break { 3072 } else { 5448 };
    HR::cont(apply_fixed_modifier(v as i64, m) as i32)
}

/// `ちからずく_boost` (`:2579`, ON_CALC_POWER_MODIFIER)。
pub fn ちからずく_boost(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _modify_by_move_condition(&c.mv, v, 5325, None, Some(MoveFlag::SecondaryEffect))
}

/// `ちからずく_disable_secondary_effect` (`:2586`, ON_MODIFY_SECONDARY_CHANCE)。
pub fn ちからずく_disable_secondary_effect(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: f64,
) -> HR<f64> {
    if c.mv.has_flag(MoveFlag::SecondaryEffect) {
        return HR::stop(0.0);
    }
    HR::cont(v)
}

/// `ちからもち_boost_physical` (`:2593`, ON_CALC_ATK_MODIFIER)。こんらん自傷 (`_こんらん`) は対象外。
pub fn ちからもち_boost_physical(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if c.mv.category == MoveCategory::Physical && c.mv.id != Move::ConfusionSelfHit {
        v = apply_fixed_modifier(v as i64, 8192) as i32;
    }
    HR::cont(v)
}

/// `ちくでん_absorb_electric` (`:2607`, ON_BEFORE_APPLY_MOVE)。
pub fn ちくでん_absorb_electric(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    _apply_type_absorb(b, c, v, Type::Electric, 0.25, None)
}

/// `ちどりあし_reduce_accuracy` (`:2612`, ON_MODIFY_ACCURACY)。
pub fn ちどりあし_reduce_accuracy(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    let def = c.defender.expect("ちどりあし: defender が無い");
    match v {
        Some(x) if b.mon(def).has_volatile(Volatile::Confusion) => {
            HR::cont(Some(apply_fixed_modifier(x as i64, 2048) as i32))
        }
        _ => HR::cont(v),
    }
}

/// `ちょすい_absorb_water` (`:2622`, ON_BEFORE_APPLY_MOVE)。
pub fn ちょすい_absorb_water(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    _apply_type_absorb(b, c, v, Type::Water, 0.25, None)
}

/// `てきおうりょく_modify_stab` (`:2627`, ON_CALC_ATK_TYPE_MODIFIER)。
pub fn てきおうりょく_modify_stab(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let tera = b.mon(c.attacker).active_tera_type();
    if tera == Some(Type::Stellar) {
        return HR::cont(v);
    }
    if tera.is_some_and(|t| c.mv.ty != t) {
        return HR::cont(v);
    }
    match v {
        6144 => HR::cont(8192),
        8192 => HR::cont(9216),
        _ => HR::cont(v),
    }
}

/// `テクニシャン_boost_power` (`:2653`, ON_CALC_POWER_MODIFIER)。
pub fn テクニシャン_boost_power(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if c.mv.id == Move::ConfusionSelfHit {
        return HR::cont(v);
    }
    let Some(power) = c.mv.base_power else {
        return HR::cont(v);
    };
    let mut v = v;
    if power <= 60 {
        v = apply_fixed_modifier(v as i64, 6144) as i32;
    }
    HR::cont(v)
}

/// `てつのこぶし_modify_power` (`:2680`, ON_CALC_POWER_MODIFIER)。
pub fn てつのこぶし_modify_power(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _modify_by_move_condition(&c.mv, v, 4915, None, Some(MoveFlag::Punch))
}

/// `テラスシェル_overwrite_type_modifier` (`:2685`, ON_CALC_DEF_TYPE_MODIFIER)。
pub fn テラスシェル_overwrite_type_modifier(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    let d = b.mon(c.defender.expect("テラスシェル: defender が無い"));
    let mut v = v;
    if d.hp == d.max_hp() {
        v = v.min(2048);
    }
    HR::cont(v)
}

/// `テラスチェンジ_form_change_on_entry` (`:2692`, ON_SWITCH_IN)。
pub fn テラスチェンジ_form_change_on_entry(
    b: &mut Battle,
    c: &mut EventCtx,
    v: (),
) -> HR<()> {
    let mon = c.source.expect("テラスチェンジ: source が無い");
    if b.mon(mon).species != Species::Terapagos {
        return HR::cont(v);
    }
    b.mon_mut(mon)
        .set_form(Species::TerapagosTerastal, HpPolicy::KeepAbsolute);
    _announce_ability_triggered(b, mon);
    HR::cont(v)
}

/// `てんきや_sync_form` (`:2702`, ON_ABILITY_ENABLED / ON_FIELD_CHANGE / ON_SWITCH_IN)。
pub fn てんきや_sync_form(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("てんきや: source が無い");
    if !matches!(
        b.mon(mon).species,
        Species::Castform
            | Species::CastformSunny
            | Species::CastformRainy
            | Species::CastformSnowy
    ) {
        return HR::cont(v);
    }
    if !b.is_active(mon) {
        return HR::cont(v);
    }
    let form = match b.weather() {
        Weather::Sun | Weather::DesolateLand => Species::CastformSunny,
        Weather::Rain | Weather::PrimordialSea => Species::CastformRainy,
        Weather::Snow => Species::CastformSnowy,
        _ => Species::Castform,
    };
    if b.mon_mut(mon)
        .set_form_ex(form, HpPolicy::KeepAbsolute, false)
    {
        for vol in [
            Volatile::Soak,
            Volatile::ForestsCurse,
            Volatile::TrickOrTreat,
        ] {
            b.remove_volatile(mon, vol, ReasonStr::Empty);
        }
        b.mon_mut(mon).mem_switch.move_override_types = None;
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `てんねん_ignore_accuracy` (`:2723`, ON_GET_STAT_RANK): 値 = (命中ランク, 回避ランク)。
pub fn てんねん_ignore_accuracy(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    v: (i8, i8),
) -> HR<(i8, i8)> {
    HR::cont((0, v.1))
}

/// `てんねん_ignore_evasion` (`:2729`, ON_GET_STAT_RANK)。
pub fn てんねん_ignore_evasion(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    v: (i8, i8),
) -> HR<(i8, i8)> {
    HR::cont((v.0, 0))
}

/// `てんねん_ignore_rank` (`:2735`, ON_CALC_ATK_RANK_MODIFIER / ON_CALC_DEF_RANK_MODIFIER)。
pub fn てんねん_ignore_rank(_b: &mut Battle, _c: &mut AttackCtx, _v: f64) -> HR<f64> {
    HR::cont(1.0)
}

/// `てんのめぐみ_boost_secondary_chance` (`:2740`, ON_MODIFY_SECONDARY_CHANCE)。
pub fn てんのめぐみ_boost_secondary_chance(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    v: f64,
) -> HR<f64> {
    HR::cont(1.0f64.min(v * 2.0))
}

/// `デルタストリーム_activate_weather` (`:2745`)。
pub fn デルタストリーム_activate_weather(
    b: &mut Battle,
    c: &mut EventCtx,
    v: (),
) -> HR<()> {
    super::common::_activate_weather(b, c.source, v, Weather::DeltaStream, 1)
}

/// `デルタストリーム_deactivate_strong_weather` (`:2749`)。
pub fn デルタストリーム_deactivate_strong_weather(
    b: &mut Battle,
    c: &mut EventCtx,
    _v: (),
) -> HR<()> {
    _deactivate_strong_weather(b, c, Weather::DeltaStream)
}

/// `でんきエンジン_absorb_electric` (`:2753`, ON_BEFORE_APPLY_MOVE)。
pub fn でんきエンジン_absorb_electric(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    _apply_type_absorb(b, c, v, Type::Electric, 0.0, Some(&[(Stat::Spe, 1)]))
}

fn _charge(b: &mut Battle, mon: MonRef) {
    let init = VolatileInit {
        source: Some(mon),
        ..Default::default()
    };
    b.apply_volatile(mon, Volatile::Charge, init);
    _announce_ability_triggered(b, mon);
}

/// `でんきにかえる_charge_on_hit` (`:2758`, ON_DAMAGE_HIT)。
pub fn でんきにかえる_charge_on_hit(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let mon = c.defender.expect("でんきにかえる: defender が無い");
    if !b.mon(mon).alive() {
        return HR::cont(v);
    }
    _charge(b, mon);
    HR::cont(v)
}

/// `でんきにかえる_charge_on_zero_damage` (`:2774`, ON_HIT)。
pub fn でんきにかえる_charge_on_zero_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if _pyval_int(&v) > 0 || c.substitute_damage != 0 {
        return HR::cont(v);
    }
    let mon = c.defender.expect("でんきにかえる: defender が無い");
    _charge(b, mon);
    HR::cont(v)
}

/// `とうそうしん_modify_power` (`:2789`, ON_CALC_POWER_MODIFIER)。
pub fn とうそうしん_modify_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if c.mv.id == Move::ConfusionSelfHit {
        return HR::cont(v);
    }
    let a = b.mon(c.attacker).gender;
    let d = c.defender.map_or(Gender::None, |d| b.mon(d).gender);
    if a == Gender::None || d == Gender::None {
        return HR::cont(v);
    }
    let m = if a == d { 5120 } else { 3072 };
    HR::cont(apply_fixed_modifier(v as i64, m) as i32)
}

/// `とくじょう_boost_C` (`:2808`, ON_SWITCH_IN / ON_ABILITY_ENABLED)。
pub fn とくじょう_boost_C(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("とくじょう: source が無い");
    if !b
        .modify_stats(mon, &[(Stat::Spa, 1)], Some(mon), StatReason::None)
        .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `とびだすなかみ_retaliate_on_ko` (`:2820`, ON_MOVE_KO)。
pub fn とびだすなかみ_retaliate_on_ko(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let attacker = c.attacker;
    if b.mon(attacker).fainted() {
        return HR::cont(v);
    }
    let hp_before = if c.defender_hp_before_move != 0 {
        c.defender_hp_before_move as i64
    } else {
        _pyval_int(&v).abs()
    };
    if hp_before <= 0 {
        return HR::cont(v);
    }
    b.modify_hp(
        attacker,
        HpDelta::Value(-(hp_before as i32)),
        None,
        HpReason::None,
    );
    let def = c.defender.expect("とびだすなかみ: defender が無い");
    _announce_ability_triggered(b, def);
    HR::cont(v)
}

/// `とびだすなかみ_save_hp` (`:2838`, ON_BEGIN_MOVE)。
pub fn とびだすなかみ_save_hp(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    let def = c.defender.expect("とびだすなかみ: defender が無い");
    c.defender_hp_before_move = b.mon(def).hp as i32;
    HR::cont(v)
}

/// `とびだすハバネロ_burn_attacker` (`:2844`, ON_DAMAGE_HIT)。
pub fn とびだすハバネロ_burn_attacker(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if c.substitute_damage != 0 {
        return HR::cont(v);
    }
    let opts = AilmentOpts {
        source: c.defender,
        ..Default::default()
    };
    if b.apply_ailment(c.attacker, Ailment::Burn, opts) {
        _announce_ability_triggered(b, c.defender.expect("とびだすハバネロ: defender が無い"));
    }
    HR::cont(v)
}

/// `トランジスタ_modify_atk` (`:2860`, ON_CALC_ATK_MODIFIER)。
pub fn トランジスタ_modify_atk(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _modify_by_move_condition(&c.mv, v, 5325, Some(Type::Electric), None)
}

/// `とれないにおい_overwrite_attacker_ability` (`:2865`, ON_DAMAGE_HIT)。
pub fn とれないにおい_overwrite_attacker_ability(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if _overwrite_ability_on_contact(b, c, Ability::LingeringAroma) {
        _announce_ability_triggered(b, c.defender.expect("とれないにおい: defender が無い"));
    }
    HR::cont(v)
}

/// `_トレース_try_copy` (`:2872`)。
fn _トレース_try_copy(b: &mut Battle, mon: MonRef) {
    let foe = b.foe(mon);
    if b.mon(foe).fainted() {
        return;
    }
    let a = &b.mon(foe).ability;
    let copied = a.id;
    if copied == Ability::None || a.has_flag(AbilityFlag::Uncopyable) {
        return;
    }
    b.change_ability(mon, copied);
}

/// `トレース_copy_ability` (`:2893`, ON_SWITCH_IN / ON_ABILITY_ENABLED)。
pub fn トレース_copy_ability(b: &mut Battle, c: &mut EventCtx, _v: ()) -> HR<()> {
    _トレース_try_copy(b, c.source.expect("トレース: source が無い"));
    HR::cont(())
}

/// `トレース_copy_ability_on_foe_change` (`:2900`): source は相手 (登場・有効化した側)。
pub fn トレース_copy_ability_on_foe_change(b: &mut Battle, c: &mut EventCtx, _v: ()) -> HR<()> {
    let holder = b.foe(c.source.expect("トレース: source が無い"));
    _トレース_try_copy(b, holder);
    HR::cont(())
}

/// `どくくぐつ_confuse_on_poison` (`:2911`, ON_APPLY_AILMENT)。[R] apply_confusion 内で randint。
pub fn どくくぐつ_confuse_on_poison(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Ailment,
) -> HR<Ailment> {
    if !matches!(v, Ailment::Poison | Ailment::Toxic) {
        return HR::cont(v);
    }
    if !c.is_foe_target() {
        return HR::cont(v);
    }
    let Some(target) = c.target else {
        return HR::cont(v);
    };
    if b.apply_confusion(Some(target), c.source) {
        _announce_ability_triggered(b, c.source.expect("どくくぐつ: source が無い"));
    }
    HR::cont(v)
}

/// `どくげしょう_set_toxic_spikes` (`:2929`, ON_HIT): 攻撃者側の場にどくびし 1 層。
pub fn どくげしょう_set_toxic_spikes(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if c.mv.category != MoveCategory::Physical {
        return HR::cont(v);
    }
    if c.substitute_damage != 0 {
        return HR::cont(v);
    }
    if !b.activate_side(c.attacker.seat(), SideField::ToxicSpikes, 1) {
        return HR::cont(v);
    }
    _announce_ability_triggered(b, c.defender.expect("どくげしょう: defender が無い"));
    HR::cont(v)
}

/// `どくしゅ_maybe_poison_on_contact` (`:2946`, ON_DAMAGE_HIT)。
/// [R] 接触なら `random()` → (その後) resolve_secondary_chance の順 (Python の比較の評価順)。
pub fn どくしゅ_maybe_poison_on_contact(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if !b.is_contact(c) {
        return HR::cont(v);
    }
    let r = b.rng().random();
    if r >= b.resolve_secondary_chance(c, 0.3, AtkRole::Defender) {
        return HR::cont(v);
    }
    let def = c.defender.expect("どくしゅ: defender が無い");
    let opts = AilmentOpts {
        source: Some(c.attacker),
        ..Default::default()
    };
    if b.apply_ailment(def, Ailment::Poison, opts) {
        _announce_ability_triggered(b, c.attacker);
    }
    HR::cont(v)
}

/// `どくのくさり_maybe_badly_poison` (`:2972`, ON_HIT)。
pub fn どくのくさり_maybe_badly_poison(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if c.substitute_damage != 0 {
        return HR::cont(v);
    }
    let r = b.rng().random();
    if r < b.resolve_secondary_chance(c, 0.3, AtkRole::Defender) {
        let def = c.defender.expect("どくのくさり: defender が無い");
        let opts = AilmentOpts {
            source: Some(c.attacker),
            ..Default::default()
        };
        b.apply_ailment(def, Ailment::Toxic, opts);
    }
    HR::cont(v)
}

/// `どくのトゲ_maybe_poison_attacker` (`:2987`, ON_HIT)。
pub fn どくのトゲ_maybe_poison_attacker(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if c.substitute_damage != 0 {
        return HR::cont(v);
    }
    _apply_contact_counter_ailment(b, c, v, Ailment::Poison, 0.3)
}

/// `どくぼうそう_modify_power` (`:2998`, ON_CALC_POWER_MODIFIER)。
pub fn どくぼうそう_modify_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if b.mon(c.attacker)
        .has_ailment(&[Ailment::Poison, Ailment::Toxic])
        && c.mv.category == MoveCategory::Physical
    {
        v = apply_fixed_modifier(v as i64, 8192) as i32;
    }
    HR::cont(v)
}

/// `どしょく_absorb_ground` (`:3008`, ON_BEFORE_APPLY_MOVE)。
pub fn どしょく_absorb_ground(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    _apply_type_absorb(b, c, v, Type::Ground, 0.25, None)
}

/// `ドラゴンスキン_modify_move_type` (`:3013`)。
pub fn ドラゴンスキン_modify_move_type(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Type,
) -> HR<Type> {
    _skin_modify_move_type(b, c, v, Type::Normal, Type::Dragon)
}

/// `ドラゴンスキン_modify_power` (`:3017`)。
pub fn ドラゴンスキン_modify_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _skin_boost_power(b, c, v, Type::Normal)
}

/// `どんかん_block_intimidate` (`:3021`, ON_BEFORE_MODIFY_STAT)。
pub fn どんかん_block_intimidate(
    _b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    if c.stat_reason == StatReason::Intimidate {
        return HR::cont(StatDelta::new());
    }
    HR::cont(v)
}

/// `どんかん_cure_volatile_on_enable` (`:3028`, ON_ABILITY_ENABLED)。
pub fn どんかん_cure_volatile_on_enable(b: &mut Battle, c: &mut EventCtx, _v: ()) -> HR<()> {
    _cure_volatile_on_enable(b, c, &[Volatile::Taunt, Volatile::Attract])
}

/// `どんかん_prevent_volatile` (`:3036`, ON_BEFORE_APPLY_VOLATILE)。
pub fn どんかん_prevent_volatile(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    _prevent_volatile(b, c, v, Some(&[Volatile::Taunt, Volatile::Attract]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;

    pub(crate) fn with_ability(sp: Species, a: Ability) -> crate::state::PokemonBuild {
        let mut p = mon(sp, Move::Tackle);
        p.ability = a;
        p
    }

    #[test]
    fn heatproof_burn_damage_halved_min1() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = EventCtx {
            target: Some(active(&b, 0)),
            hp_reason: HpReason::Burn,
            ..Default::default()
        };
        assert_eq!(たいねつ_reduce_burn_damage(&mut b, &mut c, -12).value, -6);
        assert_eq!(たいねつ_reduce_burn_damage(&mut b, &mut c, -1).value, -1);
        c.hp_reason = HpReason::Poison;
        assert_eq!(たいねつ_reduce_burn_damage(&mut b, &mut c, -12).value, -12);
    }

    #[test]
    fn simple_doubles_in_order() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = EventCtx::default();
        let v = stats(&[(Stat::Def, -2), (Stat::Atk, 1)]);
        assert_eq!(
            たんじゅん_double_stat(&mut b, &mut c, v).value,
            stats(&[(Stat::Def, -4), (Stat::Atk, 2)])
        );
    }

    /// jpoke test_ダウンロード_能力アップ: 相手の ぼうぎょ < とくぼう なら こうげき。
    #[test]
    fn download_raises_by_lower_defense() {
        // ラッキー: ぼうぎょ 5 / とくぼう 105 → こうげき
        let b = battle_with(
            with_ability(Species::Pikachu, Ability::Download),
            mon(Species::Chansey, Move::Tackle),
        );
        let me = b.mon(active(&b, 0));
        assert_eq!(me.boosts[Stat::Atk.idx()], 1);
        assert_eq!(me.boosts[Stat::Spa.idx()], 0);
        assert!(log_codes(&b).contains(&LogCode::AbilityTriggered));
    }

    #[test]
    fn shed_skin_consumes_one_random_when_ailing() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let m = active(&b, 0);
        let mut c = EventCtx::source(m);
        // 状態異常なし: 乱数を引かない
        let mut r = b.clone();
        だっぴ_cure_ailment(&mut b, &mut c, ());
        assert_eq!(b.rng().random(), r.rng().random());
        b.mon_mut(m).ailment = crate::state::AilmentState::new(Ailment::Paralysis, None);
        let mut r = b.clone();
        let x = r.rng().random();
        だっぴ_cure_ailment(&mut b, &mut c, ());
        assert_eq!(b.mon(m).ailment.id == Ailment::None, x < 0.3);
        assert_eq!(b.rng().random(), r.rng().random());
    }

    #[test]
    fn sheer_force_power_and_secondary() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Flamethrower);
        assert_eq!(ちからずく_boost(&mut b, &mut c, 4096).value, 5325);
        assert_eq!(
            ちからずく_disable_secondary_effect(&mut b, &mut c, 0.1),
            HR::stop(0.0)
        );
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(ちからずく_boost(&mut b, &mut c, 4096).value, 4096);
    }

    /// jpoke: ちくでん はでんき技を無効化し 1/4 回復。
    #[test]
    fn volt_absorb_heals_and_stops() {
        let mut b = battle_with(
            mon(Species::Pikachu, Move::Thunderbolt),
            with_ability(Species::Pikachu, Ability::VoltAbsorb),
        );
        let d = foe_of(&b, 0);
        b.mon_mut(d).hp = 1;
        let mut c = attack_ctx(&b, 0, Move::Thunderbolt);
        assert_eq!(
            ちくでん_absorb_electric(&mut b, &mut c, true),
            HR::stop(false)
        );
        let m = b.mon(d);
        assert_eq!(m.hp, 1 + m.max_hp() / 4);
        assert!(log_codes(&b).contains(&LogCode::MoveImmuned));
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            ちくでん_absorb_electric(&mut b, &mut c, true),
            HR::cont(true)
        );
    }

    #[test]
    fn volt_absorb_in_battle() {
        let mut b = battle_with(
            mon(Species::Pikachu, Move::Thunderbolt),
            with_ability(Species::Pikachu, Ability::VoltAbsorb),
        );
        let d = foe_of(&b, 0);
        let max = b.mon(d).max_hp();
        b.step([Command::Move(0), Command::Move(0)]);
        assert_eq!(b.mon(d).hp, max);
        assert!(!b.unsupported);
    }

    #[test]
    fn adaptability_stab() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Thunderbolt);
        assert_eq!(てきおうりょく_modify_stab(&mut b, &mut c, 6144).value, 8192);
        assert_eq!(てきおうりょく_modify_stab(&mut b, &mut c, 8192).value, 9216);
        assert_eq!(てきおうりょく_modify_stab(&mut b, &mut c, 4096).value, 4096);
        let a = active(&b, 0);
        b.mon_mut(a).tera_type = Type::Stellar;
        b.mon_mut(a).is_terastallized = true;
        assert_eq!(てきおうりょく_modify_stab(&mut b, &mut c, 6144).value, 6144);
        b.mon_mut(a).tera_type = Type::Water;
        assert_eq!(てきおうりょく_modify_stab(&mut b, &mut c, 6144).value, 6144);
    }

    #[test]
    fn technician_uses_current_base_power() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(テクニシャン_boost_power(&mut b, &mut c, 4096).value, 6144);
        c.mv.base_power = Some(61);
        assert_eq!(テクニシャン_boost_power(&mut b, &mut c, 4096).value, 4096);
        c.mv.base_power = None;
        assert_eq!(テクニシャン_boost_power(&mut b, &mut c, 4096).value, 4096);
    }

    #[test]
    fn unaware_ranks() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            てんねん_ignore_accuracy(&mut b, &mut c, (2, 3)).value,
            (0, 3)
        );
        assert_eq!(
            てんねん_ignore_evasion(&mut b, &mut c, (2, 3)).value,
            (2, 0)
        );
        assert_eq!(てんねん_ignore_rank(&mut b, &mut c, 2.0).value, 1.0);
    }

    #[test]
    fn electromorphosis_charges() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        でんきにかえる_charge_on_zero_damage(&mut b, &mut c, PyVal::Int(5));
        assert!(!b.mon(foe_of(&b, 0)).has_volatile(Volatile::Charge));
        でんきにかえる_charge_on_hit(&mut b, &mut c, PyVal::Int(5));
        assert!(b.mon(foe_of(&b, 0)).has_volatile(Volatile::Charge));
    }

    /// jpoke: とびだすなかみ は技を受ける前の HP 分を攻撃者に返す。
    #[test]
    fn innards_out_retaliates_with_hp_before() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        let d = foe_of(&b, 0);
        b.mon_mut(d).hp = 30;
        とびだすなかみ_save_hp(&mut b, &mut c, ());
        assert_eq!(c.defender_hp_before_move, 30);
        let a = active(&b, 0);
        let hp = b.mon(a).hp;
        とびだすなかみ_retaliate_on_ko(&mut b, &mut c, PyVal::Int(-30));
        assert_eq!(b.mon(a).hp, hp - 30);
    }

    #[test]
    fn trace_copies_foe_ability() {
        let b = battle_with(
            with_ability(Species::Pikachu, Ability::Trace),
            with_ability(Species::Pikachu, Ability::Heatproof),
        );
        assert_eq!(b.mon(active(&b, 0)).ability.id, Ability::Heatproof);
        assert!(!b.unsupported);
    }

    #[test]
    fn trace_does_not_copy_uncopyable() {
        let b = battle_with(
            with_ability(Species::Pikachu, Ability::Trace),
            with_ability(Species::Pikachu, Ability::Trace),
        );
        assert_eq!(b.mon(active(&b, 0)).ability.id, Ability::Trace);
    }

    #[test]
    fn poison_touch_random_then_chance() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        b.test.secondary_chance = Some(1.0);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        どくしゅ_maybe_poison_on_contact(&mut b, &mut c, PyVal::Int(1));
        assert_eq!(b.mon(foe_of(&b, 0)).ailment.id, Ailment::Poison);
        // 非接触: 乱数を引かない
        let mut c = attack_ctx(&b, 0, Move::Thunderbolt);
        let mut r = b.clone();
        どくしゅ_maybe_poison_on_contact(&mut b, &mut c, PyVal::Int(1));
        assert_eq!(b.rng().random(), r.rng().random());
    }

    #[test]
    fn oblivious_blocks_intimidate_and_taunt() {
        let b = battle_with(
            with_ability(Species::Pikachu, Ability::Intimidate),
            with_ability(Species::Pikachu, Ability::Oblivious),
        );
        assert_eq!(b.mon(foe_of(&b, 0)).boosts[Stat::Atk.idx()], 0);
        let mut b = b;
        let f = foe_of(&b, 0);
        let mut c = EventCtx::target(f);
        assert_eq!(
            どんかん_prevent_volatile(&mut b, &mut c, Volatile::Taunt),
            HR::stop(Volatile::None)
        );
    }

    #[test]
    fn skin_converts_normal() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            ドラゴンスキン_modify_move_type(&mut b, &mut c, Type::Normal).value,
            Type::Dragon
        );
        assert_eq!(
            ドラゴンスキン_modify_power(&mut b, &mut c, 4096).value,
            4915
        );
        let mut c = attack_ctx(&b, 0, Move::WeatherBall);
        assert_eq!(
            ドラゴンスキン_modify_move_type(&mut b, &mut c, Type::Normal).value,
            Type::Normal
        );
    }
}
