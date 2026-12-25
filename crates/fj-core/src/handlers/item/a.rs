//! `handlers/item.py`: 先頭が「a」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;
use fj_data::Nature;

use super::common::*;

/// `あおぞらプレート_modify_power_by_type` (`handlers/item.py:437`)。
pub fn あおぞらプレート_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Flying, 4915)
}

/// `あかいいと_infatuate_foe` (`:441`, ON_VOLATILE_START): 持ち主がメロメロになったら相手にも付与。
pub fn あかいいと_infatuate_foe(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    if v != Volatile::Attract {
        return HR::cont(v);
    }
    let src = c.source.expect("あかいいと: source が無い");
    let foe = b.foe(src);
    let init = VolatileInit {
        source: Some(src),
        ..Default::default()
    };
    b.apply_volatile(foe, Volatile::Attract, init);
    HR::cont(v)
}

/// `アッキのみ_boost_defense_on_physical_hit` (`:450`)。
pub fn アッキのみ_boost_defense_on_physical_hit(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    _boost_on_attack_category(b, c, v, MoveCategory::Physical, Stat::Def, 1)
}

/// `あついいわ_resolve_field_count` (`:455`)。
pub fn あついいわ_resolve_field_count(
    _b: &mut Battle,
    _c: &mut EventCtx,
    v: (Field, i32),
) -> HR<(Field, i32)> {
    _resolve_field_count(v, &[Field::Sun], 3)
}

/// `あつぞこブーツ_check_hazard_immune` (`:459`)。
pub fn あつぞこブーツ_check_hazard_immune(
    _b: &mut Battle,
    _c: &mut EventCtx,
    _v: bool,
) -> HR<bool> {
    HR::stop(true)
}

/// `イアのみ_heal_on_quarter_hp` (`:464`)。
pub fn イアのみ_heal_on_quarter_hp(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    use Nature::*;
    _heal_berry(
        b,
        c,
        v,
        4,
        BerryHeal::Ratio(1.0 / 3.0),
        &[Lonely, Mild, Gentle, Hasty],
    )
}

/// `いかさまダイス_modify_hit_check_each_time` (`:475`)。
pub fn いかさまダイス_modify_hit_check_each_time(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    _v: bool,
) -> HR<bool> {
    HR::cont(false)
}

/// `いかさまダイス_modify_hit_count` (`:480`): 2-5 回技を [R] 4 or 5 回に。
pub fn いかさまダイス_modify_hit_count(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    let (mn, mx) =
        c.mv.id
            .data()
            .multi_hit
            .map(|m| (m.min, m.max))
            .unwrap_or((1, 1));
    if (mn, mx) == (2, 5) {
        return HR::cont(
            if b.event_chance(crate::state::Event::HitCount, c.attacker, 0.5) {
                4
            } else {
                5
            },
        );
    }
    HR::cont(v)
}

/// `いかずちプレート_modify_power_by_type` (`:488`)。
pub fn いかずちプレート_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Electric, 4915)
}

/// `イトケのみ_modify_super_effective_damage` (`:492`)。
pub fn イトケのみ_modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_super_effective_damage(b, c, v, Type::Water, 0.5, true)
}

/// `いのちのたま_boost_atk` (`:496`)。
pub fn いのちのたま_boost_atk(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if c.mv.is_attack() {
        return HR::cont(apply_fixed_modifier(v as i64, 5324) as i32);
    }
    HR::cont(v)
}

/// `いのちのたま_recoil` (`:503`, ON_HIT): 最終ヒット後に 1/10 反動 (ちからずく対象技では無し)。
pub fn いのちのたま_recoil(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let att = c.attacker;
    if b.mon(att).has_item(Some(Item::LifeOrb), false)
        && c.mv.is_attack()
        && c.hit_index == c.hit_count
        && !is_sheer_force_blocked(b, c)
    {
        b.modify_hp(att, HpDelta::Ratio(-1.0 / 10.0), Some(att), HpReason::None);
        add_hits_taken(b, att);
        _announce_item_triggered(b, att);
    }
    HR::cont(v)
}

/// `イバンのみ_boost_priority` (`:531`, ON_CALC_BACK_TIER)。
pub fn イバンのみ_boost_priority(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mon = c.attacker;
    if b.mon(mon).ability.name() == Ability::MyceliumMight && !c.mv.is_attack() {
        return HR::cont(v);
    }
    if b.mon(mon).item.count == 1 && !b.is_nervous(mon) {
        b.consume_item(mon, true);
        return HR::cont(v + 1);
    }
    HR::cont(v)
}

/// HP が 1/4 (くいしんぼう 1/2) を下回った瞬間にフラグ (`item.count = 1`) を立てる (イバン・ミクル共通)。
pub(super) fn set_quarter_hp_flag(b: &mut Battle, c: &mut EventCtx, v: i32) {
    let mon = c.target.expect("quarter hp flag: target が無い");
    if c.hp_reason == HpReason::SelfAttack {
        return;
    }
    let den = _gluttony_denominator(b, mon, 4);
    let m = b.mon(mon);
    let max = m.max_hp() as i32;
    let after = m.hp as i32;
    let before = after + v;
    if before * den > max && after * den <= max {
        b.mon_mut(mon).item.count = 1;
        _announce_item_triggered(b, mon);
    }
}

