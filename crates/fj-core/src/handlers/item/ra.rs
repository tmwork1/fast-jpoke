//! `handlers/item.py`: 先頭が「ra」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

use super::common::*;

/// `ラムのみ_cure_ailment_and_confusion` (`handlers/item.py:2077`)。
pub fn ラムのみ_cure_ailment_and_confusion(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("ラムのみ: source が無い");
    if _cure_ailment_and_confusion(b, mon) {
        _announce_and_consume_item(b, mon, true);
    }
    HR::cont(v)
}

/// `ラムのみ_cure_ailment_and_confusion_on_apply_ailment` (`:2086`, ON_APPLY_AILMENT)。
pub fn ラムのみ_cure_ailment_and_confusion_on_apply_ailment(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Ailment,
) -> HR<Ailment> {
    let mon = c.target.expect("ラムのみ: target が無い");
    if _cure_ailment_and_confusion(b, mon) {
        _announce_and_consume_item(b, mon, true);
    }
    HR::cont(v)
}

/// `ラムのみ_cure_ailment_and_confusion_on_confuse` (`:2095`, ON_VOLATILE_START)。
pub fn ラムのみ_cure_ailment_and_confusion_on_confuse(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    let mon = c.source.expect("ラムのみ: source が無い");
    if v != Volatile::Confusion {
        return HR::cont(v);
    }
    if _cure_ailment_and_confusion(b, mon) {
        _announce_and_consume_item(b, mon, true);
    }
    HR::cont(v)
}

/// `りゅうのキバ_modify_power_by_type` (`:2106`)。
pub fn りゅうのキバ_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Dragon, 4915)
}

/// `りゅうのプレート_modify_power_by_type` (`:2110`)。
pub fn りゅうのプレート_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Dragon, 4915)
}

/// `リュガのみ_boost_defense` (`:2114`)。
pub fn リュガのみ_boost_defense(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    _boost_on_quarter_hp(b, c, v, Stat::Def, 1)
}

/// `リリバのみ_modify_super_effective_damage` (`:2119`)。
pub fn リリバのみ_modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_super_effective_damage(b, c, v, Type::Steel, 0.5, true)
}

/// `リンドのみ_modify_super_effective_damage` (`:2123`)。
pub fn リンドのみ_modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_super_effective_damage(b, c, v, Type::Grass, 0.5, true)
}

/// `_ルームサービス_try_trigger` (`:2127`)。
fn room_service_try_trigger(b: &mut Battle, mon: MonRef) {
    if !b
        .modify_stats(mon, &[(Stat::Spe, -1)], Some(mon), StatReason::None)
        .is_empty()
    {
        _announce_and_consume_item(b, mon, true);
    }
}

/// `ルームサービス_drop_speed_on_switch_in` (`:2138`)。
pub fn ルームサービス_drop_speed_on_switch_in(
    b: &mut Battle,
    c: &mut EventCtx,
    v: (),
) -> HR<()> {
    let mon = c.source.expect("ルームサービス: source が無い");
    if b.global.slots[GlobalField::TrickRoom as usize].is_active() {
        room_service_try_trigger(b, mon);
    }
    HR::cont(v)
}

/// `ルームサービス_drop_speed_on_trick_room` (`:2147`, ON_FIELD_ACTIVATE)。
pub fn ルームサービス_drop_speed_on_trick_room(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Field,
) -> HR<Field> {
    let mon = c.source.expect("ルームサービス: source が無い");
    // `value.name == "トリックルーム"` (無効化中は name が空)
    if v == Field::TrickRoom
        && b.global.slots[GlobalField::TrickRoom as usize]
            .disabled
            .is_empty()
    {
        room_service_try_trigger(b, mon);
    }
    HR::cont(v)
}

/// `_レッドカード_should_trigger` (`:2156`)。
fn red_card_should_trigger(b: &Battle, c: &AttackCtx) -> bool {
    let mon = c.defender.expect("レッドカード: defender が無い");
    !(b.mon(mon).fainted()
        || c.substitute_damage != 0
        || c.hit_index != c.hit_count
        || b.mon(c.attacker).fainted()
        || is_sheer_force_blocked(b, c))
}

/// `_レッドカード_try_force_switch` (`:2171`): [R] 控えから `choice`。
fn red_card_try_force_switch(b: &mut Battle, c: &AttackCtx) {
    let mon = c.defender.expect("レッドカード: defender が無い");
    let foe = c.attacker;
    let seat = foe.seat();
    let cmds = get_forced_switch_commands_at(b, seat);
    if cmds.is_empty() {
        return;
    }
    _announce_and_consume_item(b, mon, true);
    if b.mon(foe).has_volatile(Volatile::Ingrain)
        || matches!(
            b.mon(foe).ability.name(),
            Ability::SuctionCups | Ability::GuardDog
        )
    {
        return;
    }
    let idx = cmds[b.event_pick(crate::state::Event::ForcedSwitch, foe, cmds.len())];
    b.run_switch_at(seat, idx, true);
}

/// `レッドカード_force_switch` (`:2201`, ON_DAMAGE_HIT)。
pub fn レッドカード_force_switch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    if red_card_should_trigger(b, c) {
        red_card_try_force_switch(b, c);
    }
    HR::cont(v)
}

/// `レッドカード_force_switch_on_zero_damage` (`:2217`, ON_HIT): 実ダメージ 0 のときのみ。
pub fn レッドカード_force_switch_on_zero_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let zero = v.as_int().map(|x| x <= 0).unwrap_or(false);
    if zero && red_card_should_trigger(b, c) {
        red_card_try_force_switch(b, c);
    }
    HR::cont(v)
}

/// `レンブのみ_retaliate_special` (`:2230`)。
pub fn レンブのみ_retaliate_special(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    _retaliate_on_category(b, c, v, MoveCategory::Special)
}

/// `ロゼルのみ_modify_super_effective_damage` (`:2235`)。
pub fn ロゼルのみ_modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_super_effective_damage(b, c, v, Type::Fairy, 0.5, true)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    #[test]
    fn lum_cures_status_and_confusion() {
        let mut p = mon(Species::Magikarp, Move::Tackle);
        p.item = Item::LumBerry;
        let mut b = battle_with(mon(Species::Pikachu, Move::Tackle), p);
        let foe = foe_of(&b, 0);
        b.set_ailment(foe, Ailment::Burn, None, None, true);
        assert_eq!(b.mon(foe).ailment.id, Ailment::None);
        assert_eq!(b.mon(foe).item.name(), Item::None);
    }

    #[test]
    fn red_card_forces_switch() {
        use crate::state::PokemonBuild;
        let mut p = mon(Species::Magikarp, Move::Tackle);
        p.item = Item::RedCard;
        let mut b = battle_teams(
            &[
                mon(Species::Pikachu, Move::Tackle),
                PokemonBuild::new(Species::Eevee),
            ],
            &[p],
        );
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        super::レッドカード_force_switch(&mut b, &mut c, PyVal::Int(10));
        assert_eq!(b.state(0).active, Some(1));
    }
}
