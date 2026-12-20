//! `handlers/item.py`: 先頭が「ha」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;
use fj_data::{Event, EventKind, Nature};

use super::common::*;

/// `はっきんだま_modify_power` (`handlers/item.py:1552`)。
pub fn はっきんだま_modify_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _dedicated_item_modify_power(
        b,
        c,
        v,
        &[Species::Giratina, Species::GiratinaOrigin],
        &[Type::Dragon, Type::Ghost],
    )
}

/// `ハバンのみ_modify_super_effective_damage` (`:1559`)。
pub fn ハバンのみ_modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_super_effective_damage(b, c, v, Type::Dragon, 0.5, true)
}

/// `バコウのみ_modify_super_effective_damage` (`:1563`)。
pub fn バコウのみ_modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_super_effective_damage(b, c, v, Type::Flying, 0.5, true)
}

/// `バンジのみ_heal_on_quarter_hp` (`:1567`)。
pub fn バンジのみ_heal_on_quarter_hp(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    use Nature::*;
    _heal_berry(
        b,
        c,
        v,
        4,
        BerryHeal::Ratio(1.0 / 3.0),
        &[Naughty, Lax, Rash, Naive],
    )
}

/// `ばんのうがさ_weather_immune` (`:1578`, ON_CHECK_WEATHER_IMMUNE)。
pub fn ばんのうがさ_weather_immune(b: &mut Battle, _c: &mut EventCtx, v: bool) -> HR<bool> {
    if matches!(
        b.weather(),
        Weather::Sun | Weather::Rain | Weather::DesolateLand | Weather::PrimordialSea
    ) {
        return HR::cont(true);
    }
    HR::cont(v)
}

/// `パワフルハーブ_skip_charge` (`:1588`, ON_MOVE_CHARGE): 溜め技 (ON_MOVE_CHARGE ハンドラを持つ技) の溜めを飛ばす。
pub fn パワフルハーブ_skip_charge(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let has_charge =
        c.mv.id
            .data()
            .handlers
            .iter()
            .any(|h| h.event == EventKind::Event(Event::OnMoveCharge));
    if !has_charge {
        return HR::cont(v);
    }
    let w = b.weather();
    let blocks = (w == Weather::DesolateLand && c.mv.ty == Type::Water)
        || (w == Weather::PrimordialSea && c.mv.ty == Type::Fire);
    if !blocks {
        _announce_and_consume_item(b, c.attacker, true);
    }
    HR::stop(true)
}

/// `パンチグローブ_boost_punch_power` (`:1614`)。
pub fn パンチグローブ_boost_punch_power(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if c.mv.has_flag(MoveFlag::Punch) {
        return HR::cont(apply_fixed_modifier(v as i64, 4506) as i32);
    }
    HR::cont(v)
}

/// `パンチグローブ_negate_punch_contact` (`:1621`, ON_CHECK_CONTACT)。
pub fn パンチグローブ_negate_punch_contact(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    if c.mv.has_flag(MoveFlag::Punch) {
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `ひかりごけ_boost_spdef_on_water_hit` (`:1628`)。
pub fn ひかりごけ_boost_spdef_on_water_hit(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    _boost_stat_on_type_hit(b, c, v, Type::Water, &[(Stat::Spd, 1)])
}

/// `ひかりのこな_reduce_accuracy` (`:1633`)。
pub fn ひかりのこな_reduce_accuracy(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    match v {
        Some(a) if !c.mv.has_flag(MoveFlag::Ohko) => {
            HR::cont(Some(apply_fixed_modifier(a as i64, 3686) as i32))
        }
        _ => HR::cont(v),
    }
}

/// `ひかりのねんど_resolve_field_count` (`:1643`)。
pub fn ひかりのねんど_resolve_field_count(
    _b: &mut Battle,
    _c: &mut EventCtx,
    v: (Field, i32),
) -> HR<(Field, i32)> {
    _resolve_field_count(
        v,
        &[Field::Reflect, Field::LightScreen, Field::AuroraVeil],
        3,
    )
}

/// `ひのたまプレート_modify_power_by_type` (`:1647`)。
pub fn ひのたまプレート_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Fire, 4915)
}

