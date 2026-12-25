//! `handlers/ability.py`: 先頭が「ka」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;
use crate::state::{AbilityStateKind, HpPolicy};

use super::common::*;
use super::common::{
    _activate_terrain, _announce_ability_triggered, _block_stat_drop_by_foe, _crossed_half_hp,
    _prevent_ailment, _prevent_volatile,
};

/// `かいりきバサミ_block_A_drop` (`handlers/ability.py:946`)。
pub fn かいりきバサミ_block_A_drop(
    _b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    HR::cont(_block_stat_drop_by_foe(v, c, Some(Stat::Atk)))
}

/// `かがくへんかガス_disable_foe_ability` (`:952`)。
pub fn かがくへんかガス_disable_foe_ability(
    b: &mut Battle,
    c: &mut EventCtx,
    v: (),
) -> HR<()> {
    let mon = c.source.expect("source が無い");
    let foe = b.foe(mon);
    _announce_ability_triggered(b, mon);
    if !b.mon(foe).ability.has_flag(AbilityFlag::GasProof) {
        b.add_ability_disabled_reason(foe, DisableReason::NeutralizingGas);
    }
    HR::cont(v)
}

/// `かがくへんかガス_disable_new_foe` (`:961`)。
pub fn かがくへんかガス_disable_new_foe(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    if !b.mon(mon).ability.has_flag(AbilityFlag::GasProof) {
        b.add_ability_disabled_reason(mon, DisableReason::NeutralizingGas);
    }
    HR::cont(v)
}

/// `かがくへんかガス_gas_deactivate` (`:969`)。
pub fn かがくへんかガス_gas_deactivate(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = b.foe(c.source.expect("source が無い"));
    b.remove_ability_disabled_reason(mon, DisableReason::NeutralizingGas);
    HR::cont(v)
}

/// `かげふみ_check_trapped` (`:976`)。
pub fn かげふみ_check_trapped(b: &mut Battle, c: &mut EventCtx, _v: bool) -> HR<bool> {
    let result = match c.source {
        Some(s) => !b.has_type(s, Type::Ghost) && b.mon(s).ability.name() != Ability::ShadowTag,
        None => false,
    };
    HR::cont(result)
}

/// `かぜのり_absorb_wind` (`:998`)。
pub fn かぜのり_absorb_wind(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if !targets_foe(&c.mv) || !c.mv.has_flag(MoveFlag::Wind) {
        return HR::cont(v);
    }
    let defender = c.defender.expect("defender が無い");
    _announce_ability_triggered(b, defender);
    let reason = ReasonStr::Ability(b.mon(defender).ability.id);
    log_move_failure(b, c, LogCode::MoveImmuned, reason);
    b.modify_stats(
        defender,
        &[(Stat::Atk, 1)],
        Some(c.attacker),
        StatReason::None,
    );
    HR::stop(false)
}

fn tailwind_active(b: &Battle, mon: MonRef) -> bool {
    b.sides[mon.seat() as usize].slots[SideField::Tailwind as usize].is_active()
}

