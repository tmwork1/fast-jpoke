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
