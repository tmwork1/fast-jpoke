//! `handlers/ability.py`: 英字始まりの共通ハンドラと、行をまたぐ共通ヘルパ (指揮者所有, docs/PHASE3.md)。
//! 名前は jpoke と同じ (先頭 `_` も保つ)。

use crate::handlers::prelude::*;

/// `announce_ability_triggered` (`handlers/ability.py:108`, ON_SWITCH_IN / ON_ABILITY_ENABLED)。
/// jpoke `ctx.source or ctx.attacker`: 両イベントとも EventCtx なので source。
pub fn announce_ability_triggered(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("announce_ability_triggered: source が無い");
    _announce_ability_triggered(b, mon);
    HR::cont(v)
}

/// `_announce_ability_triggered` (`:128`): `ability.revealed = True` + ABILITY_TRIGGERED (base_name = `ability.id`)。
pub fn _announce_ability_triggered(b: &mut Battle, mon: MonRef) {
    let m = b.mon_mut(mon);
    m.ability.revealed = true;
    let ability = m.ability.id;
    let payload = Payload::Ability {
        ability,
        message: ReasonStr::Empty,
        reason: ReasonStr::Empty,
    };
    b.log(LogSrc::Mon(mon), LogCode::AbilityTriggered, payload);
}

/// `_announce_ability_effect_ended` (`:142`): ABILITY_EFFECT_ENDED (message は呼び出し側の固有文言、末尾「！」なし)。
pub fn _announce_ability_effect_ended(b: &mut Battle, mon: MonRef, message: &'static str) {
    let ability = b.mon(mon).ability.id;
    let payload = Payload::Ability {
        ability,
        message: ReasonStr::Static(message),
        reason: ReasonStr::Empty,
    };
    b.log(LogSrc::Mon(mon), LogCode::AbilityEffectEnded, payload);
}

/// `_crossed_half_hp` (`:156`)。実体は `handlers::common::crossed_half_hp`。
#[inline]
pub fn _crossed_half_hp(hp_before: i32, hp_after: i32, max_hp: i32) -> bool {
    crossed_half_hp(hp_before, hp_after, max_hp)
}

/// `_modify_by_move_condition` (`:250`): 技タイプ一致 or フラグ一致で固定倍率補正。
pub fn _modify_by_move_condition(
    mv: &ActiveMove,
    v: i32,
    modifier: i64,
    move_type: Option<Type>,
    move_flag: Option<MoveFlag>,
) -> HR<i32> {
    let mut v = v;
    if move_type.is_some_and(|t| mv.ty == t) || move_flag.is_some_and(|f| mv.has_flag(f)) {
        v = apply_fixed_modifier(v as i64, modifier) as i32;
    }
    HR::cont(v)
}