/// `ヒメリのみ_restore_pp` (`:1669`, ON_PP_CONSUMED): 使用技の PP が 0 なら回復。
pub fn ヒメリのみ_restore_pp(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mon = c.attacker;
    if b.active_move_pp(&c.mv) == 0 {
        let pp = himeri_pp_restore_cap(b, mon).min(c.mv.id.data().pp);
        b.set_active_move_pp(&mut c.mv, pp);
        _announce_and_consume_item(b, mon, true);
    }
    HR::cont(v)
}

/// `ヒメリのみ_restore_pp_if_any_move_empty` (`:1678`)。
pub fn ヒメリのみ_restore_pp_if_any_move_empty(
    b: &mut Battle,
    c: &mut EventCtx,
    v: (),
) -> HR<()> {
    let mon = c.source.expect("ヒメリのみ: source が無い");
    if let Some(i) = himeri_select_move_to_restore(b, mon) {
        let cap = himeri_pp_restore_cap(b, mon);
        let s = &mut b.mon_mut(mon).moves[i as usize];
        s.pp = cap.min(s.id.data().pp).min(u8::MAX as u32) as u8;
        _announce_and_consume_item(b, mon, true);
    }
    HR::cont(v)
}

/// `ビアーのみ_modify_super_effective_damage` (`:1696`)。
pub fn ビアーのみ_modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_super_effective_damage(b, c, v, Type::Poison, 0.5, true)
}

/// `ビビリだま_boost_speed_on_intimidate` (`:1700`, ON_BEFORE_MODIFY_STAT)。
pub fn ビビリだま_boost_speed_on_intimidate(
    b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    let mon = c.target.expect("ビビリだま: target が無い");
    let ab = b.mon(mon).ability.name();
    if c.stat_reason != StatReason::Intimidate
        || !v.iter().any(|&(s, _)| s == Stat::Atk)
        || ab == Ability::MirrorArmor
    {
        return HR::cont(v);
    }
    let reversed = matches!(ab, Ability::Contrary | Ability::GuardDog);
    let atk = b.mon(mon).boosts[Stat::Atk.idx()];
    let at_limit = if reversed { atk >= 6 } else { atk <= -6 };
    if !at_limit
        && !b
            .modify_stats(mon, &[(Stat::Spe, 1)], None, StatReason::None)
            .is_empty()
    {
        _announce_and_consume_item(b, mon, true);
    }
    HR::cont(v)
}

/// `ピントレンズ_boost_critical_rank` (`:1729`)。
pub fn ピントレンズ_boost_critical_rank(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    HR::cont(v + 1)
}

/// `フィラのみ_heal_on_quarter_hp` (`:1734`)。
pub fn フィラのみ_heal_on_quarter_hp(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    use Nature::*;
    _heal_berry(
        b,
        c,
        v,
        4,
        BerryHeal::Ratio(1.0 / 3.0),
        &[Bold, Modest, Calm, Timid],
    )
}

/// `ふうせん_check_floating` (`:1745`)。
pub fn ふうせん_check_floating(_b: &mut Battle, _c: &mut EventCtx, _v: bool) -> HR<bool> {
    HR::cont(true)
}

/// `ふうせん_pop_on_hit` (`:1750`, ON_HIT): 割れて消費 (track_loss=False)。
pub fn ふうせん_pop_on_hit(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.defender.expect("ふうせん: defender が無い");
    _announce_and_consume_item(b, mon, false);
    HR::cont(v)
}

/// `フォーカスレンズ_boost_accuracy_second` (`:1767`)。
pub fn フォーカスレンズ_boost_accuracy_second(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    let Some(a) = v else {
        return HR::cont(v);
    };
    if c.mv.has_flag(MoveFlag::Ohko) {
        return HR::cont(v);
    }
    let d = c.defender.expect("フォーカスレンズ: defender が無い");
    if b.state(d.seat()).has_switched {
        return HR::cont(v);
    }
    let is_second = match b.is_second_actor(c.attacker.seat()) {
        Some(x) => x,
        None => b.mon(d).last_move.is_some(),
    };
    if is_second {
        return HR::cont(Some(apply_fixed_modifier(a as i64, 4915) as i32));
    }
    HR::cont(v)
}

