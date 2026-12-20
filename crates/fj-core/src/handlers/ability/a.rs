//! `handlers/ability.py`: 先頭が「a」行の関数 (+ 英字始まりの ARシステム)。

#[allow(unused_imports)]
use crate::handlers::prelude::*;
use crate::state::HpPolicy;

use super::a::ab1_shared::*;
use super::common::{
    _activate_terrain, _activate_weather, _announce_ability_triggered, _crossed_half_hp,
    _modify_by_move_condition, _prevent_volatile,
};

/// H-ab1 の行ファイル (a/ka/sa/na/ya/ra/wa) で共有する非公開ヘルパ (jpoke `handlers/ability.py` の `_xxx`)。
/// **共通化候補** (H-ab2 も使う): 統合時に指揮者が `ability/common.rs` へ寄せる想定。
pub(super) mod ab1_shared {
    use crate::handlers::ability::common::_announce_ability_triggered;
    use crate::handlers::prelude::*;
    use crate::state::Interrupt;

    /// `Field.rainy` (`model/field.py:63`)。
    #[inline]
    pub(in crate::handlers::ability) fn rainy(w: Weather) -> bool {
        matches!(w, Weather::Rain | Weather::PrimordialSea)
    }
    /// `Field.sunny` (`model/field.py:58`)。
    #[inline]
    pub(in crate::handlers::ability) fn sunny(w: Weather) -> bool {
        matches!(w, Weather::Sun | Weather::DesolateLand)
    }

    /// `ctx.move.max_hits` (`model/move.py:114`)。
    #[inline]
    pub(in crate::handlers::ability) fn max_hits(mv: &ActiveMove) -> u8 {
        mv.id.data().multi_hit.map_or(1, |m| m.max)
    }

    /// `ctx.move.target == "foe"`。
    #[inline]
    pub(in crate::handlers::ability) fn targets_foe(mv: &ActiveMove) -> bool {
        mv.id.data().target == MoveTarget::Foe
    }

    /// MOVE_IMMUNED / MOVE_FAILED を attacker に (FailureLogPayload)。
    pub(in crate::handlers::ability) fn log_failure(
        b: &mut Battle,
        c: &AttackCtx,
        code: LogCode,
        reason: ReasonStr,
    ) {
        let payload = Payload::Failure {
            mv: Some(c.mv.id),
            reason,
        };
        b.log(LogSrc::Mon(c.attacker), code, payload);
    }

    /// `_apply_type_absorb` (`handlers/ability.py:220`)。
    pub(in crate::handlers::ability) fn _apply_type_absorb(
        b: &mut Battle,
        c: &mut AttackCtx,
        v: bool,
        move_type: Type,
        heal_ratio: f64,
        stats: Option<&[(Stat, i8)]>,
    ) -> HR<bool> {
        if !targets_foe(&c.mv) || c.mv.ty != move_type {
            return HR::cont(v);
        }
        let defender = c.defender.expect("_apply_type_absorb: defender が無い");
        _announce_ability_triggered(b, defender);
        let reason = ReasonStr::Ability(b.mon(defender).ability.id);
        log_failure(b, c, LogCode::MoveImmuned, reason);
        if heal_ratio > 0.0 {
            b.modify_hp(defender, HpDelta::Ratio(heal_ratio), None, HpReason::None);
        }
        if let Some(stats) = stats {
            b.modify_stats(defender, stats, Some(c.attacker), StatReason::None);
        }
        HR::stop(false)
    }

