//! `handlers/move_attack.py`: 先頭が「a」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

/// `アイアンテール_lower_defender_def` (`handlers/move_attack.py:67`, ON_DAMAGE_HIT): 30% で相手のぼうぎょ -1。
pub fn アイアンテール_lower_defender_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Def, -1)], 0.3)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    #[test]
    fn iron_tail_lowers_def_and_keeps_damage_value() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        b.test.secondary_chance = Some(1.0);
        let mut c = attack_ctx(&b, 0, Move::IronTail);
        let r = super::アイアンテール_lower_defender_def(&mut b, &mut c, PyVal::Int(40));
        assert_eq!(r.value, PyVal::Int(40));
        assert_eq!(b.mon(foe_of(&b, 0)).boosts[Stat::Def as usize], -1);
    }
}
