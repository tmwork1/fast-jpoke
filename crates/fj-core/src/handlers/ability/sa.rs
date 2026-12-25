//! `handlers/ability.py`: 先頭が「sa」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;
use crate::state::HpPolicy;

use super::common::*;
use super::common::{
    _activate_terrain, _activate_weather, _announce_ability_effect_ended,
    _announce_ability_triggered, _block_stat_drop_by_foe, _prevent_volatile,
};

/// `サイコメイカー_activate_terrain` (`handlers/ability.py:1725`)。
pub fn サイコメイカー_activate_terrain(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _activate_terrain(b, c.source, v, Terrain::PsychicTerrain, 5)
}

/// `さいせいりょく_heal_on_withdraw` (`:1729`)。
pub fn さいせいりょく_heal_on_withdraw(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    if b.modify_hp(mon, HpDelta::Ratio(1.0 / 3.0), None, HpReason::BenchHeal) != 0 {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `さまようたましい_swap_ability_on_contact` (`:1737`)。
pub fn さまようたましい_swap_ability_on_contact(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let attacker = c.attacker;
    if !b.is_contact_reaction(c) {
        return HR::cont(v);
    }
    let a = &b.mon(attacker).ability;
    if b.mon(attacker).fainted()
        || (a.has_flag(AbilityFlag::Protected) && a.id != Ability::GulpMissile)
        || matches!(a.id, Ability::NeutralizingGas | Ability::HungerSwitch)
    {
        return HR::cont(v);
    }
    let Some(defender) = c.defender else {
        return HR::cont(v);
    };
    b.swap_ability(defender, attacker);
    if b.mon(defender).ability.id == Ability::Pickpocket {
        super::wa::わるいてぐせ_steal_item(b, c, v.clone());
    }
    HR::cont(v)
}

/// `さめはだ_chip_contact_attacker` (`:1768`)。
pub fn さめはだ_chip_contact_attacker(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    _apply_contact_counter_chip(b, c, v, 1.0 / 8.0)
}

/// `サンパワー_modify_atk` (`:1773`)。
pub fn サンパワー_modify_atk(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if is_sunny(b.weather_for(c.attacker)) && c.mv.category == MoveCategory::Special {
        v = apply_fixed_modifier(v as i64, 6144) as i32;
    }
    HR::cont(v)
}

/// `サンパワー_take_sun_damage` (`:1785`)。
pub fn サンパワー_take_sun_damage(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    if !is_sunny(b.weather_for(mon)) {
        return HR::cont(v);
    }
    if b.modify_hp(mon, HpDelta::Ratio(-1.0 / 8.0), None, HpReason::None) != 0 {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `サーフテール_modify_speed` (`:1798`)。
pub fn サーフテール_modify_speed(b: &mut Battle, _c: &mut EventCtx, v: i32) -> HR<i32> {
    HR::cont(if b.terrain() == Terrain::ElectricTerrain {
        v * 2
    } else {
        v
    })
}

/// `しぜんかいふく_cure_ailment` (`:1805`)。
pub fn しぜんかいふく_cure_ailment(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    if b.remove_ailment(mon) {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `しめりけ_block_explosion_foe` (`:1814`)。
pub fn しめりけ_block_explosion_foe(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if c.mv.has_flag(MoveFlag::Explosion) {
        let def = c.defender.expect("defender が無い");
        _announce_ability_triggered(b, def);
        log_move_failure(b, c, LogCode::MoveFailed, ReasonStr::Static("しめりけ"));
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `しめりけ_block_explosion_self` (`:1827`)。
pub fn しめりけ_block_explosion_self(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if c.mv.has_flag(MoveFlag::Explosion) {
        _announce_ability_triggered(b, c.attacker);
        log_move_failure(b, c, LogCode::MoveFailed, ReasonStr::Static("しめりけ"));
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `しゅうかく_restore_berry` (`:1840`): [R] 条件を満たすとき `random()` 1 回。
pub fn しゅうかく_restore_berry(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    let item = b.mon(mon).mem_battle.last_lost_item;
    if !item.name().ends_with("のみ") || b.mon(mon).has_item(None, false) {
        return HR::cont(v);
    }
    let chance = if is_sunny(b.weather_for(mon)) {
        1.0
    } else {
        0.5
    };
    if !b.event_chance(crate::state::Event::AbilityTrigger, mon, chance) {
        return HR::cont(v);
    }
    b.gain_item(mon, item);
    _announce_ability_triggered(b, mon);
    HR::cont(v)
}

/// `しょうりのほし_modify_accuracy` (`:1870`)。
pub fn しょうりのほし_modify_accuracy(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    match v {
        Some(x) if !c.mv.has_flag(MoveFlag::Ohko) => {
            HR::cont(Some(apply_fixed_modifier(x as i64, 4506) as i32))
        }
        _ => HR::cont(v),
    }
}

/// `しろのいななき_boost` (`:1880`)。
pub fn しろのいななき_boost(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    _boost_on_move_ko(b, c, v, &[(Stat::Atk, 1)])
}

/// `しんがん_ghost_immune_bypass` (`:1885`)。
pub fn しんがん_ghost_immune_bypass(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    ghost_immune_bypass(b, c, v)
}

/// `シンクロ_return_ailment` (`:1902`, ON_APPLY_AILMENT)。
pub fn シンクロ_return_ailment(b: &mut Battle, c: &mut EventCtx, v: Ailment) -> HR<Ailment> {
    if !matches!(
        v,
        Ailment::Poison | Ailment::Toxic | Ailment::Paralysis | Ailment::Burn
    ) {
        return HR::cont(v);
    }
    if !c.is_foe_target() {
        return HR::cont(v);
    }
    let Some(foe) = c.source else {
        return HR::cont(v);
    };
    let opts = AilmentOpts {
        source: c.target,
        ..Default::default()
    };
    if b.apply_ailment(foe, v, opts) {
        _announce_ability_triggered(b, c.target.expect("target が無い"));
    }
    HR::cont(v)
}

/// `シンプル_modify_stat_delta` (`:1926`)。
pub fn シンプル_modify_stat_delta(
    _b: &mut Battle,
    _c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    HR::cont(v.into_iter().map(|(s, d)| (s, d * 2)).collect())
}

/// `しんりょくもうかげきりゅうむしのしらせ_modify_atk` (`:1949`)。
pub fn しんりょくもうかげきりゅうむしのしらせ_modify_atk(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    let a = b.mon(c.attacker);
    let required = match a.ability.name() {
        Ability::Overgrow => Some(Type::Grass),
        Ability::Blaze => Some(Type::Fire),
        Ability::Torrent => Some(Type::Water),
        Ability::Swarm => Some(Type::Bug),
        _ => None,
    };
    let mut v = v;
    if a.hp as i32 * 3 <= a.max_hp() as i32 && Some(c.mv.ty) == required {
        v = apply_fixed_modifier(v as i64, 6144) as i32;
    }
    HR::cont(v)
}

/// `_じきゅうりょく_apply_boost` (`:1961`)。
fn _じきゅうりょく_apply_boost(b: &mut Battle, c: &AttackCtx) {
    let mon = c.defender.expect("defender が無い");
    if !b
        .modify_stats(mon, &[(Stat::Def, 1)], Some(c.attacker), StatReason::None)
        .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
}

/// `じきゅうりょく_boost_B_on_damage_hit` (`:1968`)。
pub fn じきゅうりょく_boost_B_on_damage_hit(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    _じきゅうりょく_apply_boost(b, c);
    HR::cont(v)
}

/// `じきゅうりょく_boost_B_on_hit` (`:1981`, ON_HIT): 実 HP ダメージ 0 以下のときのみ。
pub fn じきゅうりょく_boost_B_on_hit(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if v.as_int().unwrap_or(0) > 0 || c.substitute_damage != 0 {
        return HR::cont(v);
    }
    _じきゅうりょく_apply_boost(b, c);
    HR::cont(v)
}

/// `じゅうなん_cure_paralysis_on_enable` (`:1995`)。
pub fn じゅうなん_cure_paralysis_on_enable(
    b: &mut Battle,
    c: &mut EventCtx,
    _v: (),
) -> HR<()> {
    _cure_ailment_on_enable(b, c, &[Ailment::Paralysis])
}

/// `じょうききかん_max_boost_speed` (`:2003`)。
pub fn じょうききかん_max_boost_speed(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if !matches!(c.mv.ty, Type::Water | Type::Fire) {
        return HR::cont(v);
    }
    let mon = c.defender.expect("defender が無い");
    if !b
        .modify_stats(mon, &[(Stat::Spe, 6)], Some(c.attacker), StatReason::None)
        .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `じょおうのいげん_block_priority` (`:2017`)。
pub fn じょおうのいげん_block_priority(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    if !targets_foe(&c.mv) {
        return HR::cont(v);
    }
    let pr = b.calc_move_priority(c.attacker, &c.mv);
    if pr <= 0 {
        return HR::cont(v);
    }
    let def = c.defender.expect("defender が無い");
    _announce_ability_triggered(b, def);
    let reason = ReasonStr::Ability(b.mon(def).ability.id);
    log_move_failure(b, c, LogCode::MoveFailed, reason);
    HR::stop(false)
}

/// `じりょく_check_trapped` (`:2037`)。
pub fn じりょく_check_trapped(b: &mut Battle, c: &mut EventCtx, _v: bool) -> HR<bool> {
    let result = match c.source {
        Some(s) => b.has_type(s, Type::Steel) && !b.has_type(s, Type::Ghost),
        None => false,
    };
    HR::cont(result)
}

/// `じんばいったい_boost` (`:2060`)。
pub fn じんばいったい_boost(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let stat = if b.mon(c.attacker).name() == Species::CalyrexIce {
        Stat::Atk
    } else {
        Stat::Spa
    };
    _boost_on_move_ko(b, c, v, &[(stat, 1)])
}

/// `すいすい_modify_speed` (`:2068`)。
pub fn すいすい_modify_speed(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    let mon = c.source.expect("source が無い");
    HR::cont(if is_rainy(b.weather_for(mon)) {
        v * 2
    } else {
        v
    })
}

/// `すいほう_boost_water` (`:2077`)。
pub fn すいほう_boost_water(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if c.mv.ty == Type::Water {
        v = apply_fixed_modifier(v as i64, 8192) as i32;
    }
    HR::cont(v)
}

/// `すいほう_cure_burn_on_enable` (`:2084`)。
pub fn すいほう_cure_burn_on_enable(b: &mut Battle, c: &mut EventCtx, _v: ()) -> HR<()> {
    _cure_ailment_on_enable(b, c, &[Ailment::Burn])
}

/// `すいほう_reduce_fire` (`:2092`)。
pub fn すいほう_reduce_fire(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if c.mv.ty == Type::Fire {
        v = apply_fixed_modifier(v as i64, 2048) as i32;
    }
    HR::cont(v)
}

/// `スイートベール_prevent_volatile` (`:2099`)。
pub fn スイートベール_prevent_volatile(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    _prevent_volatile(b, c, v, Some(&[Volatile::YawnState]))
}

/// `スカイスキン_modify_move_type` (`:2139`)。
pub fn スカイスキン_modify_move_type(b: &mut Battle, c: &mut AttackCtx, v: Type) -> HR<Type> {
    _skin_modify_move_type(b, c, v, Type::Normal, Type::Flying)
}

/// `スカイスキン_modify_power` (`:2143`)。
pub fn スカイスキン_modify_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _skin_boost_power(b, c, v, Type::Normal)
}

/// `スキルリンク_modify_hit_check_each_time` (`:2147`)。
pub fn スキルリンク_modify_hit_check_each_time(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    _v: bool,
) -> HR<bool> {
    HR::cont(false)
}

/// `スキルリンク_modify_hit_count` (`:2152`)。
pub fn スキルリンク_modify_hit_count(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mh = max_hits(&c.mv);
    HR::cont(if mh > 1 { mh as i32 } else { v })
}

/// `すじがねいり_bypass_substitute` (`:2159`)。
pub fn すじがねいり_bypass_substitute(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    _v: bool,
) -> HR<bool> {
    HR::stop(false)
}

/// `すてみ_boost_power` (`:2164`)。
pub fn すてみ_boost_power(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if c.mv.has_flag(MoveFlag::Recoil) {
        v = apply_fixed_modifier(v as i64, 4915) as i32;
    }
    HR::cont(v)
}

/// `スナイパー_boost_critical` (`:2171`)。
pub fn スナイパー_boost_critical(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if c.critical {
        v = apply_fixed_modifier(v as i64, 6144) as i32;
    }
    HR::cont(v)
}

/// `すなおこし_activate_weather` (`:2178`)。
pub fn すなおこし_activate_weather(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _activate_weather(b, c.source, v, Weather::Sandstorm, 5)
}

/// `すなかき_ignore_sandstorm_damage` (`:2182`)。
pub fn すなかき_ignore_sandstorm_damage(_b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    _ignore_sandstorm_damage(c, v)
}

/// `すなかき_modify_speed` (`:2187`)。
pub fn すなかき_modify_speed(b: &mut Battle, _c: &mut EventCtx, v: i32) -> HR<i32> {
    HR::cont(if b.weather() == Weather::Sandstorm {
        v * 2
    } else {
        v
    })
}

/// `すながくれ_ignore_sandstorm_damage` (`:2204`)。
pub fn すながくれ_ignore_sandstorm_damage(
    _b: &mut Battle,
    c: &mut EventCtx,
    v: i32,
) -> HR<i32> {
    _ignore_sandstorm_damage(c, v)
}

/// `すながくれ_reduce_accuracy` (`:2209`)。value=None (必中) なら天候を問い合わせない (短絡評価)。
pub fn すながくれ_reduce_accuracy(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if let Some(x) = v {
        if b.weather() == Weather::Sandstorm && !c.mv.has_flag(MoveFlag::Ohko) {
            return HR::cont(Some(apply_fixed_modifier(x as i64, 3277) as i32));
        }
    }
    HR::cont(v)
}

/// `すなのちから_ignore_sandstorm_damage` (`:2223`)。
pub fn すなのちから_ignore_sandstorm_damage(
    _b: &mut Battle,
    c: &mut EventCtx,
    v: i32,
) -> HR<i32> {
    _ignore_sandstorm_damage(c, v)
}

/// `すなのちから_modify_power` (`:2228`)。
pub fn すなのちから_modify_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if b.weather() == Weather::Sandstorm
        && matches!(c.mv.ty, Type::Rock | Type::Ground | Type::Steel)
    {
        v = apply_fixed_modifier(v as i64, 5325) as i32;
    }
    HR::cont(v)
}

/// `すなはき_set_sandstorm` (`:2238`, ON_HIT)。
pub fn すなはき_set_sandstorm(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    if c.substitute_damage != 0 {
        return HR::cont(v);
    }
    let mon = c.defender.expect("defender が無い");
    if b.apply_weather(Weather::Sandstorm, 5, Some(mon)) {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `すりぬけ_bypass_screen` (`:2252`)。
pub fn すりぬけ_bypass_screen(_b: &mut Battle, _c: &mut AttackCtx, _v: bool) -> HR<bool> {
    HR::cont(true)
}

/// `すりぬけ_bypass_status_guard` (`:2257`)。
pub fn すりぬけ_bypass_status_guard(_b: &mut Battle, _c: &mut EventCtx, _v: bool) -> HR<bool> {
    HR::cont(true)
}

/// `すりぬけ_bypass_substitute` (`:2262`)。
pub fn すりぬけ_bypass_substitute(_b: &mut Battle, _c: &mut AttackCtx, _v: bool) -> HR<bool> {
    HR::stop(false)
}

/// `するどいめ_block_ACC_drop` (`:2267`)。
pub fn するどいめ_block_ACC_drop(
    _b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    HR::cont(_block_stat_drop_by_foe(v, c, Some(Stat::Accuracy)))
}

/// `するどいめ_ignore_evasion` (`:2273`): 値は (命中ランク, 回避ランク)。
pub fn するどいめ_ignore_evasion(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    v: (i8, i8),
) -> HR<(i8, i8)> {
    HR::cont((v.0, 0))
}

/// `スロースタート_modify_atk` (`:2279`)。
pub fn スロースタート_modify_atk(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if b.mon(c.attacker).ability.count < 5 && c.mv.category == MoveCategory::Physical {
        v = apply_fixed_modifier(v as i64, 2048) as i32;
    }
    HR::cont(v)
}

/// `スロースタート_modify_speed` (`:2289`)。
pub fn スロースタート_modify_speed(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    let mon = c.source.expect("source が無い");
    let mut v = v;
    if b.mon(mon).ability.count < 5 {
        v = apply_fixed_modifier(v as i64, 2048) as i32;
    }
    HR::cont(v)
}

/// `スロースタート_start` (`:2296`)。
pub fn スロースタート_start(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    b.mon_mut(mon).ability.count = 0;
    _announce_ability_triggered(b, mon);
    HR::cont(v)
}

/// `スロースタート_tick` (`:2303`)。
pub fn スロースタート_tick(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    let ab = &mut b.mon_mut(mon).ability;
    ab.count += 1;
    if ab.count == 5 {
        _announce_ability_effect_ended(b, mon, "調子を取り戻した");
    }
    HR::cont(v)
}

/// `スワームチェンジ_form_change_on_low_hp` (`:2317`)。
pub fn スワームチェンジ_form_change_on_low_hp(
    b: &mut Battle,
    c: &mut EventCtx,
    v: (),
) -> HR<()> {
    let mon = c.source.expect("source が無い");
    let m = b.mon(mon);
    let name = m.name();
    if !matches!(name, Species::Zygarde | Species::Zygarde10) {
        return HR::cont(v);
    }
    if m.hp as i32 * 2 <= m.max_hp() as i32 {
        let m = b.mon_mut(mon);
        m.mem_battle.swarm_change_origin_form = Some(name);
        m.set_form(Species::ZygardeComplete, HpPolicy::KeepAbsolute);
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `スワームチェンジ_revert_form_on_faint` (`:2330`, ON_HP_CHANGED)。
pub fn スワームチェンジ_revert_form_on_faint(
    b: &mut Battle,
    c: &mut EventCtx,
    v: i32,
) -> HR<i32> {
    let mon = c.target.expect("target が無い");
    let m = b.mon_mut(mon);
    if m.name() != Species::ZygardeComplete || !m.fainted() {
        return HR::cont(v);
    }
    if let Some(origin) = m.mem_battle.swarm_change_origin_form {
        m.set_form(origin, HpPolicy::KeepAbsolute);
    }
    HR::cont(v)
}

/// `せいぎのこころ_boost_atk_on_dark` (`:2347`)。
pub fn せいぎのこころ_boost_atk_on_dark(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if c.mv.ty != Type::Dark {
        return HR::cont(v);
    }
    let mon = c.defender.expect("defender が無い");
    if !b
        .modify_stats(mon, &[(Stat::Atk, 1)], Some(c.attacker), StatReason::None)
        .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `せいしんりょく_block_intimidate` (`:2357`)。
pub fn せいしんりょく_block_intimidate(
    b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    if c.stat_reason == StatReason::Intimidate {
        _announce_ability_triggered(b, c.target.expect("target が無い"));
        return HR::cont(StatDelta::new());
    }
    HR::cont(v)
}

/// `せいしんりょく_prevent_volatile` (`:2365`)。
pub fn せいしんりょく_prevent_volatile(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    _prevent_volatile(b, c, v, Some(&[Volatile::Flinch]))
}

/// `せいでんき_maybe_paralyze_attacker` (`:2369`)。
pub fn せいでんき_maybe_paralyze_attacker(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    _apply_contact_counter_ailment(b, c, v, Ailment::Paralysis, 0.3)
}

/// `ぜったいねむり_switch_in` (`:2374`)。
pub fn ぜったいねむり_switch_in(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    if !b.apply_ailment(mon, Ailment::Drowsy, AilmentOpts::default()) {
        let payload = Payload::Ailment {
            ailment: Ailment::Drowsy,
            source: None,
            reason: ReasonStr::Empty,
        };
        b.log(LogSrc::Mon(mon), LogCode::AilmentApplied, payload);
    }
    HR::cont(v)
}

/// `ゼロフォーミング_clear_field` (`:2384`)。
pub fn ゼロフォーミング_clear_field(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    _announce_ability_triggered(b, mon);
    b.remove_weather();
    b.remove_terrain();
    HR::cont(v)
}

/// `そうしょく_absorb_grass` (`:2400`)。
pub fn そうしょく_absorb_grass(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    _apply_type_absorb(b, c, v, Type::Grass, 0.0, Some(&[(Stat::Atk, 1)]))
}

/// `そうだいしょう_announce_on_entry` (`:2405`)。
pub fn そうだいしょう_announce_on_entry(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    let n = b.state(mon.seat()).total_fainted_count.min(5);
    b.mon_mut(mon).ability.count = n as i16;
    if n != 0 {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `そうだいしょう_modify_power` (`:2423`)。
pub fn そうだいしょう_modify_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let n = b.mon(c.attacker).ability.count as i64;
    if n == 0 {
        return HR::cont(v);
    }
    let modifier = floordiv(4096 * (10 + n), 10);
    HR::cont(apply_fixed_modifier(v as i64, modifier) as i32)
}

/// `ソウルハート_boost_spa_on_faint` (`:2432`, ON_HP_CHANGED)。
pub fn ソウルハート_boost_spa_on_faint(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    let t = c.target.expect("target が無い");
    if !b.mon(t).fainted() || c.hp_reason == HpReason::MoveDamage {
        return HR::cont(v);
    }
    let mon = b.foe(t);
    if !b.is_active(mon) {
        return HR::cont(v);
    }
    if !b
        .modify_stats(mon, &[(Stat::Spa, 1)], Some(mon), StatReason::None)
        .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `ソウルハート_boost_spa_on_ko` (`:2450`, ON_MOVE_KO)。
pub fn ソウルハート_boost_spa_on_ko(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let mon = c.attacker;
    if !b.is_active(mon) {
        return HR::cont(v);
    }
    if !b
        .modify_stats(mon, &[(Stat::Spa, 1)], Some(mon), StatReason::None)
        .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    fn with_ability(sp: Species, a: Ability) -> crate::state::PokemonBuild {
        let mut p = mon(sp, Move::Tackle);
        p.ability = a;
        p
    }

    /// しんりょく系: HP 1/3 以下で対応タイプ 1.5 倍。
    #[test]
    fn pinch_boost_at_third_hp() {
        let mut b = battle_with(
            with_ability(Species::Charmander, Ability::Blaze),
            mon(Species::Magikarp, Move::Tackle),
        );
        let me = active(&b, 0);
        let mut c = attack_ctx(&b, 0, Move::Flamethrower);
        let f = super::しんりょくもうかげきりゅうむしのしらせ_modify_atk;
        assert_eq!(f(&mut b, &mut c, 4096).value, 4096);
        let max = b.mon(me).max_hp();
        b.mon_mut(me).hp = max / 3;
        assert_eq!(f(&mut b, &mut c, 4096).value, 6144);
        let mut t = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(f(&mut b, &mut t, 4096).value, 4096);
    }

    #[test]
    fn skill_link_max_hits() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::BulletSeed);
        assert_eq!(
            super::スキルリンク_modify_hit_count(&mut b, &mut c, 2).value,
            5
        );
        let mut t = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            super::スキルリンク_modify_hit_count(&mut b, &mut t, 1).value,
            1
        );
    }

    #[test]
    fn sand_rush_doubles_in_sandstorm() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = EventCtx::source(active(&b, 0));
        assert_eq!(super::すなかき_modify_speed(&mut b, &mut c, 50).value, 50);
        b.set_weather(Weather::Sandstorm, 5);
        assert_eq!(super::すなかき_modify_speed(&mut b, &mut c, 50).value, 100);
        let mut e = EventCtx {
            hp_reason: HpReason::Sandstorm,
            ..Default::default()
        };
        assert_eq!(
            super::すなかき_ignore_sandstorm_damage(&mut b, &mut e, -5),
            HR::stop(0)
        );
    }

    #[test]
    fn slow_start_ends_after_five_ticks() {
        let mut b = battle_with(
            with_ability(Species::Regigigas, Ability::SlowStart),
            mon(Species::Magikarp, Move::Tackle),
        );
        let me = active(&b, 0);
        let mut c = EventCtx::source(me);
        assert_eq!(
            super::スロースタート_modify_speed(&mut b, &mut c, 100).value,
            50
        );
        for _ in 0..5 {
            super::スロースタート_tick(&mut b, &mut c, ());
        }
        assert_eq!(*log_codes(&b).last().unwrap(), LogCode::AbilityEffectEnded);
        assert_eq!(
            super::スロースタート_modify_speed(&mut b, &mut c, 100).value,
            100
        );
    }

    #[test]
    fn synchronize_returns_status() {
        let mut b = battle_with(
            with_ability(Species::Espeon, Ability::Synchronize),
            mon(Species::Magikarp, Move::Tackle),
        );
        let me = active(&b, 0);
        let foe = foe_of(&b, 0);
        let opts = AilmentOpts {
            source: Some(foe),
            ..Default::default()
        };
        assert!(b.apply_ailment(me, Ailment::Burn, opts));
        assert_eq!(b.mon(foe).ailment.id, Ailment::Burn);
    }

    #[test]
    fn inner_focus_blocks_intimidate() {
        let b = battle_with(
            with_ability(Species::Lucario, Ability::InnerFocus),
            with_ability(Species::Gyarados, Ability::Intimidate),
        );
        assert_eq!(b.mon(active(&b, 0)).boosts[Stat::Atk.idx()], 0);
    }

    #[test]
    fn supreme_overlord_power() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        b.mon_mut(me).ability.count = 2;
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            super::そうだいしょう_modify_power(&mut b, &mut c, 100).value,
            119
        );
    }
}
