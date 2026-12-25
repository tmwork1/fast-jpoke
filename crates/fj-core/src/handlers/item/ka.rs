//! `handlers/item.py`: 先頭が「ka」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

use super::common::*;

/// `かいがらのすず_drain_on_hit` (`handlers/item.py:672`, ON_HIT): 全ヒット合計ダメージの 1/8 を最終ヒット後に回復。
pub fn かいがらのすず_drain_on_hit(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if is_sheer_force_blocked(b, c) {
        return HR::cont(v);
    }
    // `value or ctx.substitute_damage`
    let damage = if v.truthy() {
        v.as_int().unwrap_or(0) as i32
    } else {
        c.substitute_damage
    };
    let total = c.shell_bell_total_damage.unwrap_or(0) + damage;
    let def = c.defender.expect("かいがらのすず: defender が無い");
    let att = c.attacker;
    let last = c.hit_index == c.hit_count || b.mon(def).fainted() || b.mon(att).fainted();
    if !last {
        c.shell_bell_total_damage = Some(total);
        return HR::cont(v);
    }
    let heal = floordiv(total as i64, 8) as i32;
    if !b.mon(att).fainted()
        && heal > 0
        && b.modify_hp(att, HpDelta::Value(heal), None, HpReason::None) != 0
    {
        _announce_item_triggered(b, att);
    }
    HR::cont(v)
}

/// `かえんだま_apply_burn` (`:708`, ON_TURN_END)。
pub fn かえんだま_apply_burn(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _apply_ailment_from_item(b, c, Ailment::Burn);
    HR::cont(v)
}

/// `カゴのみ_cure_sleep` (`:713`)。
pub fn カゴのみ_cure_sleep(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _cure_ailment_berry(b, c, &[Ailment::Sleep]);
    HR::cont(v)
}

/// `カゴのみ_cure_sleep_on_apply` (`:717`, ON_APPLY_AILMENT)。
pub fn カゴのみ_cure_sleep_on_apply(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Ailment,
) -> HR<Ailment> {
    _cure_ailment_berry_on_apply(b, c, v, &[Ailment::Sleep]);
    HR::cont(v)
}

/// `カシブのみ_modify_super_effective_damage` (`:722`)。
pub fn カシブのみ_modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_super_effective_damage(b, c, v, Type::Ghost, 0.5, true)
}

/// `かたいいし_modify_power_by_type` (`:726`)。
pub fn かたいいし_modify_power_by_type(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Rock, 4915)
}

/// `カムラのみ_boost_speed` (`:730`)。
pub fn カムラのみ_boost_speed(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    _boost_on_quarter_hp(b, c, v, Stat::Spe, 1)
}

/// `からぶりほけん_boost_speed_on_miss` (`:735`, ON_MISS)。
pub fn からぶりほけん_boost_speed_on_miss(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: (),
) -> HR<()> {
    let mon = c.attacker;
    if c.mv.has_flag(MoveFlag::Ohko) || c.hit_index != 1 {
        return HR::cont(v);
    }
    if !b
        .modify_stats(mon, &[(Stat::Spe, 2)], None, StatReason::None)
        .is_empty()
    {
        _announce_and_consume_item(b, mon, true);
    }
    HR::cont(v)
}

/// `がんせきプレート_modify_power_by_type` (`:753`)。
pub fn がんせきプレート_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Rock, 4915)
}

/// `きあいのタスキ_survive_ohko` (`:757`, ON_MODIFY_MOVE_DAMAGE)。
pub fn きあいのタスキ_survive_ohko(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mon = c.defender.expect("きあいのタスキ: defender が無い");
    let m = b.mon(mon);
    let hp = m.hp as i32;
    if hp == m.max_hp() as i32 && v >= hp {
        _announce_and_consume_item(b, mon, true);
        return HR::cont(hp - 1);
    }
    HR::cont(v)
}

/// `きあいのハチマキ_survive_by_chance` (`:767`): [R] 致死ダメージ時のみ `random() < 0.1`。
pub fn きあいのハチマキ_survive_by_chance(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    let mon = c.defender.expect("きあいのハチマキ: defender が無い");
    let hp = b.mon(mon).hp as i32;
    if v >= hp && b.event_chance(crate::state::Event::ItemTrigger, mon, 0.1) {
        _announce_item_triggered(b, mon);
        return HR::cont(hp - 1);
    }
    HR::cont(v)
}

/// `きせきのタネ_modify_power_by_type` (`:777`)。
pub fn きせきのタネ_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Grass, 4915)
}

/// `きゅうこん_boost_spatk_on_water_hit` (`:781`)。
pub fn きゅうこん_boost_spatk_on_water_hit(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    _boost_stat_on_type_hit(b, c, v, Type::Water, &[(Stat::Spa, 1)])
}