/// `_activate_weather` (`:264`): より強い天候に阻まれて変わらなくても特性は表示 (既に同じ天候なら表示しない)。
pub fn _activate_weather<V>(
    b: &mut Battle,
    mon: Option<MonRef>,
    v: V,
    weather: Weather,
    count: i8,
) -> HR<V> {
    let Some(mon) = mon else { return HR::cont(v) };
    let activated = b.apply_weather(weather, count, Some(mon));
    if activated || b.weather.current != weather {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `_activate_terrain` (`:299`)。
pub fn _activate_terrain<V>(
    b: &mut Battle,
    mon: Option<MonRef>,
    v: V,
    terrain: Terrain,
    count: i8,
) -> HR<V> {
    if let Some(mon) = mon {
        if b.apply_terrain(terrain, count, Some(mon)) {
            _announce_ability_triggered(b, mon);
        }
    }
    HR::cont(v)
}

/// `_block_stat_drop_by_foe` (`:310`): 相手由来のランク低下を除去 (stat=None なら全能力)。順序保持。
pub fn _block_stat_drop_by_foe(v: StatDelta, c: &EventCtx, stat: Option<Stat>) -> StatDelta {
    if c.source.is_some() && c.source != c.target {
        return v
            .into_iter()
            .filter(|&(s, d)| d >= 0 || stat.is_some_and(|x| x != s))
            .collect();
    }
    v
}

/// `_prevent_ailment` (`:325`, ON_BEFORE_APPLY_AILMENT): `blocked` が None なら全て防ぐ。
/// 防いだら特性表示 + AILMENT_PREVENTED (display_reason = `ability.name`) で `""` / stop。
pub fn _prevent_ailment(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Ailment,
    blocked: Option<&[Ailment]>,
) -> HR<Ailment> {
    if blocked.is_none_or(|xs| xs.contains(&v)) {
        let t = c.target.expect("_prevent_ailment: target が無い");
        _announce_ability_triggered(b, t);
        let reason = ReasonStr::Ability(b.mon(t).ability.name());
        b.log(
            LogSrc::Mon(t),
            LogCode::AilmentPrevented,
            Payload::Ailment {
                ailment: v,
                source: None,
                reason,
            },
        );
        return HR::stop(Ailment::None);
    }
    HR::cont(v)
}

/// `_prevent_volatile` (`:348`, ON_BEFORE_APPLY_VOLATILE)。防いだら `None` (= `Volatile::None`) / stop。
pub fn _prevent_volatile(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
    blocked: Option<&[Volatile]>,
) -> HR<Volatile> {
    if blocked.is_none_or(|xs| xs.contains(&v)) {
        let t = c.target.expect("_prevent_volatile: target が無い");
        _announce_ability_triggered(b, t);
        let reason = ReasonStr::Ability(b.mon(t).ability.name());
        b.log(
            LogSrc::Mon(t),
            LogCode::VolatilePrevented,
            Payload::Volatile {
                volatile: v,
                source: None,
                reason,
            },
        );
        return HR::stop(Volatile::None);
    }
    HR::cont(v)
}

/// `prevent_poison_ailment` (`:1399`)。
pub fn prevent_poison_ailment(b: &mut Battle, c: &mut EventCtx, v: Ailment) -> HR<Ailment> {
    _prevent_ailment(b, c, v, Some(&[Ailment::Poison, Ailment::Toxic]))
}
/// `prevent_paralysis_ailment` (`:1402`)。
pub fn prevent_paralysis_ailment(b: &mut Battle, c: &mut EventCtx, v: Ailment) -> HR<Ailment> {
    _prevent_ailment(b, c, v, Some(&[Ailment::Paralysis]))
}
/// `prevent_burn_ailment` (`:1405`)。
pub fn prevent_burn_ailment(b: &mut Battle, c: &mut EventCtx, v: Ailment) -> HR<Ailment> {
    _prevent_ailment(b, c, v, Some(&[Ailment::Burn]))
}
/// `prevent_sleep_ailment` (`:1408`)。
pub fn prevent_sleep_ailment(b: &mut Battle, c: &mut EventCtx, v: Ailment) -> HR<Ailment> {
    _prevent_ailment(b, c, v, Some(&[Ailment::Sleep]))
}
/// `prevent_freeze_ailment` (`:1411`)。
pub fn prevent_freeze_ailment(b: &mut Battle, c: &mut EventCtx, v: Ailment) -> HR<Ailment> {
    _prevent_ailment(b, c, v, Some(&[Ailment::Freeze]))
}

// ---------------------------------------------------------------------------
// Phase 3 統合: H-ab1 (ab1_shared) / H-ab2 (ta.rs) が重複実装していた jpoke ability.py の private ヘルパ。
// ---------------------------------------------------------------------------

use crate::state::Interrupt;

/// `ctx.move.max_hits` (`model/move.py:114`)。
#[inline]
pub(crate) fn max_hits(mv: &ActiveMove) -> u8 {
    mv.id.data().multi_hit.map_or(1, |m| m.max)
}

/// `ctx.move.target == "foe"`。
#[inline]
pub(crate) fn targets_foe(mv: &ActiveMove) -> bool {
    mv.id.data().target == MoveTarget::Foe
}

/// `_apply_type_absorb` (`handlers/ability.py:220`)。
pub(crate) fn _apply_type_absorb(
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
    log_move_failure(b, c, LogCode::MoveImmuned, reason);
    if heal_ratio > 0.0 {
        b.modify_hp(defender, HpDelta::Ratio(heal_ratio), None, HpReason::None);
    }
    if let Some(stats) = stats {
        b.modify_stats(defender, stats, Some(c.attacker), StatReason::None);
    }
    HR::stop(false)
}

/// `_apply_contact_counter_ailment` (`:172`): [R] 接触反応時のみ `random()`。
pub(crate) fn _apply_contact_counter_ailment(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
    ailment: Ailment,
    chance: f64,
) -> HR<PyVal> {
    let defender = c.defender.expect("defender が無い");
    if b.is_contact_reaction(c)
        && b.event_chance(crate::state::Event::AbilityTrigger, defender, chance)
    {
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
pub(crate) fn _apply_contact_counter_chip(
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
pub(crate) fn _trigger_emergency_switch(b: &mut Battle, mon: MonRef) {
    let seat = mon.seat();
    if b.has_available_bench(seat) {
        b.state_mut(seat).interrupt = Interrupt::Emergency;
        _announce_ability_triggered(b, mon);
    }
}

/// `_cure_ailment_on_enable` (`:371`)。
pub(crate) fn _cure_ailment_on_enable(b: &mut Battle, c: &EventCtx, blocked: &[Ailment]) -> HR<()> {
    let Some(mon) = c.source else {
        return HR::cont(());
    };
    if blocked.contains(&b.mon(mon).ailment.name()) && b.remove_ailment(mon) {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(())
}

/// `_ignore_sandstorm_damage` (`:319`)。
pub(crate) fn _ignore_sandstorm_damage(c: &EventCtx, v: i32) -> HR<i32> {
    if c.hp_reason == HpReason::Sandstorm {
        return HR::stop(0);
    }
    HR::cont(v)
}

/// `_boost_on_move_ko` (`:1612`)。
pub(crate) fn _boost_on_move_ko(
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
pub(crate) fn _deactivate_strong_weather(b: &mut Battle, c: &EventCtx, weather: Weather) -> HR<()> {
    let source = c.source.expect("source が無い");
    let foe = b.foe(source);
    if b.weather() == weather && b.mon(foe).ability.name() != b.mon(source).ability.name() {
        b.remove_weather();
    }
    HR::cont(())
}

/// きもったま / しんがん 共通: ノーマル/かくとう技のゴースト無効を外した相性 (`:1374`, `:1885`)。
pub(crate) fn ghost_immune_bypass(b: &Battle, c: &AttackCtx, v: i32) -> HR<i32> {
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

const SKIN_ALWAYS_EXEMPT_MOVES: [Move; 3] = [Move::WeatherBall, Move::Judgment, Move::TerrainPulse];
const SKIN_TERA_EXEMPT_MOVES: [Move; 2] = [Move::TeraBlast, Move::TeraStarstorm];

/// `_skin_is_exempt` (`:2109`)。jpoke の集合のうち MOVES 未収録の技は比較が常に偽なので省く。
pub(crate) fn _skin_is_exempt(b: &Battle, c: &AttackCtx) -> bool {
    let name = c.mv.id;
    if SKIN_ALWAYS_EXEMPT_MOVES.contains(&name) || name == Move::RevelationDance {
        return true;
    }
    SKIN_TERA_EXEMPT_MOVES.contains(&name) && b.mon(c.attacker).is_terastallized
}

/// `_skin_modify_move_type` (`:2122`)。
pub(crate) fn _skin_modify_move_type(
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
pub(crate) fn _skin_boost_power(b: &Battle, c: &AttackCtx, v: i32, trigger: Type) -> HR<i32> {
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
pub(crate) fn held_item_name(b: &Battle, mon: MonRef) -> Item {
    let m = b.mon(mon);
    if m.has_item(None, false) {
        m.item.name()
    } else {
        Item::None
    }
}

/// `_cure_volatile_on_enable` (`:393`, ON_ABILITY_ENABLED)。
pub(crate) fn _cure_volatile_on_enable(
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

/// `_overwrite_ability_on_contact` (`:4310`)。書き換えたら true。
pub(crate) fn _overwrite_ability_on_contact(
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
pub(crate) fn _pyval_int(v: &PyVal) -> i64 {
    v.as_int().expect("int/bool 以外の値")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;

    #[test]
    fn prevent_ailment_logs_and_stops() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let t = active(&b, 0);
        let mut c = EventCtx::target(t);
        assert_eq!(
            prevent_burn_ailment(&mut b, &mut c, Ailment::Paralysis),
            HR::cont(Ailment::Paralysis)
        );
        assert_eq!(
            prevent_burn_ailment(&mut b, &mut c, Ailment::Burn),
            HR::stop(Ailment::None)
        );
        assert!(b.mon(t).ability.revealed);
        let codes = log_codes(&b);
        assert_eq!(
            &codes[codes.len() - 2..],
            &[LogCode::AbilityTriggered, LogCode::AilmentPrevented]
        );
    }

    #[test]
    fn block_stat_drop_keeps_order_and_rises() {
        let src = MonRef::new(1, 0);
        let tgt = MonRef::new(0, 0);
        let c = EventCtx {
            source: Some(src),
            target: Some(tgt),
            ..Default::default()
        };
        let v = stats(&[(Stat::Atk, -1), (Stat::Def, 1), (Stat::Spe, -2)]);
        assert_eq!(
            _block_stat_drop_by_foe(v.clone(), &c, None),
            stats(&[(Stat::Def, 1)])
        );
        assert_eq!(
            _block_stat_drop_by_foe(v.clone(), &c, Some(Stat::Atk)),
            stats(&[(Stat::Def, 1), (Stat::Spe, -2)])
        );
        let selfc = EventCtx {
            source: Some(tgt),
            target: Some(tgt),
            ..Default::default()
        };
        assert_eq!(_block_stat_drop_by_foe(v.clone(), &selfc, None), v);
    }

    #[test]
    fn modify_by_move_condition() {
        let mv = ActiveMove::temp(Move::Flamethrower, false);
        assert_eq!(
            _modify_by_move_condition(&mv, 100, 6144, Some(Type::Fire), None).value,
            150
        );
        assert_eq!(
            _modify_by_move_condition(&mv, 100, 6144, Some(Type::Water), None).value,
            100
        );
    }
}
