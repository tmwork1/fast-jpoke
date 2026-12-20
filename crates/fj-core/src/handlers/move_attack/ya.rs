//! `handlers/move_attack.py`: 先頭が「ya」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

/// `ゆめくい_drain` (`handlers/move_attack.py:3775`, ON_HIT): 与ダメの 0.5 を回復。
pub fn ゆめくい_drain(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    super::common::drain_on_hit(b, c, v, 0.5)
}

/// `ようかいえき_lower_defender_spd` (`handlers/move_attack.py:3781`, ON_DAMAGE_HIT): 0.1 で defender の spd-1。
pub fn ようかいえき_lower_defender_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spd, -1)], 0.1)
}

/// `やきつくす_burn_item` (`handlers/move_attack.py:3736`, ON_MODIFY_MOVE_DAMAGE): きのみ・ノーマルジュエルを焼く。
pub fn やきつくす_burn_item(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if c.substitute_damage > 0 {
        return HR::cont(v);
    }
    let def = c.defender.unwrap();
    let it = &b.mon(def).item;
    if it.is_berry() || it.name() == Item::NormalGem {
        b.remove_item(def, Some(c.attacker), false);
    }
    HR::cont(v)
}

/// `やけっぱち_calc_power` (`handlers/move_attack.py:3755`, ON_MODIFY_BASE_POWER)。
pub fn やけっぱち_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if b.mon(c.attacker).mem_switch.failed_or_immobile {
        return HR::cont(v.map(|x| x * 2));
    }
    HR::cont(v)
}

/// `ゆきなだれ_calc_power` (`handlers/move_attack.py:3764`, ON_MODIFY_BASE_POWER): そのターン被弾していれば 2 倍。
pub fn ゆきなだれ_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    let a = c.attacker;
    if last_damage_received(b, a, MoveCategory::Physical) > 0
        || last_damage_received(b, a, MoveCategory::Special) > 0
    {
        return HR::cont(v.map(|x| x * 2));
    }
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    #[test]
    fn temper_flare_and_avalanche_double() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::TemperFlare);
        assert_eq!(
            super::やけっぱち_calc_power(&mut b, &mut c, Some(75)).value,
            Some(75)
        );
        b.mon_mut(c.attacker).mem_switch.failed_or_immobile = true;
        assert_eq!(
            super::やけっぱち_calc_power(&mut b, &mut c, Some(75)).value,
            Some(150)
        );
        assert_eq!(
            super::ゆきなだれ_calc_power(&mut b, &mut c, Some(60)).value,
            Some(60)
        );
        b.mon_mut(c.attacker).mem_turn.last_damage_taken = (1, Some(MoveCategory::Physical));
        assert_eq!(
            super::ゆきなだれ_calc_power(&mut b, &mut c, Some(60)).value,
            Some(120)
        );
    }
}
