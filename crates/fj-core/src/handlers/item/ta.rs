//! `handlers/item.py`: 先頭が「ta」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

use super::common::_announce_item_triggered;

/// `たべのこし_heal` (`handlers/item.py:1234`, ON_TURN_END priority 60): 最大 HP の 1/16 回復、回復したら道具表示。
pub fn たべのこし_heal(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("たべのこし: source が無い");
    if b.modify_hp(mon, HpDelta::Ratio(1.0 / 16.0), None, HpReason::None) != 0 {
        _announce_item_triggered(b, mon);
    }
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    #[test]
    fn leftovers_heals_sixteenth_and_reveals() {
        let mut p = mon(Species::Pikachu, Move::Tackle);
        p.item = Item::Leftovers;
        let mut b = battle_with(p, mon(Species::Magikarp, Move::Splash));
        let me = active(&b, 0);
        let max = b.mon(me).max_hp() as i32;
        b.mon_mut(me).hp = 1;
        super::たべのこし_heal(&mut b, &mut EventCtx::source(me), ());
        assert_eq!(b.mon(me).hp as i32, 1 + max / 16);
        assert!(b.mon(me).item.revealed);
        // 満タンなら表示しない
        let n = log_codes(&b).len();
        b.mon_mut(me).hp = max as u16;
        super::たべのこし_heal(&mut b, &mut EventCtx::source(me), ());
        assert_eq!(log_codes(&b).len(), n);
    }
}