/// `ふしぎのプレート_modify_power_by_type` (`:1793`)。
pub fn ふしぎのプレート_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Psychic, 4915)
}

/// `ブーストエナジー_refresh_paradox_charge` (`:1827`, ON_ITEM_ENABLED / ON_ITEM_GAINED)。
pub fn ブーストエナジー_refresh_paradox_charge(
    b: &mut Battle,
    c: &mut EventCtx,
    v: (),
) -> HR<()> {
    crate::handlers::ability_paradox::refresh_paradox_charge_state(b, c, v)
}

/// `ブーストエナジー_prevent_item_change` (`:1797`)。
pub fn ブーストエナジー_prevent_item_change(
    b: &mut Battle,
    c: &mut EventCtx,
    v: bool,
) -> HR<bool> {
    let Some(mon) = c.target else {
        return HR::cont(v);
    };
    let paradox = |a: Ability| matches!(a, Ability::Protosynthesis | Ability::QuarkDrive);
    if paradox(b.mon(mon).ability.id) && c.source != Some(mon) {
        return HR::stop(false);
    }
    if c.is_exchange {
        let foe = b.foe(mon);
        if paradox(b.mon(foe).ability.id) {
            return HR::stop(false);
        }
    }
    HR::cont(v)
}

/// `ホズのみ_modify_super_effective_damage` (`:1832`): ノーマル技なら抜群不要で半減。
pub fn ホズのみ_modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_super_effective_damage(b, c, v, Type::Normal, 0.5, false)
}

/// `ぼうごパット_block_contact_reaction` (`:1839`)。
pub fn ぼうごパット_block_contact_reaction(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    _v: bool,
) -> HR<bool> {
    HR::stop(false)
}

/// `ぼうじんゴーグル_block_powder_move` (`:1849`, ON_BEFORE_APPLY_MOVE)。
pub fn ぼうじんゴーグル_block_powder_move(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    if c.mv.has_flag(MoveFlag::Powder) {
        _announce_item_triggered(b, c.defender.expect("ぼうじんゴーグル: defender が無い"));
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `ぼうじんゴーグル_block_weather_damage` (`:1857`, ON_MODIFY_NON_MOVE_DAMAGE)。
pub fn ぼうじんゴーグル_block_weather_damage(
    _b: &mut Battle,
    c: &mut EventCtx,
    v: i32,
) -> HR<i32> {
    if c.hp_reason == HpReason::Sandstorm {
        return HR::stop(0);
    }
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    #[test]
    fn air_balloon_floats_and_pops() {
        let mut p = mon(Species::Magikarp, Move::Tackle);
        p.item = Item::AirBalloon;
        let mut b = battle_with(mon(Species::Pikachu, Move::Tackle), p);
        let foe = foe_of(&b, 0);
        assert!(b.is_floating(foe));
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        super::ふうせん_pop_on_hit(&mut b, &mut c, PyVal::Int(1));
        assert_eq!(b.mon(foe).item.name(), Item::None);
        assert_eq!(b.mon(foe).mem_battle.last_lost_item, Item::None);
    }

    #[test]
    fn safety_goggles_block_sandstorm() {
        let mut p = mon(Species::Pikachu, Move::Tackle);
        p.item = Item::SafetyGoggles;
        let mut b = battle_with(p, mon(Species::Magikarp, Move::Tackle));
        b.set_weather(Weather::Sandstorm, 5);
        let me = active(&b, 0);
        let max = b.mon(me).max_hp();
        crate::handlers::field::すなあらし_turn_end(&mut b, &mut EventCtx::source(me), ());
        assert_eq!(b.mon(me).hp, max);
    }
}
