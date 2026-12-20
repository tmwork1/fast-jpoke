//! `handlers/move_attack.py`: 先頭が「ka」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

/// `かえんほうしゃ_apply_burn_to_defender` (`handlers/move_attack.py:636`, ON_DAMAGE_HIT): 10% やけど。
pub fn かえんほうしゃ_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.1)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    #[test]
    fn flamethrower_burns_when_chance_forced() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        b.test.secondary_chance = Some(1.0);
        let mut c = attack_ctx(&b, 0, Move::Flamethrower);
        let r = super::かえんほうしゃ_apply_burn_to_defender(&mut b, &mut c, PyVal::Int(30));
        assert_eq!(r.value, PyVal::Bool(true));
        assert_eq!(b.mon(foe_of(&b, 0)).ailment.id, Ailment::Burn);
        b.test.secondary_chance = Some(0.0);
        let r = super::かえんほうしゃ_apply_burn_to_defender(&mut b, &mut c, PyVal::Int(30));
        assert_eq!(r.value, PyVal::Int(30));
    }
}