/// `かぜのり_boost_atk_in_tailwind` (`:1017`)。
pub fn かぜのり_boost_atk_in_tailwind(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    if !tailwind_active(b, mon) {
        return HR::cont(v);
    }
    if !b
        .modify_stats(mon, &[(Stat::Atk, 1)], Some(mon), StatReason::None)
        .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `かぜのり_boost_atk_on_tailwind_start` (`:1030`, ON_FIELD_ACTIVATE)。
pub fn かぜのり_boost_atk_on_tailwind_start(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Field,
) -> HR<Field> {
    let Some(mon) = c.source else {
        return HR::cont(v);
    };
    if !b.is_active(mon) || v != Field::Tailwind || !tailwind_active(b, mon) {
        return HR::cont(v);
    }
    if !b
        .modify_stats(mon, &[(Stat::Atk, 1)], Some(mon), StatReason::None)
        .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `かそく_boost_speed` (`:1046`)。
pub fn かそく_boost_speed(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    if b.mon(mon).mem_switch.acted
        && !b
            .modify_stats(mon, &[(Stat::Spe, 1)], Some(mon), StatReason::None)
            .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `かたいツメ_modify_power` (`:1062`)。
pub fn かたいツメ_modify_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if b.is_contact(c) {
        v = apply_fixed_modifier(v as i64, 5325) as i32;
    }
    HR::cont(v)
}

/// `かたやぶり_disable_foe_ability` (`:1069`, ON_SETUP_MOVE)。
pub fn かたやぶり_disable_foe_ability(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    let mon = c.defender.expect("defender が無い");
    if b.mon(mon)
        .ability
        .has_flag(AbilityFlag::MoldBreakerIgnorable)
    {
        b.add_ability_disabled_reason(mon, DisableReason::MoldBreaker);
    }
    HR::cont(v)
}

/// `かたやぶり_restore_foe_ability` (`:1077`, ON_TEARDOWN_MOVE)。
pub fn かたやぶり_restore_foe_ability(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    let mon = c.defender.expect("defender が無い");
    b.remove_ability_disabled_reason(mon, DisableReason::MoldBreaker);
    HR::cont(v)
}

/// `かちき_boost_spa_on_stat_drop` (`:1083`, ON_MODIFY_STAT)。下がった能力の数だけ発動。
pub fn かちき_boost_spa_on_stat_drop(
    b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    let negative = v.iter().filter(|(_, d)| *d < 0).count();
    if negative > 0 && c.source != c.target {
        let t = c.target.expect("target が無い");
        for _ in 0..negative {
            if !b
                .modify_stats(t, &[(Stat::Spa, 2)], c.source, StatReason::None)
                .is_empty()
            {
                _announce_ability_triggered(b, t);
            }
        }
    }
    HR::cont(v)
}

/// `カブトアーマー_block_crit` (`:1111`)。
pub fn カブトアーマー_block_crit(_b: &mut Battle, _c: &mut AttackCtx, _v: f64) -> HR<f64> {
    HR::stop(0.0)
}

/// `かるわざ_activate_on_item_lost` (`:1116`)。
pub fn かるわざ_activate_on_item_lost(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    let ab = &mut b.mon_mut(mon).ability;
    if ab.state == AbilityStateKind::Idle {
        ab.state = AbilityStateKind::Active;
    }
    HR::cont(v)
}

/// `かるわざ_init_state` (`:1129`)。
pub fn かるわざ_init_state(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    let m = b.mon_mut(mon);
    if m.ability.state == AbilityStateKind::None {
        m.ability.state = if m.has_item(None, false) {
            AbilityStateKind::Idle
        } else {
            AbilityStateKind::Inactive
        };
    }
    HR::cont(v)
}

/// `かるわざ_modify_speed` (`:1145`)。
pub fn かるわざ_modify_speed(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    let mon = c.source.expect("source が無い");
    let m = b.mon_mut(mon);
    if m.ability.state != AbilityStateKind::Active {
        return HR::cont(v);
    }
    if m.has_item(None, false) {
        m.ability.state = AbilityStateKind::Idle;
        return HR::cont(v);
    }
    HR::cont(v * 2)
}

/// `かわりもの_transform_to_opponent` (`:1160`, ON_SWITCH_IN)。
pub fn かわりもの_transform_to_opponent(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    if !b.is_active(mon) {
        return HR::cont(v);
    }
    let target = b.foe(mon);
    let t = b.mon(target);
    if t.fainted() {
        return HR::cont(v);
    }
    let name = t.name().name();
    let is_special_form = name.starts_with("オーガポン") || name.starts_with("テラパゴス");
    let m = b.mon(mon);
    if t.has_volatile(Volatile::Substitute)
        || t.has_volatile(Volatile::Transform)
        || ((m.is_terastallized || t.is_terastallized) && is_special_form)
        || m.active_tera_type() == Some(Type::Stellar)
    {
        return HR::cont(v);
    }
    _announce_ability_triggered(b, mon);
    b.transform(mon, target);
    HR::cont(v)
}

/// `かんそうはだ_absorb_water` (`:1202`)。
pub fn かんそうはだ_absorb_water(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    _apply_type_absorb(b, c, v, Type::Water, 1.0 / 4.0, None)
}

/// `かんそうはだ_change_hp_by_weather` (`:1207`)。
pub fn かんそうはだ_change_hp_by_weather(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    let w = b.weather_for(mon);
    if is_rainy(w) && b.modify_hp(mon, HpDelta::Ratio(1.0 / 8.0), None, HpReason::None) != 0 {
        _announce_ability_triggered(b, mon);
    }
    if is_sunny(w) && b.modify_hp(mon, HpDelta::Ratio(-1.0 / 8.0), None, HpReason::None) != 0 {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `かんそうはだ_modify_fire_damage` (`:1231`)。
pub fn かんそうはだ_modify_fire_damage(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    let mut v = v;
    if c.mv.ty == Type::Fire {
        v = apply_fixed_modifier(v as i64, 5120) as i32;
    }
    HR::cont(v)
}

/// `かんろなミツ_lower_foe_evasion` (`:1238`)。
pub fn かんろなミツ_lower_foe_evasion(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let Some(mon) = c.source else {
        return HR::cont(v);
    };
    let foe = b.foe(mon);
    b.add_ability_disabled_reason(mon, DisableReason::Consumed);
    _announce_ability_triggered(b, mon);
    if b.mon(foe).has_volatile(Volatile::Substitute) {
        return HR::cont(v);
    }
    b.modify_stats(foe, &[(Stat::Evasion, -1)], Some(mon), StatReason::None);
    HR::cont(v)
}

/// `カーリーヘアー_lower_spd_on_contact` (`:1254`)。
pub fn カーリーヘアー_lower_spd_on_contact(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if b.is_contact_reaction(c) {
        let def = c.defender.expect("defender が無い");
        _announce_ability_triggered(b, def);
        b.modify_stats(c.attacker, &[(Stat::Spe, -1)], Some(def), StatReason::None);
    }
    HR::cont(v)
}

/// `がんじょう_block_ohko` (`:1262`, ON_TRY_MOVE_2)。
pub fn がんじょう_block_ohko(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if c.mv.has_flag(MoveFlag::Ohko) {
        let def = c.defender.expect("defender が無い");
        _announce_ability_triggered(b, def);
        log_move_failure(b, c, LogCode::MoveImmuned, ReasonStr::Static("がんじょう"));
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `がんじょう_survive_confusion_damage` (`:1275`, ON_MODIFY_NON_MOVE_DAMAGE)。
pub fn がんじょう_survive_confusion_damage(
    b: &mut Battle,
    c: &mut EventCtx,
    v: i32,
) -> HR<i32> {
    if c.hp_reason != HpReason::SelfAttack {
        return HR::cont(v);
    }
    let mon = c.target.expect("target が無い");
    let (hp, max) = (b.mon(mon).hp as i32, b.mon(mon).max_hp() as i32);
    if hp == max && -v >= hp {
        _announce_ability_triggered(b, mon);
        return HR::cont(-(hp - 1));
    }
    HR::cont(v)
}

/// `がんじょう_survive_lethal` (`:1292`, ON_MODIFY_MOVE_DAMAGE)。
pub fn がんじょう_survive_lethal(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let def = c.defender.expect("defender が無い");
    let (hp, max) = (b.mon(def).hp as i32, b.mon(def).max_hp() as i32);
    if hp == max && v >= hp {
        _announce_ability_triggered(b, def);
        return HR::cont(hp - 1);
    }
    HR::cont(v)
}

/// `がんじょうあご_modify_power` (`:1304`)。
pub fn がんじょうあご_modify_power(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if c.mv.has_flag(MoveFlag::Bite) {
        v = apply_fixed_modifier(v as i64, 6144) as i32;
    }
    HR::cont(v)
}

/// `ききかいひ_switch_on_half_hp` (`:1311`, ON_HP_CHANGED)。
pub fn ききかいひ_switch_on_half_hp(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    let mon = c.target.expect("target が無い");
    if b.mon(mon).fainted()
        || matches!(
            c.hp_reason,
            HpReason::SelfAttack | HpReason::PainSplit | HpReason::SelfCost
        )
    {
        return HR::cont(v);
    }
    let hp_after = b.mon(mon).hp as i32;
    let hp_before = hp_after + v;
    if _crossed_half_hp(hp_before, hp_after, b.mon(mon).max_hp() as i32) {
        _trigger_emergency_switch(b, mon);
    }
    HR::cont(v)
}

/// `きけんよち_warn_threat` (`:1337`)。
pub fn きけんよち_warn_threat(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let source = c.source.expect("source が無い");
    let foe = b.foe(source);
    let types = b.mon(source).types();
    let n = b.mon(foe).moves.len();
    for i in 0..n {
        let s = &b.mon(foe).moves[i];
        if s.category == MoveCategory::Status {
            continue;
        }
        if s.id.data().has_flag(MoveFlag::Ohko) {
            _announce_ability_triggered(b, source);
            return HR::cont(v);
        }
        let ty = s.ty;
        let mut modifier = 1.0;
        for &d in &types {
            modifier *= ty.effectiveness_against(d);
        }
        if modifier > 1.0 {
            _announce_ability_triggered(b, source);
            return HR::cont(v);
        }
    }
    HR::cont(v)
}

/// `きずなへんげ_boost_on_ko` (`:1357`, ON_MOVE_KO)。
pub fn きずなへんげ_boost_on_ko(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    b.add_ability_disabled_reason(c.attacker, DisableReason::Consumed);
    _boost_on_move_ko(b, c, v, &[(Stat::Atk, 1), (Stat::Spa, 1), (Stat::Spe, 1)])
}

/// `きもったま_block_intimidate` (`:1367`)。
pub fn きもったま_block_intimidate(
    _b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    if c.stat_reason == StatReason::Intimidate {
        return HR::cont(StatDelta::new());
    }
    HR::cont(v)
}

/// `きもったま_ghost_immune_bypass` (`:1374`)。
pub fn きもったま_ghost_immune_bypass(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    ghost_immune_bypass(b, c, v)
}

/// `きゅうばん_block_blow` (`:1388`)。
pub fn きゅうばん_block_blow(b: &mut Battle, c: &mut AttackCtx, _v: bool) -> HR<bool> {
    let def = c.defender.expect("defender が無い");
    _announce_ability_triggered(b, def);
    HR::stop(false)
}

/// `きょううん_modify_critical_rank` (`:1394`)。
pub fn きょううん_modify_critical_rank(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    HR::cont(v + 1)
}

/// `きよめのしお_prevent_ailment` (`:1415`)。
pub fn きよめのしお_prevent_ailment(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Ailment,
) -> HR<Ailment> {
    _prevent_ailment(b, c, v, None)
}

/// `きよめのしお_prevent_volatile` (`:1419`)。
pub fn きよめのしお_prevent_volatile(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    _prevent_volatile(b, c, v, Some(&[Volatile::YawnState]))
}

/// `きよめのしお_reduce_ghost` (`:1423`)。
pub fn きよめのしお_reduce_ghost(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if c.mv.ty == Type::Ghost {
        v = apply_fixed_modifier(v as i64, 2048) as i32;
    }
    HR::cont(v)
}

/// `きれあじ_modify_power` (`:1430`)。
pub fn きれあじ_modify_power(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if c.mv.has_flag(MoveFlag::Slash) {
        v = apply_fixed_modifier(v as i64, 6144) as i32;
    }
    HR::cont(v)
}

/// `きんしのちから_delay_status_move` (`:1437`)。
pub fn きんしのちから_delay_status_move(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if c.mv.is_attack() {
        return HR::cont(v);
    }
    HR::cont(v - 1)
}

/// `きんしのちから_disable_foe_ability` (`:1444`)。
pub fn きんしのちから_disable_foe_ability(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: (),
) -> HR<()> {
    if c.mv.is_attack() {
        return HR::cont(v);
    }
    かたやぶり_disable_foe_ability(b, c, v)
}

/// `きんしのちから_restore_foe_ability` (`:1454`)。
pub fn きんしのちから_restore_foe_ability(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: (),
) -> HR<()> {
    if c.mv.is_attack() {
        return HR::cont(v);
    }
    かたやぶり_restore_foe_ability(b, c, v)
}

/// `きんちょうかん_check_nervous` (`:1462`)。
pub fn きんちょうかん_check_nervous(
    _b: &mut Battle,
    _c: &mut EventCtx,
    _v: bool,
) -> HR<bool> {
    HR::cont(true)
}

/// `ぎたい_change_type` (`:1475`)。
pub fn ぎたい_change_type(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    if b.mon(mon).is_terastallized {
        return HR::cont(v);
    }
    let terrain_type = match b.terrain() {
        Terrain::ElectricTerrain => Some(Type::Electric),
        Terrain::GrassyTerrain => Some(Type::Grass),
        Terrain::MistyTerrain => Some(Type::Fairy),
        Terrain::PsychicTerrain => Some(Type::Psychic),
        _ => None,
    };
    let m = b.mon(mon);
    let same = match terrain_type {
        Some(t) => m.types().as_slice() == [t],
        None => m.types() == m.base_types(),
    };
    if same {
        return HR::cont(v);
    }
    // もりののろい/ハロウィンによる追加タイプは、ぎたいが発動しても残る。
    let ms = &mut b.mon_mut(mon).mem_switch;
    let added = ms.added_types.clone();
    ms.clear_type_changes();
    ms.added_types = added;
    ms.ability_override_type = terrain_type;
    _announce_ability_triggered(b, mon);
    HR::cont(v)
}

/// `ぎゃくじょう_boost_spa_on_half_hp` (`:1497`, ON_DAMAGE_HIT)。いかりのこうらと同じ idiom。
pub fn ぎゃくじょう_boost_spa_on_half_hp(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let mon = c.defender.expect("defender が無い");
    if !b.mon(mon).alive() {
        return HR::cont(v);
    }
    let hp = b.mon(mon).hp as i32;
    let vi = v.as_int().unwrap_or(0) as i32;
    let hp_before = *c.berserk_hp_before.get_or_insert(hp + vi);
    let is_last_hit = c.hit_index == c.hit_count || b.mon(c.attacker).fainted();
    if !is_last_hit {
        return HR::cont(v);
    }
    let max_hp = b.mon(mon).max_hp() as i32;
    if _crossed_half_hp(hp_before, hp, max_hp)
        && !b
            .modify_stats(
                mon,
                &[(Stat::Spa, 1)],
                Some(c.attacker),
                StatReason::Berserk,
            )
            .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `ぎょぐん_enter_school_form` (`:1526`)。
pub fn ぎょぐん_enter_school_form(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    let m = b.mon(mon);
    if !matches!(m.name(), Species::Wishiwashi | Species::WishiwashiSchool) || m.level < 20 {
        return HR::cont(v);
    }
    if m.hp as i32 * 4 > m.max_hp() as i32 {
        b.mon_mut(mon)
            .set_form(Species::WishiwashiSchool, HpPolicy::KeepAbsolute);
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `ぎょぐん_update_form` (`:1539`)。
pub fn ぎょぐん_update_form(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    let m = b.mon(mon);
    if !matches!(m.name(), Species::Wishiwashi | Species::WishiwashiSchool) || m.level < 20 {
        return HR::cont(v);
    }
    let next = if m.hp as i32 * 4 > m.max_hp() as i32 {
        Species::WishiwashiSchool
    } else {
        Species::Wishiwashi
    };
    if b.mon_mut(mon)
        .set_form_ex(next, HpPolicy::KeepAbsolute, false)
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `クイックドロウ_maybe_fast_attack` (`:1556`): [R] 攻撃技のときだけ `random()`。
pub fn クイックドロウ_maybe_fast_attack(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if !c.mv.is_attack() || !b.event_chance(crate::state::Event::QuickAction, c.attacker, 0.3) {
        return HR::cont(v);
    }
    _announce_ability_triggered(b, c.attacker);
    if b.mon(c.attacker).item.name() == Item::LaggingTail {
        return HR::cont(v + 2);
    }
    HR::cont(v + 1)
}

/// `くさのけがわ_boost_B` (`:1573`)。
pub fn くさのけがわ_boost_B(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if b.terrain() == Terrain::GrassyTerrain
        && c.mv.id != Move::ConfusionSelfHit
        && b.deals_physical_damage(c.attacker, &c.mv)
    {
        v = apply_fixed_modifier(v as i64, 6144) as i32;
    }
    HR::cont(v)
}

/// `くだけるよろい_drop_B_boost_S` (`:1587`)。
pub fn くだけるよろい_drop_B_boost_S(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if c.mv.category != MoveCategory::Physical {
        return HR::cont(v);
    }
    let mon = c.defender.expect("defender が無い");
    b.modify_stats(mon, &[(Stat::Def, -1)], Some(mon), StatReason::None);
    if !b
        .modify_stats(mon, &[(Stat::Spe, 2)], Some(mon), StatReason::None)
        .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `クリアボディ_block_stat_drop` (`:1603`)。
pub fn クリアボディ_block_stat_drop(
    _b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    HR::cont(_block_stat_drop_by_foe(v, c, None))
}

/// `くろのいななき_boost` (`:1618`)。
pub fn くろのいななき_boost(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    _boost_on_move_ko(b, c, v, &[(Stat::Spa, 1)])
}

/// `グラスメイカー_activate_terrain` (`:1623`)。
pub fn グラスメイカー_activate_terrain(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _activate_terrain(b, c.source, v, Terrain::GrassyTerrain, 5)
}

/// `こおりのりんぷん_reduce_special_damage` (`:1627`)。
pub fn こおりのりんぷん_reduce_special_damage(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    let mut v = v;
    if c.mv.category == MoveCategory::Special {
        v = apply_fixed_modifier(v as i64, 2048) as i32;
    }
    HR::cont(v)
}

/// `こぼれダネ_set_grassy_terrain` (`:1634`, ON_HIT)。
pub fn こぼれダネ_set_grassy_terrain(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if c.substitute_damage != 0 {
        return HR::cont(v);
    }
    let mon = c.defender.expect("defender が無い");
    if b.apply_terrain(Terrain::GrassyTerrain, 5, Some(mon)) {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `こんがりボディ_absorb_fire` (`:1648`)。
pub fn こんがりボディ_absorb_fire(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    _apply_type_absorb(b, c, v, Type::Fire, 0.0, Some(&[(Stat::Def, 2)]))
}

/// `こんじょう_ignore_burn_penalty` (`:1652`)。
pub fn こんじょう_ignore_burn_penalty(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    _v: i32,
) -> HR<i32> {
    HR::cont(4096)
}

/// `こんじょう_modify_atk` (`:1657`)。
pub fn こんじょう_modify_atk(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if b.mon(c.attacker).ailment.is_active()
        && c.mv.category == MoveCategory::Physical
        && c.mv.id != Move::ConfusionSelfHit
    {
        v = apply_fixed_modifier(v as i64, 6144) as i32;
    }
    HR::cont(v)
}

/// `ごりむちゅう_lock_move` (`:1672`, ON_MOVE_END / ON_PP_CONSUMED)。値型が異なるので 2 本。
fn ごりむちゅう_lock_move_impl(b: &mut Battle, c: &AttackCtx) {
    let mon = c.attacker;
    if b.mon(mon).mem_turn.sleep_talk_active {
        return;
    }
    if !b.mon(mon).has_volatile(Volatile::GorillaTactics) {
        let init = VolatileInit {
            source: Some(mon),
            move_name: Some(c.mv.id),
            ..Default::default()
        };
        b.apply_volatile(mon, Volatile::GorillaTactics, init);
    }
}

/// `ごりむちゅう_lock_move` (ON_MOVE_END)。
pub fn ごりむちゅう_lock_move__ON_MOVE_END(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: (),
) -> HR<()> {
    ごりむちゅう_lock_move_impl(b, c);
    HR::cont(v)
}

/// `ごりむちゅう_lock_move` (ON_PP_CONSUMED)。
pub fn ごりむちゅう_lock_move__ON_PP_CONSUMED(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    ごりむちゅう_lock_move_impl(b, c);
    HR::cont(v)
}

/// `ごりむちゅう_modify_atk` (`:1698`)。
pub fn ごりむちゅう_modify_atk(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if c.mv.category == MoveCategory::Physical {
        v = apply_fixed_modifier(v as i64, 6144) as i32;
    }
    HR::cont(v)
}

/// `ごりむちゅう_restrict_commands` (`:1705`)。
pub fn ごりむちゅう_restrict_commands(
    b: &mut Battle,
    c: &mut EventCtx,
    v: CmdList,
) -> HR<CmdList> {
    let mon = c.source.expect("source が無い");
    let m = b.mon(mon);
    let Some(vol) = m.get_volatile(Volatile::GorillaTactics) else {
        return HR::cont(v);
    };
    let fixed = vol.move_name;
    let new: CmdList = v
        .into_iter()
        .filter(|cmd| {
            cmd.is_switch() || (cmd.is_move() && Some(m.moves[cmd.index() as usize].id) == fixed)
        })
        .collect();
    HR::cont(new)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    /// ぎゃくじょう: 半分を跨いだ最終ヒットで C+1 (display_reason "ぎゃくじょう")。
    #[test]
    fn berserk_boosts_spa_on_half() {
        let mut d = mon(Species::Magikarp, Move::Tackle);
        d.ability = Ability::Berserk;
        let mut b = battle_with(mon(Species::Pikachu, Move::Tackle), d);
        let me = active(&b, 1);
        let max = b.mon(me).max_hp();
        let dmg = max - max / 2 + 1;
        b.mon_mut(me).hp = max - dmg;
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        super::ぎゃくじょう_boost_spa_on_half_hp(&mut b, &mut c, PyVal::Int(dmg as i64));
        assert_eq!(b.mon(me).boosts[Stat::Spa.idx()], 1);
    }
    use crate::state::AbilityStateKind;

    fn with_ability(sp: Species, a: Ability) -> crate::state::PokemonBuild {
        let mut p = mon(sp, Move::Tackle);
        p.ability = a;
        p
    }

    /// jpoke test_ability_ka: かちき は相手由来の低下 1 つにつき とくこう +2。自分由来では発動しない。
    #[test]
    fn competitive_per_lowered_stat() {
        let mut b = battle_with(
            with_ability(Species::Milotic, Ability::Competitive),
            mon(Species::Magikarp, Move::Tackle),
        );
        let me = active(&b, 0);
        let foe = foe_of(&b, 0);
        b.modify_stats(
            me,
            &[(Stat::Atk, -1), (Stat::Def, -1)],
            Some(foe),
            StatReason::None,
        );
        assert_eq!(b.mon(me).boosts[Stat::Spa.idx()], 4);
        b.modify_stats(me, &[(Stat::Spe, -1)], Some(me), StatReason::None);
        assert_eq!(b.mon(me).boosts[Stat::Spa.idx()], 4);
    }

    #[test]
    fn sturdy_survives_from_full_hp() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let def = foe_of(&b, 0);
        let max = b.mon(def).max_hp() as i32;
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            super::がんじょう_survive_lethal(&mut b, &mut c, 999).value,
            max - 1
        );
        b.mon_mut(def).hp -= 1;
        assert_eq!(
            super::がんじょう_survive_lethal(&mut b, &mut c, 999).value,
            999
        );
    }

    #[test]
    fn clear_body_blocks_foe_drop() {
        let mut b = battle_with(
            with_ability(Species::Metagross, Ability::ClearBody),
            with_ability(Species::Gyarados, Ability::Intimidate),
        );
        assert_eq!(b.mon(active(&b, 0)).boosts[Stat::Atk.idx()], 0);
        let me = active(&b, 0);
        b.modify_stats(me, &[(Stat::Atk, -1)], Some(me), StatReason::None);
        assert_eq!(b.mon(me).boosts[Stat::Atk.idx()], -1);
    }

    #[test]
    fn unburden_state_machine() {
        let mut p = with_ability(Species::Hawlucha, Ability::Unburden);
        p.item = Item::Leftovers;
        let mut b = battle_with(p, mon(Species::Magikarp, Move::Tackle));
        let me = active(&b, 0);
        assert_eq!(b.mon(me).ability.state, AbilityStateKind::Idle);
        let mut c = EventCtx::source(me);
        assert_eq!(super::かるわざ_modify_speed(&mut b, &mut c, 100).value, 100);
        b.remove_item(me, Some(me), true);
        assert_eq!(b.mon(me).ability.state, AbilityStateKind::Active);
        assert_eq!(super::かるわざ_modify_speed(&mut b, &mut c, 100).value, 200);
    }

    #[test]
    fn mimicry_follows_terrain() {
        let mut b = battle_with(
            with_ability(Species::Stunfisk, Ability::Mimicry),
            mon(Species::Magikarp, Move::Tackle),
        );
        let me = active(&b, 0);
        b.set_terrain(Terrain::ElectricTerrain, 5);
        assert_eq!(b.mon(me).types().as_slice(), &[Type::Electric]);
        b.remove_terrain();
        assert_eq!(b.mon(me).types(), b.mon(me).base_types());
    }

    #[test]
    fn anticipation_announces_super_effective() {
        let b = battle_with(
            with_ability(Species::Pikachu, Ability::Anticipation),
            mon(Species::Diglett, Move::Earthquake),
        );
        assert!(log_codes(&b).contains(&LogCode::AbilityTriggered));
        let b = battle_with(
            with_ability(Species::Pikachu, Ability::Anticipation),
            mon(Species::Diglett, Move::Tackle),
        );
        assert!(!log_codes(&b).contains(&LogCode::AbilityTriggered));
    }

    #[test]
    fn gorilla_tactics_restricts_to_locked_move() {
        let mut p = with_ability(Species::Darmanitan, Ability::GorillaTactics);
        p.moves = [Move::Tackle, Move::Flamethrower].into_iter().collect();
        let mut b = battle_with(p, mon(Species::Magikarp, Move::Tackle));
        let me = active(&b, 0);
        let mut c = attack_ctx(&b, 0, Move::Flamethrower);
        super::ごりむちゅう_lock_move__ON_PP_CONSUMED(&mut b, &mut c, 1);
        let opts: CmdList = [Command::Move(0), Command::Move(1), Command::Switch(1)]
            .into_iter()
            .collect();
        let r =
            super::ごりむちゅう_restrict_commands(&mut b, &mut EventCtx::source(me), opts);
        assert_eq!(r.value.as_slice(), &[Command::Move(1), Command::Switch(1)]);
    }
}