    /// `_apply_contact_counter_ailment` (`:172`): [R] 接触反応時のみ `random()`。
    pub(in crate::handlers::ability) fn _apply_contact_counter_ailment(
        b: &mut Battle,
        c: &mut AttackCtx,
        v: PyVal,
        ailment: Ailment,
        chance: f64,
    ) -> HR<PyVal> {
        let defender = c.defender.expect("defender が無い");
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

    /// `_apply_contact_counter_chip` (`:190`)。
    pub(in crate::handlers::ability) fn _apply_contact_counter_chip(
        b: &mut Battle,
        c: &mut AttackCtx,
        v: PyVal,
        ratio: f64,
    ) -> HR<PyVal> {
        let defender = c.defender.expect("defender が無い");
        if b.is_contact_reaction(c) {
            let d = b.modify_hp(c.attacker, HpDelta::Ratio(-ratio), None, HpReason::None);
            if d != 0 {
                let m = b.mon_mut(c.attacker);
                m.mem_turn.hits_taken = m.mem_turn.hits_taken.wrapping_add(1);
                _announce_ability_triggered(b, defender);
            }
        }
        HR::cont(v)
    }

    /// `_trigger_emergency_switch` (`:206`)。
    pub(in crate::handlers::ability) fn _trigger_emergency_switch(b: &mut Battle, mon: MonRef) {
        let seat = mon.seat();
        if b.has_available_bench(seat) {
            b.state_mut(seat).interrupt = Interrupt::Emergency;
            _announce_ability_triggered(b, mon);
        }
    }

    /// `_cure_ailment_on_enable` (`:371`)。
    pub(in crate::handlers::ability) fn _cure_ailment_on_enable(
        b: &mut Battle,
        c: &EventCtx,
        blocked: &[Ailment],
    ) -> HR<()> {
        let Some(mon) = c.source else {
            return HR::cont(());
        };
        if blocked.contains(&b.mon(mon).ailment.name()) && b.remove_ailment(mon) {
            _announce_ability_triggered(b, mon);
        }
        HR::cont(())
    }

    /// `_ignore_sandstorm_damage` (`:319`)。
    pub(in crate::handlers::ability) fn _ignore_sandstorm_damage(c: &EventCtx, v: i32) -> HR<i32> {
        if c.hp_reason == HpReason::Sandstorm {
            return HR::stop(0);
        }
        HR::cont(v)
    }

    /// `_boost_on_move_ko` (`:1612`)。
    pub(in crate::handlers::ability) fn _boost_on_move_ko(
        b: &mut Battle,
        c: &AttackCtx,
        v: PyVal,
        stats: &[(Stat, i8)],
    ) -> HR<PyVal> {
        let att = c.attacker;
        if !b
            .modify_stats(att, stats, Some(att), StatReason::None)
            .is_empty()
        {
            _announce_ability_triggered(b, att);
        }
        HR::cont(v)
    }

    /// `_deactivate_strong_weather` (`:282`)。
    pub(in crate::handlers::ability) fn _deactivate_strong_weather(
        b: &mut Battle,
        c: &EventCtx,
        weather: Weather,
    ) -> HR<()> {
        let source = c.source.expect("source が無い");
        let foe = b.foe(source);
        if b.weather() == weather && b.mon(foe).ability.name() != b.mon(source).ability.name() {
            b.remove_weather();
        }
        HR::cont(())
    }

    /// きもったま / しんがん 共通: ノーマル/かくとう技のゴースト無効を外した相性 (`:1374`, `:1885`)。
    pub(in crate::handlers::ability) fn ghost_immune_bypass(
        b: &Battle,
        c: &AttackCtx,
        v: i32,
    ) -> HR<i32> {
        let def = c.defender.expect("defender が無い");
        if !matches!(c.mv.ty, Type::Normal | Type::Fighting) || !b.has_type(def, Type::Ghost) {
            return HR::cont(v);
        }
        let mut base: i64 = 4096;
        for t in b.mon(def).types() {
            if t == Type::Ghost {
                continue;
            }
            let rate = c.mv.ty.effectiveness_against(t);
            base = (base as f64 * rate) as i64;
        }
        HR::cont(base as i32)
    }

    const SKIN_ALWAYS_EXEMPT_MOVES: [Move; 3] =
        [Move::WeatherBall, Move::Judgment, Move::TerrainPulse];
    const SKIN_TERA_EXEMPT_MOVES: [Move; 2] = [Move::TeraBlast, Move::TeraStarstorm];

    /// `_skin_is_exempt` (`:2109`)。jpoke の集合のうち MOVES 未収録の技は比較が常に偽なので省く。
    pub(in crate::handlers::ability) fn _skin_is_exempt(b: &Battle, c: &AttackCtx) -> bool {
        let name = c.mv.id;
        if SKIN_ALWAYS_EXEMPT_MOVES.contains(&name) || name == Move::RevelationDance {
            return true;
        }
        SKIN_TERA_EXEMPT_MOVES.contains(&name) && b.mon(c.attacker).is_terastallized
    }

    /// `_skin_modify_move_type` (`:2122`)。
    pub(in crate::handlers::ability) fn _skin_modify_move_type(
        b: &Battle,
        c: &AttackCtx,
        v: Type,
        from: Type,
        to: Type,
    ) -> HR<Type> {
        if _skin_is_exempt(b, c) {
            return HR::cont(v);
        }
        HR::cont(if v == from { to } else { v })
    }

    /// `_skin_boost_power` (`:2130`)。
    pub(in crate::handlers::ability) fn _skin_boost_power(
        b: &Battle,
        c: &AttackCtx,
        v: i32,
        trigger: Type,
    ) -> HR<i32> {
        if _skin_is_exempt(b, c) {
            return HR::cont(v);
        }
        let mut v = v;
        if c.mv.id.data().type_ == trigger {
            v = apply_fixed_modifier(v as i64, 4915) as i32;
        }
        HR::cont(v)
    }

    /// `mon.item.name if mon.has_item() else ""`。
    pub(in crate::handlers::ability) fn held_item_name(b: &Battle, mon: MonRef) -> Item {
        let m = b.mon(mon);
        if m.has_item(None, false) {
            m.item.name()
        } else {
            Item::None
        }
    }
}

// ---------------------------------------------------------------------------
// ARシステム (英字始まり)
// ---------------------------------------------------------------------------

/// メモリ → タイプ (`data/signature_items.py` MEMORY_TO_TYPE)。
fn memory_to_type(item: Item) -> Option<Type> {
    Some(match item {
        Item::FightingMemory => Type::Fighting,
        Item::FlyingMemory => Type::Flying,
        Item::PoisonMemory => Type::Poison,
        Item::GroundMemory => Type::Ground,
        Item::RockMemory => Type::Rock,
        Item::BugMemory => Type::Bug,
        Item::GhostMemory => Type::Ghost,
        Item::SteelMemory => Type::Steel,
        Item::FireMemory => Type::Fire,
        Item::WaterMemory => Type::Water,
        Item::GrassMemory => Type::Grass,
        Item::ElectricMemory => Type::Electric,
        Item::PsychicMemory => Type::Psychic,
        Item::IceMemory => Type::Ice,
        Item::DragonMemory => Type::Dragon,
        Item::DarkMemory => Type::Dark,
        Item::FairyMemory => Type::Fairy,
        _ => return None,
    })
}

/// `ARシステム_apply_type` (`handlers/ability.py:415`): `_apply_multitype(source, MEMORY_TO_TYPE)`。
pub fn ARシステム_apply_type(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    let item = held_item_name(b, mon);
    b.mon_mut(mon).mem_switch.ability_override_type = memory_to_type(item);
    HR::cont(v)
}

/// `ARシステム_prevent_item_change` (`:420`)。
pub fn ARシステム_prevent_item_change(b: &mut Battle, c: &mut EventCtx, _v: bool) -> HR<bool> {
    let mon = c.target.expect("target が無い");
    if c.is_exchange && memory_to_type(b.mon(b.foe(mon)).item.name()).is_some() {
        return HR::stop(false);
    }
    // `_block_item_change`
    if memory_to_type(held_item_name(b, mon)).is_some() {
        return HR::stop(false);
    }
    HR::cont(true)
}

// ---------------------------------------------------------------------------
// a 行
// ---------------------------------------------------------------------------

/// `アイスフェイス_block_physical` (`:432`, ON_MODIFY_MOVE_DAMAGE)。
pub fn アイスフェイス_block_physical(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let def = c.defender.expect("defender が無い");
    if c.mv.category != MoveCategory::Physical || b.mon(def).name() != Species::Eiscue {
        return HR::cont(v);
    }
    let m = b.mon_mut(def);
    m.set_form(Species::EiscueNoice, HpPolicy::KeepAbsolute);
    m.mem_turn.hits_taken = m.mem_turn.hits_taken.wrapping_add(1);
    _announce_ability_triggered(b, def);
    HR::cont(0)
}

/// `アイスフェイス_restore_on_snow` (`:446`, ON_FIELD_CHANGE)。
pub fn アイスフェイス_restore_on_snow(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    if b.mon(mon).name() != Species::EiscueNoice || b.weather() != Weather::Snow {
        return HR::cont(v);
    }
    b.mon_mut(mon)
        .set_form(Species::Eiscue, HpPolicy::KeepAbsolute);
    _announce_ability_triggered(b, mon);
    HR::cont(v)
}

/// `アイスフェイス_restore_on_switch_in` (`:456`, ON_SWITCH_IN)。
pub fn アイスフェイス_restore_on_switch_in(
    b: &mut Battle,
    c: &mut EventCtx,
    v: (),
) -> HR<()> {
    アイスフェイス_restore_on_snow(b, c, v)
}

/// `アイスボディ_heal` (`:466`, ON_TURN_END)。
pub fn アイスボディ_heal(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    if b.weather() == Weather::Snow
        && b.modify_hp(mon, HpDelta::Ratio(1.0 / 16.0), None, HpReason::None) != 0
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// 元々ひるみの追加効果を持つ技 (`_INNATE_FLINCH_MOVES` `:479`, MOVES 未収録は除外)。
const _INNATE_FLINCH_MOVES: [Move; 25] = [
    Move::TripleArrows,
    Move::DarkPulse,
    Move::Snore,
    Move::RockSlide,
    Move::Astonish,
    Move::Bite,
    Move::ThunderFang,
    Move::IceFang,
    Move::ZenHeadbutt,
    Move::Extrasensory,
    Move::Headbutt,
    Move::Waterfall,
    Move::Twister,
    Move::IcicleCrash,
    Move::FakeOut,
    Move::UpperHand,
    Move::MountainGale,
    Move::ZingZap,
    Move::Stomp,
    Move::FireFang,
    Move::FieryWrath,
    Move::IronHead,
    Move::AirSlash,
    Move::SkyAttack,
    Move::DragonRush,
];

/// `あくしゅう_maybe_flinch` (`:489`, ON_DAMAGE_HIT): [R] resolve_secondary_chance 後に必ず `random()`。
pub fn あくしゅう_maybe_flinch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let Some(defender) = c.defender else {
        return HR::cont(v);
    };
    if c.mv.has_flag(MoveFlag::Ohko) || _INNATE_FLINCH_MOVES.contains(&c.mv.id) {
        return HR::cont(v);
    }
    let chance = b.resolve_secondary_chance(c, 0.1, AtkRole::Defender);
    if b.rng().random() < chance {
        let init = VolatileInit {
            source: Some(c.attacker),
            ..Default::default()
        };
        b.apply_volatile(defender, Volatile::Flinch, init);
    }
    HR::cont(v)
}

/// `あついしぼう_reduce_fire_ice` (`:509`)。
pub fn あついしぼう_reduce_fire_ice(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if matches!(c.mv.ty, Type::Fire | Type::Ice) {
        v = apply_fixed_modifier(v as i64, 2048) as i32;
    }
    HR::cont(v)
}

/// `あとだし_delay_move_order` (`:516`)。
pub fn あとだし_delay_move_order(_b: &mut Battle, _c: &mut AttackCtx, v: i32) -> HR<i32> {
    HR::cont(v - 1)
}

/// `アナライズ_boost_power` (`:521`)。
pub fn アナライズ_boost_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if c.mv.id == Move::ConfusionSelfHit {
        return HR::cont(v);
    }
    let is_second = match b.is_second_actor(c.attacker.seat()) {
        Some(x) => x,
        None => {
            let def = c.defender.expect("defender が無い");
            b.mon(def).last_move.is_some() || b.state(def.seat()).has_switched
        }
    };
    let mut v = v;
    if is_second {
        v = apply_fixed_modifier(v as i64, 5325) as i32;
    }
    HR::cont(v)
}

