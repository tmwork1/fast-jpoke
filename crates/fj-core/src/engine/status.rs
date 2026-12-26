//! HP・ランク等の基本操作 (DESIGN §3.6, `core/status_manager.py`, `core/battle.py:1400-1520, 2003-2040`)。所有: P2-E。

use super::HpDelta;
use crate::event::{ev, AttackCtx, EventCtx, StatDelta};
use crate::log::{LogCode, LogSrc, Payload, ReasonStr};
use crate::state::{AtkRole, Battle, HpReason, LastMove, MonRef, MoveSlot, Stat, StatReason};
use fj_data::{Ability, Move, Volatile};

/// StatChangeReason → display_reason (`""` は Empty)。
pub(crate) fn stat_reason_str(r: StatReason) -> ReasonStr {
    match r {
        StatReason::None => ReasonStr::Empty,
        r => ReasonStr::StatReason(r),
    }
}

impl Battle {
    /// `Battle.modify_hp(target, v|r, source, reason)` (`core/battle.py:1400-1438`) →
    /// `StatusManager.modify_hp` (`core/status_manager.py:49-134`)。実変化量 (回復正) を返す。
    pub fn modify_hp(
        &mut self,
        target: MonRef,
        d: HpDelta,
        source: Option<MonRef>,
        reason: HpReason,
    ) -> i32 {
        let v = match d {
            HpDelta::Value(v) => v,
            HpDelta::Ratio(r) => {
                if r != 0.0 {
                    assert!(
                        (-1.0..=1.0).contains(&r),
                        "modify_hp の r は -1.0～1.0 で指定してください: {r}"
                    );
                    let raw = (self.mon(target).max_hp() as f64 * r) as i32;
                    if r > 0.0 {
                        raw.max(1)
                    } else {
                        raw.min(-1)
                    }
                } else {
                    0
                }
            }
        };
        self.status_modify_hp(target, v, source, reason)
    }

    /// `StatusManager.modify_hp` (`core/status_manager.py:49-134`)。
    fn status_modify_hp(
        &mut self,
        target: MonRef,
        mut v: i32,
        source: Option<MonRef>,
        reason: HpReason,
    ) -> i32 {
        if v == 0 {
            return 0;
        }
        let mut ctx = EventCtx {
            source,
            target: Some(target),
            hp_reason: reason,
            ..Default::default()
        };
        if reason == HpReason::Poison {
            v = self.emit::<ev::OnModifyPoisonDamage>(&mut ctx, v);
        }
        if v > 0 {
            v = self.emit::<ev::OnModifyHeal>(&mut ctx, v);
        }
        if v < 0 {
            v = self.emit::<ev::OnModifyNonMoveDamage>(&mut ctx, v);
        }

        let v = self.mon_mut(target).modify_hp_raw(v);

        if v != 0 {
            let m = self.mon(target);
            let payload = Payload::HpChange {
                value: v,
                hp: m.hp,
                max_hp: m.max_hp(),
                source: source.map(|s| self.mon(s).name()),
                internal_reason: reason,
            };
            self.log(LogSrc::Mon(target), LogCode::HpChanged, payload);
        }

        if v < 0 {
            if self.mon(target).fainted() {
                self.judge_winner();
                let turn = self.turn;
                let st = self.state_mut(target.seat());
                st.ally_fainted_turn = Some(turn);
                st.total_fainted_count += 1;
            }
            if matches!(reason, HpReason::Recoil | HpReason::FixedRecoil) {
                self.mon_mut(target).mem_turn.hits_taken += 1;
            }
            self.emit::<ev::OnHpChanged>(&mut ctx, -v);
            self.flush_winner_log();
        }
        v
    }

    /// `faint` (`core/battle.py:1440`) = `modify_hp(v=-max_hp)`。
    pub fn faint(&mut self, target: MonRef, source: Option<MonRef>, reason: HpReason) {
        let v = -(self.mon(target).max_hp() as i32);
        self.modify_hp(target, HpDelta::Value(v), source, reason);
    }

    /// jpoke `Battle.set_boosts(target, boosts)`: 能力ランクを絶対値で設定する (盤面の再現用)。
    /// イベント・ログ・`mem_turn` のフラグに触れない。`boosts` に無い能力は 0。範囲 (-6〜+6) と HP の拒否は呼び出し側。
    pub fn set_boosts(&mut self, target: MonRef, boosts: &[(Stat, i8)]) {
        let m = self.mon_mut(target);
        for s in Stat::ALL {
            m.boosts[s.idx()] = 0;
        }
        for &(s, v) in boosts {
            debug_assert!(s != Stat::Hp && (-6..=6).contains(&v));
            m.boosts[s.idx()] = v;
        }
    }

    /// jpoke `Battle.set_last_move(target, name, succeeded)`: この登場で最後に行った行動を設定する (盤面の再現用)。
    /// イベント・ログ・PP の消費なし。覚えていない技は「PP を消費した技・選んだ技」にしない。
    /// 場に出ていない個体の拒否は呼び出し側。
    pub fn set_last_move(&mut self, target: MonRef, name: Option<Move>, succeeded: bool) {
        let m = self.mon_mut(target);
        let slot = name.and_then(|n| m.find_move(n));
        m.last_move = name.map(|id| LastMove {
            id,
            slot: slot.map(|i| (target, i)),
        });
        let known = name.filter(|_| slot.is_some());
        m.selected_move = known;
        m.pp_consumed_move = known;
        if let Some(id) = known {
            if !m.mem_switch.pp_consumed_moves.contains(&id) {
                m.mem_switch.pp_consumed_moves.push(id);
            }
        }
        m.mem_switch.failed_or_immobile = !succeeded;
        m.mem_switch.acted = name.is_some() || !succeeded;
    }

