//! 技実行 (DESIGN §3.4-3.5, `core/move_executor.py`)。所有: P2-D。

use fj_data::{MoveCategory, Type};

use crate::event::AttackCtx;
use crate::state::{ActiveMove, Battle, MonRef};

/// `hit_rank_modifier(rank_acc, rank_eva)` (`core/move_executor.py:30-36`)。
pub fn hit_rank_modifier(rank_acc: i8, rank_eva: i8) -> f64 {
    todo!("P2-D: core/move_executor.py:30 ({rank_acc} {rank_eva})")
}

impl Battle {
    /// `reset_monitoring_flags` (`:69`)。run_move_depth は戻さない。
    pub fn reset_move_monitor(&mut self) {
        todo!("P2-D: core/move_executor.py:69")
    }
    /// `is_nested_move_execution` (`:102`)。
    pub fn is_nested_move_execution(&self) -> bool {
        todo!("P2-D: core/move_executor.py:102")
    }
    /// `Battle.run_move` (`core/battle.py:1339`) → `MoveExecutor.run_move` (`:298-405`)。
    pub fn run_move(&mut self, att: MonRef, mv: ActiveMove) {
        todo!("P2-D: core/move_executor.py:298 ({att:?} {mv:?})")
    }
    /// `_resolve_hit_count` (`:117-143`)。[R] (2,5) は random() 1 回、その他 min<max は randint。
    pub fn resolve_hit_count(&mut self, ctx: &mut AttackCtx) -> i32 {
        todo!("P2-D: core/move_executor.py:117 ({:?})", ctx.attacker)
    }
    /// `_resolve_hit_power` (`:145-171`)。
    pub fn resolve_hit_power(&mut self, ctx: &mut AttackCtx, hit_index: u8) -> Option<i32> {
        todo!(
            "P2-D: core/move_executor.py:145 ({:?} {hit_index})",
            ctx.attacker
        )
    }
    /// `_check_hit` (`:173-220`)。
    pub fn check_hit(&mut self, ctx: &mut AttackCtx) -> bool {
        todo!("P2-D: core/move_executor.py:173 ({:?})", ctx.attacker)
    }
    /// `_check_critical` (`:222-259`)。[R] 必ず random() 1 回。
    pub fn check_critical(&mut self, ctx: &mut AttackCtx) -> bool {
        todo!("P2-D: core/move_executor.py:222 ({:?})", ctx.attacker)
    }
    /// `check_hit_substitute` (`:261-279`)。
    pub fn check_hit_substitute(&mut self, ctx: &mut AttackCtx) -> bool {
        todo!("P2-D: core/move_executor.py:261 ({:?})", ctx.attacker)
    }
    /// `check_substitute_blocks_effect` (`:281-296`)。
    pub fn check_substitute_blocks_effect(&mut self, ctx: &mut AttackCtx) -> bool {
        todo!("P2-D: core/move_executor.py:281 ({:?})", ctx.attacker)
    }
    /// `_check_hit_by_type` (`:407-418`)。
    pub fn check_hit_by_type(&mut self, ctx: &mut AttackCtx) -> bool {
        todo!("P2-D: core/move_executor.py:407 ({:?})", ctx.attacker)
    }
    /// `_check_grass_type_powder_immunity` (`:420-441`)。
    pub fn check_grass_type_powder_immunity(&mut self, ctx: &mut AttackCtx) -> bool {
        todo!("P2-D: core/move_executor.py:420 ({:?})", ctx.attacker)
    }
    /// `_check_target_fainted` (`:443-464`)。
    pub fn check_target_fainted(&mut self, ctx: &mut AttackCtx) -> bool {
        todo!("P2-D: core/move_executor.py:443 ({:?})", ctx.attacker)
    }
    /// `_execute_move` (`:466-646`)。
    pub fn execute_move(&mut self, ctx: &mut AttackCtx) {
        todo!("P2-D: core/move_executor.py:466 ({:?})", ctx.attacker)
    }
    /// `_execute_hit` (`:648-725`)。
    pub fn execute_hit(&mut self, ctx: &mut AttackCtx) {
        todo!("P2-D: core/move_executor.py:648 ({:?})", ctx.attacker)
    }
    /// `_execute_status_hit` (`:727-753`)。直前ログ判定は `self.log.last_code`。
    pub fn execute_status_hit(&mut self, ctx: &mut AttackCtx) {
        todo!("P2-D: core/move_executor.py:727 ({:?})", ctx.attacker)
    }
    /// `resolve_move_type` (`:755-773`): 新規 AttackCtx で ON_MODIFY_MOVE_TYPE。
    pub fn resolve_move_type(&mut self, att: MonRef, mv: &ActiveMove) -> Type {
        todo!("P2-D: core/move_executor.py:755 ({att:?} {mv:?})")
    }
    /// `resolve_move_category` (`:775-792`)。
    pub fn resolve_move_category(&mut self, att: MonRef, mv: &ActiveMove) -> MoveCategory {
        todo!("P2-D: core/move_executor.py:775 ({att:?} {mv:?})")
    }
    /// `resolve_base_power` (`:794-807`)。
    pub fn resolve_base_power(&mut self, ctx: &mut AttackCtx) -> Option<i32> {
        todo!("P2-D: core/move_executor.py:794 ({:?})", ctx.attacker)
    }
    /// `_consume_pp` (`:809-841`)。
    pub fn consume_pp(&mut self, ctx: &mut AttackCtx) {
        todo!("P2-D: core/move_executor.py:809 ({:?})", ctx.attacker)
    }

    // ---- ActiveMove とスロットのミラー (DESIGN §1.6) ----------------------
    /// 実行中技の type 書き換え (slot=Some ならスロットにもミラー)。
    pub fn set_active_move_type(&mut self, mv: &mut ActiveMove, ty: Type) {
        todo!("P2-D ({mv:?} {ty:?})")
    }
    pub fn set_active_move_category(&mut self, mv: &mut ActiveMove, cat: MoveCategory) {
        todo!("P2-D ({mv:?} {cat:?})")
    }
    pub fn set_active_move_base_power(&mut self, mv: &mut ActiveMove, bp: Option<i32>) {
        todo!("P2-D ({mv:?} {bp:?})")
    }
    /// 実行中技の pp (slot=Some ならスロット、None なら temp_pp)。
    pub fn active_move_pp(&self, mv: &ActiveMove) -> u32 {
        todo!("P2-D ({mv:?})")
    }
    /// `Move.reset()` (`model/move.py:43`): ty/category/base_power をデータ値へ (スロット側も)。
    pub fn reset_active_move(&mut self, mv: &mut ActiveMove) {
        todo!("P2-D: model/move.py:43 ({mv:?})")
    }
}