/// `イバンのみ_set_priority_flag` (`:550`, ON_HP_CHANGED)。
pub fn イバンのみ_set_priority_flag(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    set_quarter_hp_flag(b, c, v);
    HR::cont(v)
}

/// `ウイのみ_heal_on_quarter_hp` (`:569`)。
pub fn ウイのみ_heal_on_quarter_hp(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    use Nature::*;
    _heal_berry(
        b,
        c,
        v,
        4,
        BerryHeal::Ratio(1.0 / 3.0),
        &[Adamant, Impish, Jolly, Careful],
    )
}

/// `ウタンのみ_modify_super_effective_damage` (`:580`)。
pub fn ウタンのみ_modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_super_effective_damage(b, c, v, Type::Psychic, 0.5, true)
}

/// `エレキシード_boost_defense` (`:584`)。
pub fn エレキシード_boost_defense(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _terrain_seed_boost(
        b,
        c,
        Terrain::ElectricTerrain,
        Stat::Def,
        Item::ElectricSeed,
    );
    HR::cont(v)
}

/// `おおきなねっこ_boost_drain` (`:618`, ON_CALC_DRAIN): ×5324/4096 (五捨五超入)。
pub fn おおきなねっこ_boost_drain(_b: &mut Battle, _c: &mut EventCtx, v: i32) -> HR<i32> {
    HR::cont(round_half_down(v as f64 * 5324.0 / 4096.0) as i32)
}

/// `オッカのみ_modify_super_effective_damage` (`:623`)。
pub fn オッカのみ_modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_super_effective_damage(b, c, v, Type::Fire, 0.5, true)
}

/// `オボンのみ_heal_on_half_hp` (`:627`)。
pub fn オボンのみ_heal_on_half_hp(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    _heal_berry(b, c, v, 2, BerryHeal::Ratio(1.0 / 4.0), &[])
}

/// `オレンのみ_heal_on_half_hp` (`:631`)。
pub fn オレンのみ_heal_on_half_hp(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    _heal_berry(b, c, v, 2, BerryHeal::Value(10), &[])
}

/// `おんみつマント_negate_secondary` (`:635`, ON_MODIFY_SECONDARY_CHANCE)。
pub fn おんみつマント_negate_secondary(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: f64,
) -> HR<f64> {
    if c.secondary_effect_target != AtkRole::Defender {
        return HR::cont(v);
    }
    if c.mv.category == MoveCategory::Status {
        return HR::cont(v);
    }
    HR::stop(0.0)
}

/// `オーガポンのめん_boost_atk` (`:657`, ON_CALC_ATK_MODIFIER)。
pub fn オーガポンのめん_boost_atk(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if c.mv.is_attack() {
        return HR::cont(apply_fixed_modifier(v as i64, 4915) as i32);
    }
    HR::cont(v)
}

/// `オーガポンのめん_prevent_item_change` (`:664`)。
pub fn オーガポンのめん_prevent_item_change(
    b: &mut Battle,
    c: &mut EventCtx,
    v: bool,
) -> HR<bool> {
    _dedicated_item_prevent_item_change(b, c, v, "オーガポン")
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
    fn sitrus_heals_at_half_and_is_consumed() {
        let mut b = battle_with(
            holder(Species::Snorlax, Item::SitrusBerry, Move::Tackle),
            mon(Species::Magikarp, Move::Tackle),
        );
        let me = active(&b, 0);
        let max = b.mon(me).max_hp() as i32;
        b.modify_hp(me, HpDelta::Value(-(max / 2 + 1)), None, HpReason::None);
        assert_eq!(b.mon(me).hp as i32, max - (max / 2 + 1) + max / 4);
        assert_eq!(b.mon(me).item.name(), Item::None);
    }

    #[test]
    fn life_orb_boosts_and_recoils() {
        let mut b = battle_with(
            holder(Species::Pikachu, Item::LifeOrb, Move::Tackle),
            mon(Species::Magikarp, Move::Tackle),
        );
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            super::いのちのたま_boost_atk(&mut b, &mut c, 4096).value,
            5324
        );
        let max = b.mon(c.attacker).max_hp() as i32;
        super::いのちのたま_recoil(&mut b, &mut c, PyVal::Int(10));
        assert_eq!(b.mon(c.attacker).hp as i32, max - max / 10);
    }

    #[test]
    fn heat_rock_extends_sun() {
        let mut b = battle_with(
            holder(Species::Pikachu, Item::HeatRock, Move::Tackle),
            mon(Species::Magikarp, Move::Tackle),
        );
        let me = active(&b, 0);
        b.apply_weather(Weather::Sun, 5, Some(me));
        assert_eq!(b.field_count(Field::Sun, None), 8);
    }

    #[test]
    fn covert_cloak_zeroes_foe_secondary() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Flamethrower);
        assert_eq!(
            super::おんみつマント_negate_secondary(&mut b, &mut c, 0.1),
            HR::stop(0.0)
        );
        c.secondary_effect_target = AtkRole::Attacker;
        assert_eq!(
            super::おんみつマント_negate_secondary(&mut b, &mut c, 0.1),
            HR::cont(0.1)
        );
    }
}