/// `きれいなぬけがら_check_trapped` (`:786`)。
pub fn きれいなぬけがら_check_trapped(
    _b: &mut Battle,
    _c: &mut EventCtx,
    _v: bool,
) -> HR<bool> {
    HR::stop(false)
}

fn cure_confusion(b: &mut Battle, c: &EventCtx) {
    let mon = c.source.expect("キーのみ: source が無い");
    if b.mon(mon).has_volatile(Volatile::Confusion) {
        b.remove_volatile(mon, Volatile::Confusion, ReasonStr::Empty);
        _announce_and_consume_item(b, mon, true);
    }
}

/// `キーのみ_cure_confusion` (`:791`, ON_FORCE_BERRY_TRIGGER / ON_ITEM_ENABLED / ON_TURN_END)。
pub fn キーのみ_cure_confusion(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    cure_confusion(b, c);
    HR::cont(v)
}

/// `キーのみ_cure_confusion` (`:791`, ON_VOLATILE_START: value は見ない)。
pub fn キーのみ_cure_confusion__ON_VOLATILE_START(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    cure_confusion(b, c);
    HR::cont(v)
}

/// `ぎんのこな_modify_power_by_type` (`:801`)。
pub fn ぎんのこな_modify_power_by_type(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Bug, 4915)
}

/// `くちたけん_form_change` (`:805`)。
pub fn くちたけん_form_change(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _dedicated_item_form_change(b, c, Species::Zacian, Species::ZacianCrowned);
    HR::cont(v)
}

/// `くちたけん_prevent_item_change` (`:813`)。
pub fn くちたけん_prevent_item_change(b: &mut Battle, c: &mut EventCtx, v: bool) -> HR<bool> {
    _dedicated_item_prevent_item_change(b, c, v, "ザシアン")
}

/// `くちたけん_prevent_transfer_to_hero` (`:824`)。
pub fn くちたけん_prevent_transfer_to_hero(
    b: &mut Battle,
    c: &mut EventCtx,
    v: bool,
) -> HR<bool> {
    _dedicated_item_prevent_transfer_to_base_form(b, c, v, Species::Zacian)
}

/// `くちたたて_form_change` (`:832`)。
pub fn くちたたて_form_change(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _dedicated_item_form_change(b, c, Species::Zamazenta, Species::ZamazentaCrowned);
    HR::cont(v)
}

/// `くちたたて_prevent_item_change` (`:840`)。
pub fn くちたたて_prevent_item_change(b: &mut Battle, c: &mut EventCtx, v: bool) -> HR<bool> {
    _dedicated_item_prevent_item_change(b, c, v, "ザマゼンタ")
}

/// `くちたたて_prevent_transfer_to_hero` (`:851`)。
pub fn くちたたて_prevent_transfer_to_hero(
    b: &mut Battle,
    c: &mut EventCtx,
    v: bool,
) -> HR<bool> {
    _dedicated_item_prevent_transfer_to_base_form(b, c, v, Species::Zamazenta)
}

/// `くっつきバリ_damage_on_turn_end` (`:859`)。
pub fn くっつきバリ_damage_on_turn_end(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("くっつきバリ: source が無い");
    if b.modify_hp(mon, HpDelta::Ratio(-1.0 / 8.0), None, HpReason::None) != 0 {
        _announce_item_triggered(b, mon);
    }
    HR::cont(v)
}

/// `くっつきバリ_transfer_on_contact` (`:868`, ON_DAMAGE_HIT)。
pub fn くっつきバリ_transfer_on_contact(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let mon = c.defender.expect("くっつきバリ: defender が無い");
    if b.is_contact(c) && !b.mon(c.attacker).has_item(None, false) {
        _announce_item_triggered(b, mon);
        if b.remove_item(mon, Some(mon), true) {
            b.gain_item(c.attacker, Item::StickyBarb);
        }
    }
    HR::cont(v)
}

/// `クラボのみ_cure_paralysis` (`:886`)。
pub fn クラボのみ_cure_paralysis(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _cure_ailment_berry(b, c, &[Ailment::Paralysis]);
    HR::cont(v)
}

/// `クラボのみ_cure_paralysis_on_apply` (`:890`)。
pub fn クラボのみ_cure_paralysis_on_apply(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Ailment,
) -> HR<Ailment> {
    _cure_ailment_berry_on_apply(b, c, v, &[Ailment::Paralysis]);
    HR::cont(v)
}

