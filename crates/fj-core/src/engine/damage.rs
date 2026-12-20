//! ダメージ計算 (DESIGN §4, `core/damage.py`) と外部問い合わせ (§3.7, `core/battle.py:1676-1832`)。
//! 所有: P2-C。数値ヘルパは `crate::py`。

use fj_data::Move;

use super::DamageRolls;
use crate::event::AttackCtx;
use crate::state::{ActiveMove, Battle, MonRef};

impl Battle {
    /// `DamageCalculator.reset_monitor_attributes` (`core/damage.py:40`)。
    pub fn reset_damage_monitor(&mut self) {
        todo!("P2-C: core/damage.py:40")
    }
    /// `DamageCalculator.calc_damages` (`core/damage.py:73-171`)。ctx は内部で新規生成 (§1.8)。
    pub fn calc_damages(
        &mut self,
        att: MonRef,
        def: MonRef,
        mv: &ActiveMove,
        critical: bool,
    ) -> DamageRolls {
        todo!("P2-C: core/damage.py:73 ({att:?} {def:?} {mv:?} {critical})")
    }
    /// `DamageCalculator.roll_damage` (`core/damage.py:173-211`)。damage_roll==Normal のときのみ random() 1 回。
    pub fn roll_damage(
        &mut self,
        att: MonRef,
        def: MonRef,
        mv: &ActiveMove,
        critical: bool,
    ) -> i64 {
        todo!("P2-C: core/damage.py:173 ({att:?} {def:?} {mv:?} {critical})")
    }
    /// `_calc_atk_type_modifier` (`core/damage.py:213-257`)。
    pub fn calc_atk_type_modifier(&mut self, ctx: &mut AttackCtx) -> i32 {
        todo!("P2-C: core/damage.py:213 ({:?})", ctx.attacker)
    }
    /// `calc_def_type_modifier` (`core/damage.py:259-300`)。move_exec のタイプ無効判定でも呼ぶ。
    pub fn calc_def_type_modifier(&mut self, ctx: &mut AttackCtx) -> i32 {
        todo!("P2-C: core/damage.py:259 ({:?})", ctx.attacker)
    }
    /// `calc_final_power` (`core/damage.py:302-326`, 公開版)。
    pub fn calc_final_power(
        &mut self,
        att: MonRef,
        def: MonRef,
        mv: &ActiveMove,
        critical: bool,
    ) -> i32 {
        todo!("P2-C: core/damage.py:302 ({att:?} {def:?} {mv:?} {critical})")
    }
    /// `_calc_final_power` (`core/damage.py:327-353`)。
    pub fn calc_final_power_ctx(&mut self, ctx: &mut AttackCtx) -> i32 {
        todo!("P2-C: core/damage.py:327 ({:?})", ctx.attacker)
    }
    /// `_can_apply_terastal_power_floor` (`core/damage.py:355-373`)。
    pub fn can_apply_terastal_power_floor(&self, ctx: &AttackCtx) -> bool {
        todo!("P2-C: core/damage.py:355 ({:?})", ctx.attacker)
    }
    /// `_calc_final_attack` (`core/damage.py:375-423`)。
    pub fn calc_final_attack(&mut self, ctx: &mut AttackCtx) -> i32 {
        todo!("P2-C: core/damage.py:375 ({:?})", ctx.attacker)
    }
    /// `_calc_final_defense` (`core/damage.py:425-468`)。
    pub fn calc_final_defense(&mut self, ctx: &mut AttackCtx) -> i32 {
        todo!("P2-C: core/damage.py:425 ({:?})", ctx.attacker)
    }

    // ---- 外部問い合わせ (Battle 公開 API, §3.7) --------------------------
    /// `Battle.calc_damages(attacker, defender, move)` (`core/battle.py:1702`) — `_prepare_move_for_query` (`:1791-1832`) 経由。
    pub fn query_calc_damages(
        &mut self,
        att: MonRef,
        def: MonRef,
        mv: Move,
        critical: bool,
    ) -> DamageRolls {
        todo!("P2-C: core/battle.py:1702 ({att:?} {def:?} {mv:?} {critical})")
    }
    /// `Battle.roll_damage` (`core/battle.py:1676`)。
    pub fn query_roll_damage(&mut self, att: MonRef, def: MonRef, mv: Move, critical: bool) -> i64 {
        todo!("P2-C: core/battle.py:1676 ({att:?} {def:?} {mv:?} {critical})")
    }
    /// `Battle.calc_move_base_power` (`core/battle.py:1730`)。
    pub fn query_move_base_power(&mut self, att: MonRef, def: MonRef, mv: Move) -> i32 {
        todo!("P2-C: core/battle.py:1730 ({att:?} {def:?} {mv:?})")
    }
    /// `Battle.calc_move_power` (`core/battle.py:1760`)。
    pub fn query_move_power(&mut self, att: MonRef, def: MonRef, mv: Move) -> i32 {
        todo!("P2-C: core/battle.py:1760 ({att:?} {def:?} {mv:?})")
    }
}