/// `あまのじゃく_reverse_stat` (`:545`)。
pub fn あまのじゃく_reverse_stat(
    _b: &mut Battle,
    _c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    HR::cont(v.into_iter().map(|(s, d)| (s, -d)).collect())
}

/// `あめうけざら_heal` (`:550`)。
pub fn あめうけざら_heal(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    if !rainy(b.weather_for(mon)) {
        return HR::cont(v);
    }
    if b.modify_hp(mon, HpDelta::Ratio(1.0 / 16.0), None, HpReason::None) != 0 {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `あめふらし_activate_weather` (`:564`)。
pub fn あめふらし_activate_weather(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _activate_weather(b, c.source, v, Weather::Rain, 5)
}

/// `ありじごく_check_trapped` (`:568`)。
pub fn ありじごく_check_trapped(b: &mut Battle, c: &mut EventCtx, _v: bool) -> HR<bool> {
    let result = match c.source {
        Some(s) => !b.has_type(s, Type::Ghost) && !b.is_floating(s),
        None => false,
    };
    HR::cont(result)
}

/// `アロマベール_prevent_volatile` (`:590`)。
pub fn アロマベール_prevent_volatile(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    _prevent_volatile(
        b,
        c,
        v,
        Some(&[
            Volatile::Encore,
            Volatile::Torment,
            Volatile::HealBlock,
            Volatile::Disable,
            Volatile::Taunt,
            Volatile::Attract,
        ]),
    )
}

/// `いかく_lower_foe_atk` (`handlers/ability.py:596`, ON_SWITCH_IN / ON_ABILITY_ENABLED):
/// 特性表示 → みがわりの相手には無効 → 相手のこうげき -1 (reason="いかく")。
pub fn いかく_lower_foe_atk(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let source = c.source.expect("いかく: source が無い");
    let target = b.foe(source);
    _announce_ability_triggered(b, source);
    if b.mon(target).has_volatile(Volatile::Substitute) {
        return HR::cont(v);
    }
    b.modify_stats(
        target,
        &[(Stat::Atk, -1)],
        Some(source),
        StatReason::Intimidate,
    );
    HR::cont(v)
}

/// `いかりのこうら_boost_on_half_hp` (`:607`, ON_DAMAGE_HIT)。
pub fn いかりのこうら_boost_on_half_hp(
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
    let hp_before = *c.angershell_hp_before.get_or_insert(hp + vi);
    let is_last_hit = c.hit_index == c.hit_count || b.mon(c.attacker).fainted();
    if !is_last_hit {
        return HR::cont(v);
    }
    let max_hp = b.mon(mon).max_hp() as i32;
    if !_crossed_half_hp(hp_before, hp, max_hp) {
        return HR::cont(v);
    }
    let att = Some(c.attacker);
    b.modify_stats(
        mon,
        &[(Stat::Def, -1), (Stat::Spd, -1)],
        att,
        StatReason::None,
    );
    if !b
        .modify_stats(
            mon,
            &[(Stat::Atk, 1), (Stat::Spa, 1), (Stat::Spe, 1)],
            att,
            StatReason::None,
        )
        .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `いかりのつぼ_max_atk_on_crit` (`:637`)。
pub fn いかりのつぼ_max_atk_on_crit(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if b.mx.critical != Some(true) {
        return HR::cont(v);
    }
    let mon = c.defender.expect("defender が無い");
    let diff = 6 - b.mon(mon).boosts[Stat::Atk.idx()];
    if diff > 0
        && !b
            .modify_stats(
                mon,
                &[(Stat::Atk, diff)],
                Some(c.attacker),
                StatReason::None,
            )
            .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `いしあたま_ignore_recoil` (`:648`)。
pub fn いしあたま_ignore_recoil(_b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    if c.hp_reason == HpReason::Recoil {
        return HR::stop(0);
    }
    HR::cont(v)
}

/// `いたずらごころ_blocked_by_dark` (`:655`)。
pub fn いたずらごころ_blocked_by_dark(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    let def = c.defender.expect("defender が無い");
    if c.mv.category == MoveCategory::Status && targets_foe(&c.mv) && b.has_type(def, Type::Dark) {
        log_failure(
            b,
            c,
            LogCode::MoveImmuned,
            ReasonStr::Static("いたずらごころ"),
        );
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `いたずらごころ_modify_move_priority` (`:671`)。
pub fn いたずらごころ_modify_move_priority(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    HR::cont(if c.mv.category == MoveCategory::Status {
        v + 1
    } else {
        v
    })
}

/// `いろめがね_boost_ineffective` (`:678`)。
pub fn いろめがね_boost_ineffective(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if b.is_not_very_effective(c) {
        v = apply_fixed_modifier(v as i64, 8192) as i32;
    }
    HR::cont(v)
}

/// `いわはこび_modify_atk` (`:685`)。
pub fn いわはこび_modify_atk(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _modify_by_move_condition(&c.mv, v, 6144, Some(Type::Rock), None)
}

/// `_set_cramorant_form_by_hp` (`:690`)。
fn _set_cramorant_form_by_hp(b: &mut Battle, mon: MonRef) {
    let m = b.mon_mut(mon);
    let next = if m.hp as i32 * 2 > m.max_hp() as i32 {
        Species::CramorantGulping
    } else {
        Species::CramorantGorging
    };
    m.set_form(next, HpPolicy::KeepAbsolute);
    _announce_ability_triggered(b, mon);
}

/// `うのミサイル_load_prey` (`:697`, ON_MOVE_END)。
pub fn うのミサイル_load_prey(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    let mon = c.attacker;
    if b.mon(mon).name() != Species::Cramorant
        || c.mv.id != Move::Surf
        || b.mx.move_applied != Some(true)
    {
        return HR::cont(v);
    }
    _set_cramorant_form_by_hp(b, mon);
    HR::cont(v)
}

/// `うのミサイル_load_prey_on_charge` (`:716`, ON_MOVE_CHARGE)。
pub fn うのミサイル_load_prey_on_charge(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    let mon = c.attacker;
    if b.mon(mon).name() != Species::Cramorant
        || c.mv.id != Move::Dive
        || b.mon(mon).has_volatile(Volatile::Dive)
    {
        return HR::cont(v);
    }
    _set_cramorant_form_by_hp(b, mon);
    HR::cont(v)
}

/// `うのミサイル_revert_form` (`:737`, ON_SWITCH_OUT)。
pub fn うのミサイル_revert_form(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    if matches!(
        b.mon(mon).name(),
        Species::CramorantGulping | Species::CramorantGorging
    ) {
        b.mon_mut(mon)
            .set_form(Species::Cramorant, HpPolicy::KeepAbsolute);
    }
    HR::cont(v)
}

/// `うのミサイル_spit_out_prey` (`:745`, ON_DAMAGE_HIT)。
pub fn うのミサイル_spit_out_prey(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.defender.expect("defender が無い");
    let form = b.mon(mon).name();
    let m = b.mon(mon);
    if !matches!(form, Species::CramorantGulping | Species::CramorantGorging)
        || m.has_volatile(Volatile::Fly)
        || m.has_volatile(Volatile::Dig)
        || m.has_volatile(Volatile::Dive)
        || m.has_volatile(Volatile::ShadowForce)
        || b.mon(c.attacker).fainted()
    {
        return HR::cont(v);
    }
    b.mon_mut(mon)
        .set_form(Species::Cramorant, HpPolicy::KeepAbsolute);
    _announce_ability_triggered(b, mon);
    let att = c.attacker;
    let damage = (b.mon(att).max_hp() as i32 / 4).max(1);
    b.modify_hp(att, HpDelta::Value(-damage), Some(mon), HpReason::Ability);
    if form == Species::CramorantGulping {
        b.modify_stats(att, &[(Stat::Def, -1)], Some(mon), StatReason::None);
    } else {
        let opts = AilmentOpts {
            source: Some(mon),
            ..Default::default()
        };
        b.apply_ailment(att, Ailment::Paralysis, opts);
    }
    HR::cont(v)
}

/// `うるおいボイス_modify_move_type` (`:773`)。
pub fn うるおいボイス_modify_move_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: Type,
) -> HR<Type> {
    if c.mv.has_flag(MoveFlag::Sound) {
        return HR::cont(Type::Water);
    }
    HR::cont(v)
}

/// `うるおいボディ_cure_ailment_in_rain` (`:780`)。
pub fn うるおいボディ_cure_ailment_in_rain(
    b: &mut Battle,
    c: &mut EventCtx,
    v: (),
) -> HR<()> {
    let mon = c.source.expect("source が無い");
    if !rainy(b.weather_for(mon)) {
        return HR::cont(v);
    }
    if !b.mon(mon).ailment.is_active() {
        return HR::cont(v);
    }
    if b.remove_ailment(mon) {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `エアロック_check_weather_enabled` (`:795`)。
pub fn エアロック_check_weather_enabled(
    _b: &mut Battle,
    _c: &mut EventCtx,
    _v: bool,
) -> HR<bool> {
    HR::stop(false)
}

/// `エレキメイカー_activate_terrain` (`:800`)。
pub fn エレキメイカー_activate_terrain(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _activate_terrain(b, c.source, v, Terrain::ElectricTerrain, 5)
}

/// `えんかく_nullify_contact` (`:804`)。
pub fn えんかく_nullify_contact(_b: &mut Battle, _c: &mut AttackCtx, _v: bool) -> HR<bool> {
    HR::stop(false)
}

/// `おうごんのからだ_block_status_move` (`:817`)。除外技 ほろびのうた。
pub fn おうごんのからだ_block_status_move(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    if c.mv.category == MoveCategory::Status && targets_foe(&c.mv) && c.mv.id != Move::PerishSong {
        let def = c.defender.expect("defender が無い");
        _announce_ability_triggered(b, def);
        log_failure(
            b,
            c,
            LogCode::MoveImmuned,
            ReasonStr::Static("おうごんのからだ"),
        );
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `おどりこ_copy_dance_move` (`:837`, ON_AFTER_ACTION_RESOLVED)。
pub fn おどりこ_copy_dance_move(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let dancer = c.source.expect("source が無い");
    let mon = b.foe(dancer);
    if [
        Volatile::Dig,
        Volatile::Fly,
        Volatile::Dive,
        Volatile::ShadowForce,
    ]
    .iter()
    .any(|&x| b.mon(mon).has_volatile(x))
    {
        return HR::cont(v);
    }
    let Some(mv) = b.mon(dancer).last_move_name() else {
        return HR::cont(v);
    };
    if !mv.data().has_flag(MoveFlag::Dance) {
        return HR::cont(v);
    }
    if b.state(dancer.seat()).last_move_succeeded != Some(true) {
        return HR::cont(v);
    }
    _announce_ability_triggered(b, mon);
    b.run_move(mon, ActiveMove::temp(mv, false));
    HR::cont(v)
}

/// `おみとおし_reveal_foe_item` (`:879`)。
pub fn おみとおし_reveal_foe_item(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    let foe = b.foe(mon);
    if !b.mon(foe).has_item(None, false) {
        return HR::cont(v);
    }
    b.mon_mut(foe).item.revealed = true;
    _announce_ability_triggered(b, mon);
    let payload = Payload::ItemReveal {
        target: b.mon(foe).name(),
        item: b.mon(foe).item.id,
        reason: ReasonStr::Empty,
    };
    b.log(LogSrc::Mon(mon), LogCode::ItemRevealed, payload);
    HR::cont(v)
}

/// `おもかげやどし_boost_stat` (`:895`)。
pub fn おもかげやどし_boost_stat(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    let stat = match b.mon(mon).name() {
        Species::Ogerpon => Stat::Spe,
        Species::OgerponWellspring => Stat::Spd,
        Species::OgerponHearthflame => Stat::Atk,
        Species::OgerponCornerstone => Stat::Def,
        _ => return HR::cont(v),
    };
    if b.mon(mon).ability.activated_since_switch_in {
        return HR::cont(v);
    }
    b.mon_mut(mon).ability.activated_since_switch_in = true;
    _announce_ability_triggered(b, mon);
    b.modify_stats(mon, &[(stat, 1)], Some(mon), StatReason::None);
    HR::cont(v)
}

/// `おやこあい_modify_hit_count` (`:912`)。がむしゃら/ころがる は除外 (アイスボールは MOVES 未収録)。
pub fn おやこあい_modify_hit_count(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if matches!(c.mv.id, Move::Endeavor | Move::Rollout) {
        return HR::cont(v);
    }
    if c.mv.is_attack() && max_hits(&c.mv) == 1 {
        return HR::cont(2);
    }
    HR::cont(v)
}

/// `おやこあい_reduce_second_damage` (`:925`)。
pub fn おやこあい_reduce_second_damage(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if c.hit_index == 2 && v > 0 {
        return HR::cont((v / 4).max(1));
    }
    HR::cont(v)
}

/// `おわりのだいち_activate_weather` (`:938`)。
pub fn おわりのだいち_activate_weather(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _activate_weather(b, c.source, v, Weather::DesolateLand, 1)
}

/// `おわりのだいち_deactivate_strong_weather` (`:942`)。
pub fn おわりのだいち_deactivate_strong_weather(
    b: &mut Battle,
    c: &mut EventCtx,
    _v: (),
) -> HR<()> {
    _deactivate_strong_weather(b, c, Weather::DesolateLand)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    /// うのミサイル: うのみのすがたで被弾 → 通常に戻り、攻撃側に 1/4 ダメージ + B-1。
    #[test]
    fn gulp_missile_spits_prey() {
        let mut d = mon(Species::Cramorant, Move::Tackle);
        d.ability = Ability::GulpMissile;
        let mut b = battle_with(mon(Species::Pikachu, Move::Tackle), d);
        let me = active(&b, 1);
        b.mon_mut(me)
            .set_form(Species::CramorantGulping, super::HpPolicy::KeepAbsolute);
        let att = active(&b, 0);
        let max = b.mon(att).max_hp();
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        super::うのミサイル_spit_out_prey(&mut b, &mut c, PyVal::Int(1));
        assert_eq!(b.mon(me).name(), Species::Cramorant);
        assert_eq!(b.mon(att).hp, max - max / 4);
        assert_eq!(b.mon(att).boosts[Stat::Def.idx()], -1);
    }
    use crate::state::Battle;

    fn with_ability(sp: Species, a: Ability) -> crate::state::PokemonBuild {
        let mut p = mon(sp, Move::Tackle);
        p.ability = a;
        p
    }

    /// jpoke tests/abilities: 登場時に相手の攻撃 -1 + 特性表示。
    #[test]
    fn intimidate_on_switch_in() {
        let b = battle_with(
            with_ability(Species::Gyarados, Ability::Intimidate),
            mon(Species::Pikachu, Move::Tackle),
        );
        assert_eq!(b.mon(foe_of(&b, 0)).boosts[Stat::Atk as usize], -1);
        assert!(b.mon(active(&b, 0)).ability.revealed);
        assert!(log_codes(&b).contains(&LogCode::AbilityTriggered));
        assert!(!b.unsupported);
    }

    #[test]
    fn intimidate_blocked_by_substitute() {
        let mut b = battle_with(
            with_ability(Species::Gyarados, Ability::Intimidate),
            mon(Species::Pikachu, Move::Tackle),
        );
        let foe = foe_of(&b, 0);
        b.mon_mut(foe).boosts = [0; 8];
        b.apply_volatile(
            foe,
            Volatile::Substitute,
            VolatileInit {
                hp: 10,
                ..Default::default()
            },
        );
        let mut c = EventCtx::source(active(&b, 0));
        super::いかく_lower_foe_atk(&mut b, &mut c, ());
        assert_eq!(b.mon(foe).boosts[Stat::Atk as usize], 0);
    }

    fn b1() -> Battle {
        battle1(Species::Pikachu, Species::Magikarp)
    }

    #[test]
    fn thick_fat_halves_fire_ice() {
        let mut b = b1();
        let mut c = attack_ctx(&b, 0, Move::Flamethrower);
        assert_eq!(
            super::あついしぼう_reduce_fire_ice(&mut b, &mut c, 4096).value,
            2048
        );
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            super::あついしぼう_reduce_fire_ice(&mut b, &mut c, 4096).value,
            4096
        );
    }

    #[test]
    fn contrary_reverses_in_order() {
        let mut b = b1();
        let mut c = EventCtx::default();
        let v = stats(&[(Stat::Atk, 1), (Stat::Def, -2)]);
        let r = super::あまのじゃく_reverse_stat(&mut b, &mut c, v).value;
        assert_eq!(r, stats(&[(Stat::Atk, -1), (Stat::Def, 2)]));
    }

    /// jpoke test_ability_a: いたずらごころ 変化技 +1、あくタイプには無効 (MOVE_IMMUNED)。
    #[test]
    fn prankster_priority_and_dark_immunity() {
        let mut b = battle1(Species::Pikachu, Species::Umbreon);
        let mut c = attack_ctx(&b, 0, Move::ThunderWave);
        assert_eq!(
            super::いたずらごころ_modify_move_priority(&mut b, &mut c, 0).value,
            1
        );
        let mut t = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            super::いたずらごころ_modify_move_priority(&mut b, &mut t, 0).value,
            0
        );
        assert_eq!(
            super::いたずらごころ_blocked_by_dark(&mut b, &mut c, true),
            HR::stop(false)
        );
        assert_eq!(*log_codes(&b).last().unwrap(), LogCode::MoveImmuned);
    }

    #[test]
    fn parental_bond_hits_and_second_damage() {
        let mut b = b1();
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            super::おやこあい_modify_hit_count(&mut b, &mut c, 1).value,
            2
        );
        let mut d = attack_ctx(&b, 0, Move::DoubleHit);
        assert_eq!(
            super::おやこあい_modify_hit_count(&mut b, &mut d, 2).value,
            2
        );
        c.hit_index = 2;
        assert_eq!(
            super::おやこあい_reduce_second_damage(&mut b, &mut c, 3).value,
            1
        );
        assert_eq!(
            super::おやこあい_reduce_second_damage(&mut b, &mut c, 0).value,
            0
        );
        assert_eq!(
            super::おやこあい_reduce_second_damage(&mut b, &mut c, 40).value,
            10
        );
    }

    /// いかりのこうら: 1 発目の被弾前 HP を基準に、最終ヒットで半分を跨いだら発動。
    #[test]
    fn anger_shell_uses_first_hit_hp() {
        let mut b = b1();
        let def = foe_of(&b, 0);
        let max = b.mon(def).max_hp() as i32;
        let mut c = attack_ctx(&b, 0, Move::DoubleHit);
        c.hit_count = 2;
        b.mon_mut(def).hp = (max * 3 / 4) as u16;
        let first = max / 8;
        super::いかりのこうら_boost_on_half_hp(&mut b, &mut c, PyVal::Int(first as i64));
        assert_eq!(c.angershell_hp_before, Some(max * 3 / 4 + first));
        assert_eq!(b.mon(def).boosts[Stat::Atk.idx()], 0);
        c.hit_index = 2;
        b.mon_mut(def).hp = (max / 2) as u16;
        super::いかりのこうら_boost_on_half_hp(&mut b, &mut c, PyVal::Int(1));
        let bo = b.mon(def).boosts;
        assert_eq!(
            (
                bo[Stat::Atk.idx()],
                bo[Stat::Def.idx()],
                bo[Stat::Spe.idx()]
            ),
            (1, -1, 1)
        );
    }

    #[test]
    fn ice_body_heals_only_in_snow() {
        let mut b = b1();
        let me = active(&b, 0);
        b.mon_mut(me).hp = 1;
        let mut c = EventCtx::source(me);
        super::アイスボディ_heal(&mut b, &mut c, ());
        assert_eq!(b.mon(me).hp, 1);
        b.set_weather(Weather::Snow, 5);
        super::アイスボディ_heal(&mut b, &mut c, ());
        assert_eq!(
            b.mon(me).hp as i32,
            1 + (b.mon(me).max_hp() as i32 / 16).max(1)
        );
        assert!(b.mon(me).ability.revealed);
    }

    #[test]
    fn liquid_voice_sound_to_water() {
        let mut b = b1();
        let mut c = attack_ctx(&b, 0, Move::HyperVoice);
        assert_eq!(
            super::うるおいボイス_modify_move_type(&mut b, &mut c, Type::Normal).value,
            Type::Water
        );
    }

    #[test]
    fn rks_system_sets_override_type() {
        let mut p = mon(Species::Pikachu, Move::Tackle);
        p.item = Item::FireMemory;
        let mut b = battle_with(p, mon(Species::Magikarp, Move::Tackle));
        let me = active(&b, 0);
        super::ARシステム_apply_type(&mut b, &mut EventCtx::source(me), ());
        assert_eq!(b.mon(me).types().as_slice(), &[Type::Fire]);
    }
}