/// `クリアチャーム_block_stat_drop` (`:895`, ON_BEFORE_MODIFY_STAT)。
pub fn クリアチャーム_block_stat_drop(
    b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    let mon = c.target.expect("クリアチャーム: target が無い");
    let mut blocked = v.clone();
    if c.source.is_some() && c.source != c.target {
        blocked.retain(|(_, x)| *x >= 0);
    }
    if blocked.len() != v.len() {
        _announce_item_triggered(b, mon);
    }
    HR::cont(blocked)
}

/// `くろいてっきゅう_halve_speed` (`:907`)。
pub fn くろいてっきゅう_halve_speed(_b: &mut Battle, _c: &mut EventCtx, v: i32) -> HR<i32> {
    HR::cont(apply_fixed_modifier(v as i64, 2048) as i32)
}

/// `くろいてっきゅう_negate_floating` (`:911`)。
pub fn くろいてっきゅう_negate_floating(
    _b: &mut Battle,
    _c: &mut EventCtx,
    _v: bool,
) -> HR<bool> {
    HR::stop(false)
}

/// `くろいヘドロ_heal_or_damage` (`:915`)。
pub fn くろいヘドロ_heal_or_damage(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("くろいヘドロ: source が無い");
    let r = if b.mon(mon).has_type(Type::Poison) {
        1.0 / 16.0
    } else {
        -1.0 / 8.0
    };
    if b.modify_hp(mon, HpDelta::Ratio(r), None, HpReason::None) != 0 {
        _announce_item_triggered(b, mon);
    }
    HR::cont(v)
}

/// `くろいメガネ_modify_power_by_type` (`:924`)。
pub fn くろいメガネ_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Dark, 4915)
}

/// `くろおび_modify_power_by_type` (`:928`)。
pub fn くろおび_modify_power_by_type(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Fighting, 4915)
}

/// `グラスシード_boost_defense` (`:932`)。
pub fn グラスシード_boost_defense(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _terrain_seed_boost(b, c, Terrain::GrassyTerrain, Stat::Def, Item::GrassySeed);
    HR::cont(v)
}

/// `グランドコート_resolve_field_count` (`:936`)。
pub fn グランドコート_resolve_field_count(
    _b: &mut Battle,
    _c: &mut EventCtx,
    v: (Field, i32),
) -> HR<(Field, i32)> {
    _resolve_field_count(
        v,
        &[
            Field::ElectricTerrain,
            Field::GrassyTerrain,
            Field::MistyTerrain,
            Field::PsychicTerrain,
        ],
        3,
    )
}

/// `こうかくレンズ_modify_accuracy` (`:940`)。
pub fn こうかくレンズ_modify_accuracy(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    HR::cont(v.map(|a| apply_fixed_modifier(a as i64, 4506) as i32))
}

/// `こうこうのしっぽ_back_tier` (`:950`)。
pub fn こうこうのしっぽ_back_tier(_b: &mut Battle, _c: &mut AttackCtx, v: i32) -> HR<i32> {
    HR::cont(v - 1)
}

/// `こうてつのプレート_modify_power_by_type` (`:955`)。
pub fn こうてつのプレート_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Steel, 4915)
}

/// `こころのしずく_modify_power` (`:959`)。
pub fn こころのしずく_modify_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _dedicated_item_modify_power(
        b,
        c,
        v,
        &[Species::Latios, Species::Latias],
        &[Type::Psychic, Type::Dragon],
    )
}

fn lock_move(b: &mut Battle, c: &AttackCtx) {
    let mon = c.attacker;
    if b.mon(mon).mem_turn.sleep_talk_active {
        return;
    }
    if !b.mon(mon).has_volatile(Volatile::ChoiceLock) {
        let init = VolatileInit {
            source: Some(mon),
            move_name: Some(c.mv.id),
            ..Default::default()
        };
        b.apply_volatile(mon, Volatile::ChoiceLock, init);
    }
}

/// `こだわり_lock_move` (`:964`, ON_MOVE_END)。
pub fn こだわり_lock_move(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    lock_move(b, c);
    HR::cont(v)
}

/// `こだわり_lock_move` (`:964`, ON_PP_CONSUMED)。
pub fn こだわり_lock_move__ON_PP_CONSUMED(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    lock_move(b, c);
    HR::cont(v)
}

/// `こだわりスカーフ_boost_speed` (`:996`)。
pub fn こだわりスカーフ_boost_speed(_b: &mut Battle, _c: &mut EventCtx, v: i32) -> HR<i32> {
    HR::cont(apply_fixed_modifier(v as i64, 6144) as i32)
}

/// `こだわりハチマキ_boost_physical` (`:1002`)。
pub fn こだわりハチマキ_boost_physical(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if c.mv.category == MoveCategory::Physical && c.mv.id != Move::ConfusionSelfHit {
        return HR::cont(apply_fixed_modifier(v as i64, 6144) as i32);
    }
    HR::cont(v)
}

