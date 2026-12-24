//! 問い合わせ (`core/query.py` PokemonQuery, `core/battle.py:1057-1160`)。所有: P2-D。
//! ハンドラから頻繁に呼ばれる。emit を伴うものは `&mut self`。

use fj_data::{Move, MoveCategory, MoveFlag, Type, Volatile};

use crate::event::{ev, AttackCtx, EventCtx};
use crate::state::{ActiveMove, Battle, MonRef};

impl Battle {
    /// `get_forced_move_name` (`core/query.py:49`)。
    pub fn get_forced_move_name(&self, mon: MonRef) -> Option<Move> {
        self.mon(mon)
            .volatiles
            .iter()
            .find(|v| v.id.data().forced)
            .and_then(|v| v.move_name)
    }
    /// `can_use_last_resort` (`:56`)。
    pub fn can_use_last_resort(&self, mon: MonRef) -> bool {
        let m = self.mon(mon);
        if !m.has_move(Move::LastResort) {
            return false;
        }
        let mut others = m
            .moves
            .iter()
            .map(|s| s.id)
            .filter(|&id| id != Move::LastResort)
            .peekable();
        if others.peek().is_none() {
            return false;
        }
        others.all(|id| m.mem_switch.pp_consumed_moves.contains(&id))
    }
    /// `is_floating` (`:70-86`): emit ON_CHECK_FLOATING。
    pub fn is_floating(&mut self, mon: MonRef) -> bool {
        let v = self.mon(mon).has_type(Type::Flying);
        self.emit::<ev::OnCheckFloating>(&mut EventCtx::source(mon), v)
    }
    /// `is_trapped` (`:88-104`): emit ON_CHECK_TRAPPED。
    pub fn is_trapped(&mut self, mon: MonRef) -> bool {
        self.emit::<ev::OnCheckTrapped>(&mut EventCtx::source(mon), false)
    }
    /// `is_nervous` (`:106-119`)。
    pub fn is_nervous(&mut self, mon: MonRef) -> bool {
        self.emit::<ev::OnCheckNervous>(&mut EventCtx::source(mon), false)
    }
    /// `is_contact` (`:121-133`)。
    pub fn is_contact(&mut self, ctx: &mut AttackCtx) -> bool {
        let v = ctx.mv.has_flag(MoveFlag::Contact);
        self.emit::<ev::OnCheckContact>(ctx, v)
    }
    /// `is_contact_reaction` (`:135-154`)。
    pub fn is_contact_reaction(&mut self, ctx: &mut AttackCtx) -> bool {
        let v = self.is_contact(ctx);
        self.emit::<ev::OnCheckContactReaction>(ctx, v)
    }
    /// `PokemonQuery.resolve_move_category` (`:156-166`)。
    pub fn query_move_category(&mut self, att: MonRef, mv: &ActiveMove) -> MoveCategory {
        self.resolve_move_category(att, mv)
    }
    /// `deals_physical_damage` (`:168-178`)。
    pub fn deals_physical_damage(&mut self, att: MonRef, mv: &ActiveMove) -> bool {
        self.query_move_category(att, mv) == MoveCategory::Physical
            || mv.has_flag(MoveFlag::PhysicalDamage)
    }
    /// `is_first_actor_at` (`:184`)。None = 未決定。
    pub fn is_first_actor(&self, seat: u8) -> Option<bool> {
        self.tc.action_order.first().map(|&s| s == seat)
    }
    /// `is_second_actor_at` (`:195`)。
    pub fn is_second_actor(&self, seat: u8) -> Option<bool> {
        self.tc.action_order.first().map(|&s| s != seat)
    }
    /// `has_pending_action_at`: 席の行動がこのターンにまだ残っているか。行動順の決定前 (step の外) は true。
    pub fn has_pending_action(&self, seat: u8) -> bool {
        if self.tc.action_order.is_empty() {
            return true;
        }
        let st = self.state(seat);
        st.command_reserved()
            && !st.has_switched
            && st.active.is_some_and(|a| !st.team[a as usize].fainted())
    }
    /// `is_hazard_immune` (`:202`)。
    pub fn is_hazard_immune(&mut self, mon: MonRef) -> bool {
        self.emit::<ev::OnCheckHazardImmune>(&mut EventCtx::source(mon), false)
    }
    /// `is_super_effective` (`:210`)。
    pub fn is_super_effective(&mut self, ctx: &mut AttackCtx) -> bool {
        self.calc_def_type_modifier(ctx) > 4096
    }
    /// `is_not_very_effective` (`:215`)。
    pub fn is_not_very_effective(&mut self, ctx: &mut AttackCtx) -> bool {
        let m = self.calc_def_type_modifier(ctx);
        0 < m && m < 4096
    }
    /// `can_switch_at` (`:231`)。
    pub fn can_switch(&mut self, seat: u8) -> bool {
        let st = self.state(seat);
        if st.bench().iter().all(|&i| st.team[i as usize].fainted()) {
            return false;
        }
        let active = self.active(seat).expect("can_switch: active なし");
        !self.is_trapped(active)
    }
    /// `has_available_bench_at` (`:257`)。
    pub fn has_available_bench(&self, seat: u8) -> bool {
        let st = self.state(seat);
        st.bench().iter().any(|&i| !st.team[i as usize].fainted())
    }
    /// `get_volatile_duration(ctx, name, count)` (`:262-280`): emit ON_MODIFY_BIND_DURATION。
    pub fn get_volatile_duration(&mut self, ctx: &mut AttackCtx, v: Volatile, count: i32) -> i32 {
        self.emit::<ev::OnModifyBindDuration>(ctx, (v, count)).1
    }
    /// `has_type` の短縮 (ハンドラ用, DESIGN §6.6)。`types()` を通す。
    pub fn has_type(&self, mon: MonRef, t: fj_data::Type) -> bool {
        self.mon(mon).has_type(t)
    }
}

#[cfg(test)]
mod tests {
    use super::super::turn::test_util::{mon, test_battle};

    #[test]
    fn first_second_actor() {
        let mut b = test_battle(vec![mon(100)], vec![mon(100)]);
        assert_eq!(b.is_first_actor(0), None);
        b.tc.action_order.push(1);
        b.tc.action_order.push(0);
        assert_eq!(b.is_first_actor(1), Some(true));
        assert_eq!(b.is_first_actor(0), Some(false));
        assert_eq!(b.is_second_actor(0), Some(true));
    }
}
