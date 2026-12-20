//! `handlers/ability.py`: 先頭が「a」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

use super::common::_announce_ability_triggered;

/// `いかく_lower_foe_atk` (`handlers/ability.py:596`, ON_SWITCH_IN / ON_ABILITY_ENABLED):
/// 特性表示 → みがわりの相手には無効 → 相手のこうげき -1 (reason="いかく")。
pub fn いかく_lower_foe_atk(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let source = c.source.expect("いかく: source が無い");
    let target = b.foe(source);
    _announce_ability_triggered(b, source);
    if b.mon(target).has_volatile(Volatile::Substitute) {
        return HR::cont(v);
    }
    b.modify_stats(
        target,
        &[(Stat::Atk, -1)],
        Some(source),
        StatReason::Intimidate,
    );
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    fn with_ability(sp: Species, a: Ability) -> crate::state::PokemonBuild {
        let mut p = mon(sp, Move::Tackle);
        p.ability = a;
        p
    }

    /// jpoke tests/abilities: 登場時に相手の攻撃 -1 + 特性表示。
    #[test]
    fn intimidate_on_switch_in() {
        let b = battle_with(
            with_ability(Species::Gyarados, Ability::Intimidate),
            mon(Species::Pikachu, Move::Tackle),
        );
        assert_eq!(b.mon(foe_of(&b, 0)).boosts[Stat::Atk as usize], -1);
        assert!(b.mon(active(&b, 0)).ability.revealed);
        assert!(log_codes(&b).contains(&LogCode::AbilityTriggered));
        assert!(!b.unsupported);
    }

    #[test]
    fn intimidate_blocked_by_substitute() {
        let mut b = battle_with(
            with_ability(Species::Gyarados, Ability::Intimidate),
            mon(Species::Pikachu, Move::Tackle),
        );
        let foe = foe_of(&b, 0);
        b.mon_mut(foe).boosts = [0; 8];
        b.apply_volatile(
            foe,
            Volatile::Substitute,
            VolatileInit {
                hp: 10,
                ..Default::default()
            },
        );
        let mut c = EventCtx::source(active(&b, 0));
        super::いかく_lower_foe_atk(&mut b, &mut c, ());
        assert_eq!(b.mon(foe).boosts[Stat::Atk as usize], 0);
    }
}
