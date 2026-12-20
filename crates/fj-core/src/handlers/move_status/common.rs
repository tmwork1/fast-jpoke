//! `handlers/move_status.py`: 英字始まりの共通ハンドラと、行をまたぐ共通ヘルパ (指揮者所有, docs/PHASE3.md)。

use crate::handlers::prelude::*;

/// `_blocked_by_ougon_no_karada` / `_blocked_by_bouon` の共通部: 有効な特性 `ability` なら
/// `revealed = True` + ABILITY_TRIGGERED (`ability.name`) を出して真。
fn blocked_by_ability(b: &mut Battle, mon: MonRef, ability: Ability) -> bool {
    let m = b.mon_mut(mon);
    if !(m.ability.enabled() && m.ability.name() == ability) {
        return false;
    }
    m.ability.revealed = true;
    let payload = Payload::Ability {
        ability,
        message: ReasonStr::Empty,
        reason: ReasonStr::Empty,
    };
    b.log(LogSrc::Mon(mon), LogCode::AbilityTriggered, payload);
    true
}

/// `_blocked_by_ougon_no_karada` (`handlers/move_status.py:101`): 全体対象の変化技で使用者以外への効果を防ぐ。
/// 呼び出し側で使用者自身を除外すること。
pub fn _blocked_by_ougon_no_karada(b: &mut Battle, mon: MonRef) -> bool {
    blocked_by_ability(b, mon, Ability::GoodAsGold)
}

/// `_blocked_by_bouon` (`:122`): 全体対象の音技で使用者以外への効果を防ぐ。
pub fn _blocked_by_bouon(b: &mut Battle, mon: MonRef) -> bool {
    blocked_by_ability(b, mon, Ability::Soundproof)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;
    use crate::state::PokemonBuild;

    #[test]
    fn soundproof_blocks_and_reveals() {
        let mut p = PokemonBuild::new(Species::Magikarp);
        p.ability = Ability::Soundproof;
        let mut b = battle_with(PokemonBuild::new(Species::Pikachu), p);
        let me = active(&b, 0);
        assert!(!_blocked_by_bouon(&mut b, me));
        let t = active(&b, 1);
        assert!(!_blocked_by_ougon_no_karada(&mut b, t));
        assert!(_blocked_by_bouon(&mut b, t));
        assert!(b.mon(t).ability.revealed);
        assert_eq!(log_codes(&b).last(), Some(&LogCode::AbilityTriggered));
    }
}
