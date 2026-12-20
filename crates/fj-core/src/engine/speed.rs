//! 素早さ・行動順 (DESIGN §2.4 末尾, §3.2, `core/speed_calculator.py`)。所有: P2-C。

use arrayvec::ArrayVec;

use crate::state::{ActiveMove, Battle, MonRef};

impl Battle {
    /// `calc_effective_speed` (`core/speed_calculator.py:56-92`): 再入中 (`computing_speed`) なら stats.spe、
    /// そうでなければ `emit(D:ON_CALC_SPEED, E{source:mon}, stats.spe)`。emit のソート key でも使う。
    pub fn calc_effective_speed(&mut self, mon: MonRef) -> i32 {
        todo!("P2-C: core/speed_calculator.py:56 ({mon:?})")
    }
    /// `calc_speed_order_key` (`:94-119`) = `emit(D:ON_CHECK_SPEED_REVERSE, E{source:m}, calc_effective_speed(m))`。
    pub fn calc_speed_order_key(&mut self, mon: MonRef) -> i32 {
        todo!("P2-C: core/speed_calculator.py:94 ({mon:?})")
    }
    /// `calc_move_priority` (`:121-139`): `AttackCtx(attacker, defender=foe(attacker), move)` を新規生成して
    /// `emit(D:ON_MODIFY_MOVE_PRIORITY)`。
    pub fn calc_move_priority(&mut self, att: MonRef, mv: &ActiveMove) -> i32 {
        todo!("P2-C: core/speed_calculator.py:121 ({att:?} {mv:?})")
    }
    /// `resolve_speed_order` (`:141-165`): 速度降順の安定ソート、**全員同値の時だけ shuffle** (RNG①)。
    pub fn resolve_speed_order(&mut self) -> ArrayVec<MonRef, 2> {
        todo!("P2-C: core/speed_calculator.py:141")
    }
    /// `resolve_action_order` (`:167-237`): has_switched の席を除き (priority, back_tier, speed_key) 降順、
    /// 同 key グループごとに shuffle (RNG②)。席ごとの計算順は speed_key → priority → back_tier。
    pub fn resolve_action_order(&mut self) -> ArrayVec<MonRef, 2> {
        todo!("P2-C: core/speed_calculator.py:167")
    }
}