    /// jpoke `Battle.set_ability_count(target, count)`: 特性が登場後に数えている値を設定する (盤面の再現用)。
    /// そうだいしょう は最大 5。イベント・ログなし。場に出ていない個体の拒否は呼び出し側。
    pub fn set_ability_count(&mut self, target: MonRef, count: u8) {
        let a = &mut self.mon_mut(target).ability;
        let top = if a.id == fj_data::Ability::SupremeOverlord {
            5
        } else {
            u8::MAX
        };
        a.count = i16::from(count.min(top));
    }

    /// `modify_stats(target, stats, source, reason)` (`core/status_manager.py:136-192`)。
    /// stats は dict の順を保つ。戻り値は実変化のみ (空 = 偽)。
    pub fn modify_stats(
        &mut self,
        target: MonRef,
        stats: &[(Stat, i8)],
        source: Option<MonRef>,
        reason: StatReason,
    ) -> StatDelta {
        let mut ctx = EventCtx {
            target: Some(target),
            source,
            stat_reason: reason,
            ..Default::default()
        };
        let stats: StatDelta = stats.iter().copied().collect();
        let stats = self.emit::<ev::OnBeforeModifyStat>(&mut ctx, stats);

        let mut actual = StatDelta::new();
        for &(stat, value) in &stats {
            if value == 0 {
                continue;
            }
            let a = self.mon_mut(target).modify_stat(stat, value);
            if a == 0 {
                continue;
            }
            // dict 代入: 既存キーは値の上書き (位置維持)。
            if let Some(e) = actual.iter_mut().find(|(s, _)| *s == stat) {
                e.1 = a;
            } else {
                actual.push((stat, a));
            }
        }

        if !actual.is_empty() {
            let m = self.mon_mut(target);
            if actual.iter().any(|(_, v)| *v < 0) {
                m.mem_turn.stat_lowered = true;
            }
            if actual.iter().any(|(_, v)| *v > 0) {
                m.mem_turn.stat_raised = true;
            }
            let payload = Payload::StatChange {
                stats: actual.clone(),
                source: source.map(|s| self.mon(s).name()),
                reason: stat_reason_str(reason),
            };
            self.log(LogSrc::Mon(target), LogCode::StatChanged, payload);
            self.emit::<ev::OnModifyStat>(&mut ctx, actual.clone());
        } else {
            self.log(
                LogSrc::Mon(target),
                LogCode::StatChangeBlocked,
                Payload::Failure {
                    mv: None,
                    reason: stat_reason_str(reason),
                },
            );
        }
        actual
    }

    /// `transform(source, target)` (`core/battle.py:1468-1517`, へんしん・かわりもの)。
    pub fn transform(&mut self, source: MonRef, target: MonRef) {
        let new_ability: Ability = self.mon(target).ability.name();
        let ability_changed = self.mon(source).ability.id != new_ability;
        let is_active = self.is_active(source);
        if ability_changed && is_active {
            self.emit::<ev::OnAbilityDisabled>(&mut EventCtx::source(source), ());
            self.unregister_ability_handlers(source);
        }
        if ability_changed {
            self.mon_mut(source).ability = crate::state::AbilityState::new(new_ability);
        }
        if ability_changed && is_active {
            self.register_ability_handlers(source);
            self.emit::<ev::OnAbilityEnabled>(&mut EventCtx::source(source), ());
        }

        let t = self.mon(target);
        let new_moves: arrayvec::ArrayVec<MoveSlot, 4> = t
            .moves
            .iter()
            .map(|mv| {
                let mut s = MoveSlot::new(mv.id);
                s.pp = if mv.id.data().pp == 1 { 1 } else { 5 };
                s
            })
            .collect();
        // jpoke は list(target.types) (追加タイプ込み)。
        let types = t.types();
        let weight = t.weight();
        let gender = t.gender;
        let raw: [u16; 6] = std::array::from_fn(|i| t.get_raw_stat(i));
        let boosts = t.boosts;
        let times_hit = t.mem_switch.times_hit;

        let s = self.mon_mut(source);
        s.mem_switch.pre_transform_moves = Some(s.moves.clone());
        s.mem_switch.pre_transform_gender = Some(s.gender);
        s.moves = new_moves;
        s.mem_switch.clear_type_changes();
        s.mem_switch.transform_types = Some(types);
        s.mem_switch.transform_weight = Some(weight);
        s.gender = gender;
        for (idx, &v) in raw.iter().enumerate().skip(1) {
            s.set_raw_stat(idx, v);
        }
        s.boosts = boosts;
        s.mem_switch.times_hit = times_hit;

        self.apply_volatile(source, Volatile::Transform, Default::default());
    }

    /// `resolve_secondary_chance(ctx, chance, target)` (`core/battle.py:2003-2040`):
    /// `test.secondary_chance` 優先、`ctx.derive(secondary_effect_target=target)` で
    /// ON_MODIFY_SECONDARY_CHANCE、`effect_chance_threshold` 未満は 0.0。
    /// (jpoke は EventContext も受けるが ON_MODIFY_SECONDARY_CHANCE のハンドラは attacker/defender role のみ。
    /// EventContext 経路が必要になったら P2-E が別関数を追加する。)
    pub fn resolve_secondary_chance(
        &mut self,
        ctx: &AttackCtx,
        chance: f64,
        target: AtkRole,
    ) -> f64 {
        if let Some(c) = self.test.secondary_chance {
            return c;
        }
        let mut c = ctx.derive();
        c.secondary_effect_target = target;
        let chance = self.emit::<ev::OnModifySecondaryChance>(&mut c, chance);
        if let Some(th) = self.opt.effect_chance_threshold {
            if chance < th {
                return 0.0;
            }
        }
        chance
    }
}
