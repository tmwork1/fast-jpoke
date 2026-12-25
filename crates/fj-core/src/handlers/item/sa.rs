//! `handlers/item.py`: 先頭が「sa」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

use super::common::*;

/// `サイコシード_boost_spdef` (`handlers/item.py:1041`)。
pub fn サイコシード_boost_spdef(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _terrain_seed_boost(b, c, Terrain::PsychicTerrain, Stat::Spd, Item::PsychicSeed);
    HR::cont(v)
}

/// `さらさらいわ_resolve_field_count` (`:1045`)。
pub fn さらさらいわ_resolve_field_count(
    _b: &mut Battle,
    _c: &mut EventCtx,
    v: (Field, i32),
) -> HR<(Field, i32)> {
    _resolve_field_count(v, &[Field::Sandstorm], 3)
}

/// `サンのみ_apply_focus_energy` (`:1049`, ON_HP_CHANGED)。
pub fn サンのみ_apply_focus_energy(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    let mon = c.target.expect("サンのみ: target が無い");
    let den = _gluttony_denominator(b, mon, 4);
    let m = b.mon(mon);
    let max = m.max_hp() as i32;
    if m.hp as i32 * den <= max || v >= max {
        let init = VolatileInit {
            count: Some(2),
            ..Default::default()
        };
        if b.apply_volatile(mon, Volatile::CritUp, init) {
            _announce_and_consume_item(b, mon, true);
        }
    }
    HR::cont(v)
}

/// `しずくプレート_modify_power_by_type` (`:1064`)。
pub fn しずくプレート_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Water, 4915)
}

/// `しめったいわ_resolve_field_count` (`:1068`)。
pub fn しめったいわ_resolve_field_count(
    _b: &mut Battle,
    _c: &mut EventCtx,
    v: (Field, i32),
) -> HR<(Field, i32)> {
    _resolve_field_count(v, &[Field::Rain], 3)
}

/// `しめつけバンド_boost_bind_damage` (`:1072`, ON_MODIFY_BIND_DAMAGE)。
pub fn しめつけバンド_boost_bind_damage(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    _v: f64,
) -> HR<f64> {
    HR::cont(1.0 / 6.0)
}

/// `シュカのみ_modify_super_effective_damage` (`:1077`)。
pub fn シュカのみ_modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_super_effective_damage(b, c, v, Type::Ground, 0.5, true)
}

/// `しらたま_modify_power` (`:1081`)。
pub fn しらたま_modify_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _dedicated_item_modify_power(
        b,
        c,
        v,
        &[Species::Palkia, Species::PalkiaOrigin],
        &[Type::Dragon, Type::Water],
    )
}

/// `シルクのスカーフ_modify_power_by_type` (`:1086`)。
pub fn シルクのスカーフ_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Normal, 4915)
}

/// `しろいハーブ_cancel_stat_drop` (`:1090`, ON_MODIFY_STAT): 今回の低下でマイナスになったら全マイナスを 0 に。
pub fn しろいハーブ_cancel_stat_drop(
    b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    let mon = c.target.expect("しろいハーブ: target が無い");
    let m = b.mon(mon);
    let triggered = v.iter().any(|&(s, x)| x < 0 && m.boosts[s.idx()] < 0);
    if triggered && _reset_negative_ranks(b, mon, "しろいハーブ") {
        _announce_and_consume_item(b, mon, true);
    }
    HR::cont(v)
}

/// `しろいハーブ_reset_if_already_lowered` (`:1105`, ON_ITEM_GAINED / ON_SWITCH_IN)。
pub fn しろいハーブ_reset_if_already_lowered(
    b: &mut Battle,
    c: &mut EventCtx,
    v: (),
) -> HR<()> {
    let mon = c.source.expect("しろいハーブ: source が無い");
    if _reset_negative_ranks(b, mon, "しろいハーブ") {
        _announce_and_consume_item(b, mon, true);
    }
    HR::cont(v)
}

/// `しんかのきせき_boost_defenses` (`:1118`, ON_CALC_DEF_MODIFIER): 未進化 (メルタン除く) ×1.5。
pub fn しんかのきせき_boost_defenses(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let sp = b
        .mon(c.defender.expect("しんかのきせき: defender が無い"))
        .name();
    if has_evolution(sp) && sp != Species::Meltan {
        return HR::cont(apply_fixed_modifier(v as i64, 6144) as i32);
    }
    HR::cont(v)
}

/// `しんぴのしずく_modify_power_by_type` (`:1131`)。
pub fn しんぴのしずく_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Water, 4915)
}

/// `じしゃく_modify_power_by_type` (`:1135`)。
pub fn じしゃく_modify_power_by_type(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Electric, 4915)
}