/// `こだわりメガネ_boost_special` (`:1013`)。
pub fn こだわりメガネ_boost_special(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if c.mv.category == MoveCategory::Special {
        return HR::cont(apply_fixed_modifier(v as i64, 6144) as i32);
    }
    HR::cont(v)
}

/// `こぶしのプレート_modify_power_by_type` (`:1020`)。
pub fn こぶしのプレート_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Fighting, 4915)
}

/// `こわもてプレート_modify_power_by_type` (`:1024`)。
pub fn こわもてプレート_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Dark, 4915)
}

/// `こんごうだま_modify_power` (`:1028`)。
pub fn こんごうだま_modify_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _dedicated_item_modify_power(
        b,
        c,
        v,
        &[Species::Dialga, Species::DialgaOrigin],
        &[Type::Dragon, Type::Steel],
    )
}

/// `ゴツゴツメット_chip_contact_attacker` (`:1033`, ON_DAMAGE_HIT): 接触した攻撃者に 1/6。
pub fn ゴツゴツメット_chip_contact_attacker(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let mon = c.defender.expect("ゴツゴツメット: defender が無い");
    if _apply_contact_item_chip(b, c, 1.0 / 6.0) {
        _announce_item_triggered(b, mon);
    }
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    fn holder(sp: Species, it: Item, mv: Move) -> crate::state::PokemonBuild {
        let mut p = mon(sp, mv);
        p.item = it;
        p
    }

    #[test]
    fn focus_sash_survives_from_full() {
        let mut b = battle_with(
            mon(Species::Pikachu, Move::Tackle),
            holder(Species::Magikarp, Item::FocusSash, Move::Tackle),
        );
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        let hp = b.mon(foe_of(&b, 0)).hp as i32;
        assert_eq!(
            super::きあいのタスキ_survive_ohko(&mut b, &mut c, 999).value,
            hp - 1
        );
        assert_eq!(b.mon(foe_of(&b, 0)).item.name(), Item::None);
    }

    #[test]
    fn choice_items_and_lock() {
        let mut b = battle_with(
            holder(Species::Pikachu, Item::ChoiceBand, Move::Tackle),
            mon(Species::Magikarp, Move::Tackle),
        );
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            super::こだわりハチマキ_boost_physical(&mut b, &mut c, 4096).value,
            6144
        );
        assert_eq!(
            super::こだわりメガネ_boost_special(&mut b, &mut c, 4096).value,
            4096
        );
        super::こだわり_lock_move(&mut b, &mut c, ());
        let v = b
            .mon(c.attacker)
            .get_volatile(Volatile::ChoiceLock)
            .unwrap();
        assert_eq!(v.move_name, Some(Move::Tackle));

        // 別のこだわり系に替わると残り、こだわり系でなくなると解ける
        let me = c.attacker;
        b.change_item(me, Item::ChoiceScarf, false);
        assert!(b.mon(me).has_volatile(Volatile::ChoiceLock));
        b.change_item(me, Item::None, false);
        assert!(!b.mon(me).has_volatile(Volatile::ChoiceLock));
    }

    #[test]
    fn flame_orb_burns_holder() {
        let mut b = battle_with(
            holder(Species::Pikachu, Item::FlameOrb, Move::Tackle),
            mon(Species::Magikarp, Move::Tackle),
        );
        let me = active(&b, 0);
        super::かえんだま_apply_burn(&mut b, &mut EventCtx::source(me), ());
        assert_eq!(b.mon(me).ailment.id, Ailment::Burn);
        assert!(b.mon(me).item.revealed);
    }

    #[test]
    fn rocky_helmet_chips_contact() {
        let mut b = battle_with(
            mon(Species::Pikachu, Move::Tackle),
            holder(Species::Magikarp, Item::RockyHelmet, Move::Tackle),
        );
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        let max = b.mon(c.attacker).max_hp() as i32;
        super::ゴツゴツメット_chip_contact_attacker(&mut b, &mut c, PyVal::Int(5));
        assert_eq!(b.mon(c.attacker).hp as i32, max - max / 6);
    }

    #[test]
    fn lum_style_cure_on_apply() {
        let mut b = battle_with(
            mon(Species::Pikachu, Move::Tackle),
            holder(Species::Magikarp, Item::CheriBerry, Move::Tackle),
        );
        let foe = foe_of(&b, 0);
        b.set_ailment(foe, Ailment::Paralysis, None, None, true);
        assert_eq!(b.mon(foe).ailment.id, Ailment::None);
        assert_eq!(b.mon(foe).item.name(), Item::None);
    }
}
