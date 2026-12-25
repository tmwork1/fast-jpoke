//! 素早さ・行動順 (DESIGN §2.4 末尾, §3.2, `core/speed_calculator.py`)。所有: P2-C。

use arrayvec::ArrayVec;

use crate::event::{ev, AttackCtx, EventCtx};
use crate::state::{ActiveMove, Battle, MonRef, Stat};

/// 行動順 key `(priority, back_tier, speed_key)` (`core/speed_calculator.py:198`)。
type ActionKey = (i32, i32, i32);

/// Python `sorted(zip(keys, mons), key=k, reverse=True)`: 降順の安定ソート (同 key は元の順)。
fn sort_desc_stable<K: Ord + Copy>(items: &mut [(K, MonRef)]) {
    items.sort_by_key(|p| std::cmp::Reverse(p.0));
}

impl Battle {
    /// `calc_effective_speed` (`core/speed_calculator.py:56-92`): 再入中 (`computing_speed`) なら stats.spe、
    /// そうでなければ `emit(D:ON_CALC_SPEED, E{source:mon}, stats.spe)`。emit のソート key でも使う。
    pub fn calc_effective_speed(&mut self, mon: MonRef) -> i32 {
        let spe = self.mon(mon).stats[Stat::Spe as usize] as i32;
        let bit = mon.bit();
        if self.computing_speed & bit != 0 {
            return spe;
        }
        self.computing_speed |= bit;
        let v = crate::prof!(
            "calc_effective_speed",
            self.emit::<ev::OnCalcSpeed>(&mut EventCtx::source(mon), spe)
        );
        self.computing_speed &= !bit;
        v
    }
    /// `calc_speed_order_key` (`:94-119`) = `emit(D:ON_CHECK_SPEED_REVERSE, E{source:m}, calc_effective_speed(m))`。
    pub fn calc_speed_order_key(&mut self, mon: MonRef) -> i32 {
        let base = self.calc_effective_speed(mon);
        self.emit::<ev::OnCheckSpeedReverse>(&mut EventCtx::source(mon), base)
    }
    /// `calc_move_priority` (`:121-139`): `AttackCtx(attacker, defender=foe(attacker), move)` を新規生成して
    /// `emit(D:ON_MODIFY_MOVE_PRIORITY)`。
    pub fn calc_move_priority(&mut self, att: MonRef, mv: &ActiveMove) -> i32 {
        let base = mv.id.data().priority as i32;
        let foe = self.foe(att);
        let mut ctx = AttackCtx::new(att, Some(foe), mv.clone());
        self.emit::<ev::OnModifyMovePriority>(&mut ctx, base)
    }
    /// `resolve_speed_order` (`:141-165`): 速度降順の安定ソート、**全員同値の時だけ shuffle** (RNG①)。
    pub fn resolve_speed_order(&mut self) -> ArrayVec<MonRef, 2> {
        let mut actives = self.actives();
        if actives.len() <= 1 {
            return actives;
        }
        let mut paired: ArrayVec<(i32, MonRef), 2> = ArrayVec::new();
        for &m in &actives {
            let k = self.calc_speed_order_key(m);
            paired.push((k, m));
        }
        if paired.iter().all(|p| p.0 == paired[0].0) {
            self.event_shuffle(crate::state::Event::SpeedTie, &mut actives);
            actives
        } else {
            sort_desc_stable(&mut paired);
            paired.iter().map(|p| p.1).collect()
        }
    }
    /// `resolve_action_order` (`:167-237`): has_switched の席を除き (priority, back_tier, speed_key) 降順、
    /// 同 key グループごとに shuffle (RNG②)。席ごとの計算順は speed_key → priority → back_tier。
    pub fn resolve_action_order(&mut self) -> ArrayVec<MonRef, 2> {
        let mut paired: ArrayVec<(ActionKey, MonRef), 2> = ArrayVec::new();
        for seat in 0..2u8 {
            if self.state(seat).has_switched {
                continue;
            }
            let mon = self
                .active(seat)
                .expect("resolve_action_order: 席に active が無い");
            let speed_key = self.calc_speed_order_key(mon);
            let cmd = self
                .state(seat)
                .next_command()
                .expect("resolve_action_order: 予約コマンドが無い");
            let mv = self.resolve_move_at(seat, cmd);
            let priority = self.calc_move_priority(mon, &mv);
            let mut ctx = AttackCtx::new(mon, None, mv);
            let back_tier = self.emit::<ev::OnCalcBackTier>(&mut ctx, 0);
            paired.push(((priority, back_tier, speed_key), mon));
        }
        if paired.len() <= 1 {
            return paired.iter().map(|p| p.1).collect();
        }
        sort_desc_stable(&mut paired);
        let mut out: ArrayVec<MonRef, 2> = ArrayVec::new();
        let mut i = 0;
        while i < paired.len() {
            let key = paired[i].0;
            let mut group: ArrayVec<MonRef, 2> = ArrayVec::new();
            let mut j = i;
            while j < paired.len() && paired[j].0 == key {
                group.push(paired[j].1);
                j += 1;
            }
            // 長さ 1 のグループは RNG を消費しない (CPython shuffle と同じ)
            self.event_shuffle(crate::state::Event::ActionTie, &mut group);
            out.extend(group);
            i = j;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sort_desc_is_stable() {
        let a = MonRef::new(0, 0);
        let b = MonRef::new(1, 0);
        let mut v = [((0, 0, 100), a), ((0, 0, 100), b)];
        sort_desc_stable(&mut v);
        assert_eq!(v[0].1, a);
        let mut v = [((0, 0, 90), a), ((0, 0, 100), b)];
        sort_desc_stable(&mut v);
        assert_eq!(v[0].1, b);
        let mut v = [((1, -1, 50), a), ((1, 0, 10), b)];
        sort_desc_stable(&mut v);
        assert_eq!(v[0].1, b);
    }
}