/// `じゃくてんほけん_boost_on_super_effective` (`:1139`, ON_DAMAGE_HIT)。
pub fn じゃくてんほけん_boost_on_super_effective(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let mon = c.defender.expect("じゃくてんほけん: defender が無い");
    if c.mv.has_flag(MoveFlag::FixedDamage) {
        return HR::cont(v);
    }
    if b.is_super_effective(c)
        && !b
            .modify_stats(
                mon,
                &[(Stat::Atk, 2), (Stat::Spa, 2)],
                None,
                StatReason::None,
            )
            .is_empty()
    {
        _announce_and_consume_item(b, mon, true);
    }
    HR::cont(v)
}

/// `ジャポのみ_retaliate_physical` (`:1155`)。
pub fn ジャポのみ_retaliate_physical(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    _retaliate_on_category(b, c, v, MoveCategory::Physical)
}

/// `じゅうでんち_boost_atk_on_electric_hit` (`:1160`)。
pub fn じゅうでんち_boost_atk_on_electric_hit(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    _boost_stat_on_type_hit(b, c, v, Type::Electric, &[(Stat::Atk, 1)])
}

/// `スターのみ_random_boost` (`:1165`, ON_HP_CHANGED): [R] ランク最大でない能力から `choice`。
pub fn スターのみ_random_boost(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    let mon = c.target.expect("スターのみ: target が無い");
    let max = b.mon(mon).max_hp() as i32;
    let forced = v >= max;
    let den = _gluttony_denominator(b, mon, 4);
    if !forced {
        if c.hp_reason == HpReason::SelfAttack {
            return HR::cont(v);
        }
        if b.mon(mon).hp as i32 * den > max {
            return HR::cont(v);
        }
    }
    let m = b.mon(mon);
    let cands: arrayvec::ArrayVec<Stat, 5> =
        [Stat::Atk, Stat::Def, Stat::Spa, Stat::Spd, Stat::Spe]
            .into_iter()
            .filter(|s| m.boosts[s.idx()] < 6)
            .collect();
    if !cands.is_empty() {
        let stat = cands[b.event_pick(crate::state::Event::Pick, mon, cands.len())];
        if !b
            .modify_stats(mon, &[(stat, 2)], None, StatReason::None)
            .is_empty()
        {
            _announce_and_consume_item(b, mon, true);
        }
    }
    HR::cont(v)
}

/// `するどいくちばし_modify_power_by_type` (`:1191`)。
pub fn するどいくちばし_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Flying, 4915)
}

/// `するどいツメ_boost_critical_rank` (`:1195`)。
pub fn するどいツメ_boost_critical_rank(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    HR::cont(v + 1)
}

/// `ズアのみ_boost_spdef` (`:1200`)。
pub fn ズアのみ_boost_spdef(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    _boost_on_quarter_hp(b, c, v, Stat::Spd, 1)
}

/// `せいれいプレート_modify_power_by_type` (`:1205`)。
pub fn せいれいプレート_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Fairy, 4915)
}

/// `せんせいのツメ_priority_boost` (`:1209`, ON_CALC_BACK_TIER): [R] `random() < 0.2`。
pub fn せんせいのツメ_priority_boost(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if b.mon(c.attacker).ability.name() == Ability::MyceliumMight && !c.mv.is_attack() {
        return HR::cont(v);
    }
    if b.event_chance(crate::state::Event::QuickAction, c.attacker, 0.2) {
        return HR::cont(v + 1);
    }
    HR::cont(v)
}

/// `ソクノのみ_modify_super_effective_damage` (`:1224`)。
pub fn ソクノのみ_modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_super_effective_damage(b, c, v, Type::Electric, 0.5, true)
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
    fn white_herb_restores_drop() {
        let mut b = battle_with(
            mon(Species::Pikachu, Move::Tackle),
            holder(Species::Magikarp, Item::WhiteHerb, Move::Tackle),
        );
        let me = active(&b, 0);
        let foe = foe_of(&b, 0);
        b.modify_stats(foe, &[(Stat::Atk, -1)], Some(me), StatReason::None);
        assert_eq!(b.mon(foe).boosts[Stat::Atk.idx()], 0);
        assert_eq!(b.mon(foe).item.name(), Item::None);
    }

    #[test]
    fn weakness_policy_on_super_effective() {
        let mut b = battle_with(
            mon(Species::Pikachu, Move::Thunderbolt),
            holder(Species::Gyarados, Item::WeaknessPolicy, Move::Tackle),
        );
        let mut c = attack_ctx(&b, 0, Move::Thunderbolt);
        super::じゃくてんほけん_boost_on_super_effective(&mut b, &mut c, PyVal::Int(10));
        let foe = foe_of(&b, 0);
        assert_eq!(b.mon(foe).boosts[Stat::Atk.idx()], 2);
        assert_eq!(b.mon(foe).boosts[Stat::Spa.idx()], 2);
    }

    #[test]
    fn eviolite_only_unevolved() {
        let mut b = battle1(Species::Pikachu, Species::Pichu);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            super::しんかのきせき_boost_defenses(&mut b, &mut c, 4096).value,
            6144
        );
        let mut b = battle1(Species::Pichu, Species::Raichu);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            super::しんかのきせき_boost_defenses(&mut b, &mut c, 4096).value,
            4096
        );
    }
}
