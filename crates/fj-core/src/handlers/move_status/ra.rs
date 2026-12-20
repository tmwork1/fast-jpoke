//! `handlers/move_status.py`: 先頭が「ra」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

/// `リサイクル_can_apply` (`handlers/move_status.py:3324`): 持ち物あり or 失った道具なしで失敗。
pub fn リサイクル_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let m = b.mon(c.attacker);
    if m.has_item(None, false) || m.mem_battle.last_lost_item == Item::None {
        let p = Payload::Failure {
            mv: Some(c.mv.id),
            reason: ReasonStr::Static("リサイクル"),
        };
        b.log(LogSrc::Mon(c.attacker), LogCode::MoveFailed, p);
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `リサイクル_restore_item` (`:3341`)。
pub fn リサイクル_restore_item(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    let item = b.mon(mon).mem_battle.last_lost_item;
    b.gain_item(mon, item);
    HR::cont(v)
}

/// `リフレクター_set_side_field` (`:3348`)。
pub fn リフレクター_set_side_field(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let att = c.attacker;
    if !b.apply_side(att.seat(), SideField::Reflect, 5, Some(att)) {
        return HR::stop(PyVal::Bool(false));
    }
    HR::cont(v)
}

/// `りゅうのまい_boost_attacker_atk_spe` (`:3356`)。
pub fn りゅうのまい_boost_attacker_atk_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Atk, 1), (Stat::Spe, 1)], 1.0)
}

/// `ロックオン_apply` (`:3361`): count=2。
pub fn ロックオン_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let init = VolatileInit {
        count: Some(2),
        ..Default::default()
    };
    apply_volatile_to_attacker(b, c, v, Volatile::LockOn, init, 1.0)
}

/// `ロックカット_boost_attacker_spe` (`:3366`)。
pub fn ロックカット_boost_attacker_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spe, 2)], 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;

    #[test]
    fn recycle_restores_last_lost_item() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Recycle);
        let me = c.attacker;
        assert_eq!(リサイクル_can_apply(&mut b, &mut c, true), HR::stop(false));
        b.mon_mut(me).mem_battle.last_lost_item = Item::SitrusBerry;
        assert_eq!(リサイクル_can_apply(&mut b, &mut c, true), HR::cont(true));
        リサイクル_restore_item(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.mon(me).item.id, Item::SitrusBerry);
    }

    #[test]
    fn reflect_once_and_lock_on_count() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Reflect);
        assert!(
            リフレクター_set_side_field(&mut b, &mut c, PyVal::Bool(true))
                .value
                .truthy()
        );
        assert_eq!(b.field_count(Field::Reflect, Some(0)), 5);
        let r = リフレクター_set_side_field(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(r, HR::stop(PyVal::Bool(false)));
        ロックオン_apply(&mut b, &mut c, PyVal::Bool(true));
        let st = b.mon(c.attacker).get_volatile(Volatile::LockOn).unwrap();
        assert_eq!(st.count, Some(2));
    }
}
