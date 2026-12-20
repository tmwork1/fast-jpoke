//! `handlers/ability.py`: 先頭が「wa」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

use super::common::_announce_ability_triggered;

/// `わざわいのうつわ_reduce_C` (`handlers/ability.py:4860`)。
pub fn わざわいのうつわ_reduce_C(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if Some(c.attacker) != c.defender
        && c.mv.category == MoveCategory::Special
        && b.mon(c.attacker).ability.name() != Ability::VesselOfRuin
    {
        v = apply_fixed_modifier(v as i64, 3072) as i32;
    }
    HR::cont(v)
}

/// `わざわいのおふだ_reduce_A` (`:4891`)。
pub fn わざわいのおふだ_reduce_A(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if Some(c.attacker) != c.defender && b.mon(c.attacker).ability.name() != Ability::TabletsOfRuin
    {
        v = apply_fixed_modifier(v as i64, 3072) as i32;
    }
    HR::cont(v)
}

/// `わざわいのたま_reduce_D` (`:4903`)。
pub fn わざわいのたま_reduce_D(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if Some(c.attacker) != c.defender
        && !b.deals_physical_damage(c.attacker, &c.mv)
        && b.mon(c.defender.expect("defender が無い")).ability.name() != Ability::BeadsOfRuin
    {
        v = apply_fixed_modifier(v as i64, 3072) as i32;
    }
    HR::cont(v)
}

/// `わざわいのつるぎ_reduce_B` (`:4921`)。
pub fn わざわいのつるぎ_reduce_B(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if Some(c.attacker) != c.defender
        && b.mon(c.defender.expect("defender が無い")).ability.name() != Ability::SwordOfRuin
    {
        v = apply_fixed_modifier(v as i64, 3072) as i32;
    }
    HR::cont(v)
}

/// `わたげ_lower_spd_on_hit` (`:4933`)。
pub fn わたげ_lower_spd_on_hit(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.defender.expect("defender が無い");
    let attacker = c.attacker;
    if b.mon(attacker).has_volatile(Volatile::Substitute) {
        return HR::cont(v);
    }
    if !b
        .modify_stats(attacker, &[(Stat::Spe, -1)], Some(mon), StatReason::None)
        .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `わるいてぐせ_steal_item` (`:4948`)。
pub fn わるいてぐせ_steal_item(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let def = c.defender.expect("defender が無い");
    if b.is_contact(c)
        && !b.mon(def).fainted()
        && (b.mon(c.attacker).fainted() || b.is_active(c.attacker))
    {
        let ignore = b.mon(c.attacker).fainted();
        b.take_item(c.attacker, ignore);
    }
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    #[test]
    fn ruin_abilities_skip_holder() {
        let mut p = mon(Species::ChienPao, Move::Tackle);
        p.ability = Ability::SwordOfRuin;
        let mut b = battle_with(p, mon(Species::Magikarp, Move::Tackle));
        // 相手 (つるぎ非所持) の防御は 0.75 倍、所持者自身の防御は補正なし。
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            super::わざわいのつるぎ_reduce_B(&mut b, &mut c, 4096).value,
            3072
        );
        let mut d = attack_ctx(&b, 1, Move::Tackle);
        assert_eq!(
            super::わざわいのつるぎ_reduce_B(&mut b, &mut d, 4096).value,
            4096
        );
    }

    #[test]
    fn cotton_down_lowers_attacker_speed() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        super::わたげ_lower_spd_on_hit(&mut b, &mut c, PyVal::Int(10));
        assert_eq!(b.mon(active(&b, 0)).boosts[Stat::Spe.idx()], -1);
    }
}
