//! 問い合わせ (`core/query.py` PokemonQuery, `core/battle.py:1057-1160`)。所有: P2-D。
//! ハンドラから頻繁に呼ばれる。emit を伴うものは `&mut self`。

use fj_data::{Move, MoveCategory, Volatile};

use crate::event::AttackCtx;
use crate::state::{ActiveMove, Battle, MonRef};

impl Battle {
    /// `get_forced_move_name` (`core/query.py:49`)。
    pub fn get_forced_move_name(&self, mon: MonRef) -> Option<Move> {
        todo!("P2-D: core/query.py:49 ({mon:?})")
    }
    /// `can_use_last_resort` (`:56`)。
    pub fn can_use_last_resort(&self, mon: MonRef) -> bool {
        todo!("P2-D: core/query.py:56 ({mon:?})")
    }
    /// `is_floating` (`:70-86`): emit ON_CHECK_FLOATING。
    pub fn is_floating(&mut self, mon: MonRef) -> bool {
        todo!("P2-D: core/query.py:70 ({mon:?})")
    }
    /// `is_trapped` (`:88-104`): emit ON_CHECK_TRAPPED。
    pub fn is_trapped(&mut self, mon: MonRef) -> bool {
        todo!("P2-D: core/query.py:88 ({mon:?})")
    }
    /// `is_nervous` (`:106-119`)。
    pub fn is_nervous(&mut self, mon: MonRef) -> bool {
        todo!("P2-D: core/query.py:106 ({mon:?})")
    }
    /// `is_contact` (`:121-133`)。
    pub fn is_contact(&mut self, ctx: &mut AttackCtx) -> bool {
        todo!("P2-D: core/query.py:121 ({:?})", ctx.attacker)
    }
    /// `is_contact_reaction` (`:135-154`)。
    pub fn is_contact_reaction(&mut self, ctx: &mut AttackCtx) -> bool {
        todo!("P2-D: core/query.py:135 ({:?})", ctx.attacker)
    }
    /// `PokemonQuery.resolve_move_category` (`:156-166`)。
    pub fn query_move_category(&mut self, att: MonRef, mv: &ActiveMove) -> MoveCategory {
        todo!("P2-D: core/query.py:156 ({att:?} {mv:?})")
    }
    /// `deals_physical_damage` (`:168-178`)。
    pub fn deals_physical_damage(&mut self, att: MonRef, mv: &ActiveMove) -> bool {
        todo!("P2-D: core/query.py:168 ({att:?} {mv:?})")
    }
    /// `is_first_actor_at` (`:184`)。None = 未決定。
    pub fn is_first_actor(&self, seat: u8) -> Option<bool> {
        todo!("P2-D: core/query.py:184 ({seat})")
    }
    /// `is_second_actor_at` (`:195`)。
    pub fn is_second_actor(&self, seat: u8) -> Option<bool> {
        todo!("P2-D: core/query.py:195 ({seat})")
    }
    /// `is_hazard_immune` (`:202`)。
    pub fn is_hazard_immune(&mut self, mon: MonRef) -> bool {
        todo!("P2-D: core/query.py:202 ({mon:?})")
    }
    /// `is_super_effective` (`:210`)。
    pub fn is_super_effective(&mut self, ctx: &mut AttackCtx) -> bool {
        todo!("P2-D: core/query.py:210 ({:?})", ctx.attacker)
    }
    /// `is_not_very_effective` (`:215`)。
    pub fn is_not_very_effective(&mut self, ctx: &mut AttackCtx) -> bool {
        todo!("P2-D: core/query.py:215 ({:?})", ctx.attacker)
    }
    /// `can_switch_at` (`:231`)。
    pub fn can_switch(&mut self, seat: u8) -> bool {
        todo!("P2-D: core/query.py:231 ({seat})")
    }
    /// `has_available_bench_at` (`:257`)。
    pub fn has_available_bench(&self, seat: u8) -> bool {
        todo!("P2-D: core/query.py:257 ({seat})")
    }
    /// `get_volatile_duration(ctx, name, count)` (`:262-280`): emit ON_MODIFY_BIND_DURATION。
    pub fn get_volatile_duration(&mut self, ctx: &mut AttackCtx, v: Volatile, count: i32) -> i32 {
        todo!("P2-D: core/query.py:262 ({:?} {v:?} {count})", ctx.attacker)
    }
    /// `has_type` の短縮 (ハンドラ用, DESIGN §6.6)。`types()` を通す。
    pub fn has_type(&self, mon: MonRef, t: fj_data::Type) -> bool {
        self.mon(mon).has_type(t)
    }
}
