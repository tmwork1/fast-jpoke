//! 技実行 (DESIGN §3.4-3.5, `core/move_executor.py`)。所有: P2-D。

use fj_data::{Ailment, MoveCategory, MoveFlag, MoveTarget, Type, Volatile};

use super::damage::average_roll;
use super::HpDelta;
use crate::event::{ev, AttackCtx, EffectRef, PyVal};
use crate::log::{LogCode, LogSrc, Payload, ReasonStr};
use crate::py::{clamp_critic, clamp_stats};
use crate::state::{
    ActiveMove, Battle, CriticalMode, DamageRoll, HpReason, LastMove, MonRef, MoveExecMon,
    RunningMove, Stat, Subject,
};

/// `CRIT_RATES` (`core/move_executor.py:21`)。
const CRIT_RATES: [f64; 4] = [1.0 / 24.0, 1.0 / 8.0, 1.0 / 2.0, 1.0];

/// `MULTI_HIT_DISTRIBUTION_2_TO_5` (`:22-27`)。
const MULTI_HIT_DISTRIBUTION_2_TO_5: [(f64, i32); 4] =
    [(0.375, 2), (0.75, 3), (0.875, 4), (1.0, 5)];

/// `hit_rank_modifier(rank_acc, rank_eva)` (`core/move_executor.py:30-36`)。
pub fn hit_rank_modifier(rank_acc: i8, rank_eva: i8) -> f64 {
    let diff = clamp_stats(rank_acc as i32 - rank_eva as i32);
    if diff > 0 {
        (3 + diff) as f64 / 3.0
    } else {
        3.0 / (3 - diff) as f64
    }
}

/// `Move.is_attack` (`model/move.py:121`): 現在の (実行中に書き換わる) category で判定。
#[inline]
fn is_attack_category(c: MoveCategory) -> bool {
    matches!(c, MoveCategory::Physical | MoveCategory::Special)
}

fn failure(mv: &ActiveMove, reason: &'static str) -> Payload {
    Payload::Failure {
        mv: Some(mv.id),
        reason: if reason.is_empty() {
            ReasonStr::Empty
        } else {
            ReasonStr::Static(reason)
        },
    }
}

impl Battle {
    /// `reset_monitoring_flags` (`:69`)。run_move_depth / running は戻さない。
    pub fn reset_move_monitor(&mut self) {
        self.mx = MoveExecMon {
            run_move_depth: self.mx.run_move_depth,
            running: std::mem::take(&mut self.mx.running),
            ..Default::default()
        };
    }
    /// `is_nested_move_execution` (`:102`)。
    pub fn is_nested_move_execution(&self) -> bool {
        self.mx.run_move_depth > 0
    }
    /// `Battle.run_move` (`core/battle.py:1339`) → `MoveExecutor.run_move` (`:298-405`)。
    pub fn run_move(&mut self, att: MonRef, mv: ActiveMove) {
        self.reset_move_monitor();

        let defender = self.foe(att);
        let mut ctx = AttackCtx::new(att, Some(defender), mv.clone());

        // 技の変更 (アンコールなど)
        let Some(mut mv) = self.emit::<ev::OnModifyMove>(&mut ctx, Some(mv)) else {
            return;
        };

        // PP 0 → わるあがき (ねごとのサブ実行中は対象外)
        if self.active_move_pp(&mv) == 0 && !self.mon(att).mem_turn.sleep_talk_active {
            mv = ActiveMove::temp(fj_data::Move::Struggle, false);
        }
        ctx.mv = mv;

        // 技のハンドラを登録 (Move は無効化されない)
        self.register_effect(EffectRef::Move(ctx.mv.id), true, Subject::Mon(att));

        self.mx.run_move_depth += 1;
        self.mx.running.push(RunningMove {
            user: att,
            attacker: ctx.attacker,
            defender: ctx.defender,
            mv: ctx.mv.clone(),
        });
        self.run_move_body(&mut ctx);

        self.mx.running.pop();
        self.finish_move(att, ctx);
    }

    /// `finish_suspended_moves`: 実行中だった技を、ネストの内側から順に後始末して終わらせる。
    ///
    /// 盤面の複製先で呼ぶ。技の途中 (強制交代で出たポケモンの ききかいひ の交代先を方策に問い合わせるとき等) の
    /// 複製では、複製元の `run_move` の残りが実行されない。後始末をしないと、技のハンドラ (主体の照合をしない) が
    /// 残り、以後の別の技でもその効果が発動する。
    pub fn finish_suspended_moves(&mut self) {
        while let Some(r) = self.mx.running.pop() {
            self.finish_move(r.user, AttackCtx::new(r.attacker, r.defender, r.mv));
        }
    }

    /// `_finish_move` (run_move の finally)。`att` は技のハンドラを登録した主体。
    fn finish_move(&mut self, att: MonRef, mut ctx: AttackCtx) {
        self.mx.run_move_depth -= 1;
        self.reset_active_move(&mut ctx.mv);

        let mx = &self.mx;
        let overall = mx.action_success != Some(false)
            && mx.move_success != Some(false)
            && mx.move_applied != Some(false)
            && !mx.move_missed;
        {
            let a = self.mon_mut(att);
            a.mem_switch.failed_or_immobile = !overall;
            a.mem_switch.acted = true;
        }
        self.state_mut(att.seat()).last_move_succeeded = Some(overall);

        self.emit::<ev::OnEndMove>(&mut ctx, ());
        self.emit::<ev::OnTeardownMove>(&mut ctx, ());
        // 登録時と同じ主体 (引数の attacker) で解除
        self.unregister_effect(EffectRef::Move(ctx.mv.id), Subject::Mon(att));
    }

    /// run_move の try 本体 (`:331-366`)。
    fn run_move_body(&mut self, ctx: &mut AttackCtx) {
        self.emit::<ev::OnSetupMove>(ctx, ());

        let att = ctx.attacker;
        let mv = ctx.mv.clone();
        let ty = self.resolve_move_type(att, &mv);
        self.set_active_move_type(&mut ctx.mv, ty);
        self.mx.move_type = Some(ty);

        let mv = ctx.mv.clone();
        let cat = self.resolve_move_category(att, &mv);
        self.set_active_move_category(&mut ctx.mv, cat);
        self.mx.move_category = Some(cat);

        let bp = self.resolve_base_power(ctx);
        self.set_active_move_base_power(&mut ctx.mv, bp);

        let ok = self.emit::<ev::OnTryAction>(ctx, true);
        self.mx.action_success = Some(ok);
        if ok {
            self.consume_pp(ctx);
            if self.mx.run_move_depth == 1 {
                let id = ctx.mv.id;
                self.mon_mut(ctx.attacker).selected_move = Some(id);
            }
            self.emit::<ev::OnBeginMove>(ctx, ());
            self.execute_move(ctx);
        }
    }

    /// `_resolve_hit_count` (`:117-143`)。[R] (2,5) は random() 1 回、その他 min<max は randint。
    pub fn resolve_hit_count(&mut self, ctx: &mut AttackCtx) -> i32 {
        let (min_hits, max_hits) = match ctx.mv.id.data().multi_hit {
            None => (1, 1),
            Some(m) => (m.min as i32, m.max as i32),
        };
        let base = if max_hits <= 1 {
            1
        } else if min_hits == max_hits {
            max_hits
        } else if (min_hits, max_hits) == (2, 5) {
            // 最も起こりやすいのは 2 回と 3 回 (同率)。平均に近い 3 回にする
            let roll = if self.opt.likely_events {
                0.5
            } else {
                self.event_unit(crate::state::Event::HitCount, ctx.attacker)
            };
            MULTI_HIT_DISTRIBUTION_2_TO_5
                .iter()
                .find(|(t, _)| roll < *t)
                .map(|x| x.1)
                .unwrap_or(5)
        } else {
            self.event_int(
                crate::state::Event::HitCount,
                ctx.attacker,
                min_hits as i64,
                max_hits as i64,
            ) as i32
        };
        self.emit::<ev::OnModifyHitCount>(ctx, base)
    }
    /// `_resolve_hit_power` (`:145-171`)。
    pub fn resolve_hit_power(&mut self, ctx: &mut AttackCtx, hit_index: u8) -> Option<i32> {
        let data = ctx.mv.id.data();
        let Some(mh) = data.multi_hit else {
            return ctx.mv.base_power;
        };
        if !mh.power_sequence.is_empty() {
            let idx = (hit_index as usize)
                .saturating_sub(1)
                .min(mh.power_sequence.len() - 1);
            return Some(mh.power_sequence[idx] as i32);
        }
        // ふくろだたき等: 静的な威力を起点に再解決
        let current = ctx.mv.base_power;
        self.set_active_move_base_power(&mut ctx.mv, data.power.map(|p| p as i32));
        let r = self.resolve_base_power(ctx);
        self.set_active_move_base_power(&mut ctx.mv, current);
        r
    }
    /// `_check_hit` (`:173-220`)。
    pub fn check_hit(&mut self, ctx: &mut AttackCtx) -> bool {
        if let Some(acc) = self.test.accuracy {
            self.mx.accuracy = Some(acc);
            return 100.0 * self.rng().random() < acc as f64;
        }
        let att = ctx.attacker;
        let def = ctx.defender.expect("check_hit: defender None");
        let Some(acc) = ctx.mv.id.data().accuracy else {
            return true;
        };
        let Some(acc) = self.emit::<ev::OnModifyAccuracy>(ctx, Some(acc as i32)) else {
            self.mx.accuracy = None;
            return true;
        };
        let ranks = (
            self.mon(att).boosts[Stat::Accuracy.idx()],
            self.mon(def).boosts[Stat::Evasion.idx()],
        );
        let (ra, re) = self.emit::<ev::OnGetStatRank>(ctx, ranks);
        let acc = (acc as f64 * hit_rank_modifier(ra, re)) as i64 as i32;
        self.mx.accuracy = Some(acc);

        // 探索の確率分岐: 当たり・外れに分ける (連続技の 2 発目以降の判定は分けない)
        if (1..100).contains(&acc) && ctx.hit_index <= 1 {
            if let Some(hit) = self.chance_point(acc as f64 / 100.0, true) {
                return hit;
            }
        }
        if let Some(thr) = self.opt.accuracy_fix_threshold {
            if acc >= thr {
                return true;
            }
        }
        100.0 * self.rng().random() < acc as f64
    }
    /// `_check_critical` (`:222-259`)。[R] 必ず random() 1 回。
    pub fn check_critical(&mut self, ctx: &mut AttackCtx) -> bool {
        let crit_ratio = ctx.mv.id.data().crit_ratio as i32;
        if self.opt.critical_mode == CriticalMode::Always {
            let rank = clamp_critic(crit_ratio);
            self.mx.critical_rank = Some(rank);
            return self.rng().random() < CRIT_RATES[rank as usize];
        }
        let rank = self.emit::<ev::OnCalcCriticalRank>(ctx, crit_ratio);
        let rank = clamp_critic(rank);
        let rate = self.emit::<ev::OnModifyCriticalRate>(ctx, CRIT_RATES[rank as usize]);
        self.mx.critical_rank = Some(rank);
        let r = self.rng().random();
        if self.opt.critical_mode == CriticalMode::GuaranteedOnly {
            return rate >= 1.0;
        }
        r < rate
    }
    /// 探索の確率分岐: 確率 `p` で真になる分かれ目。台本が無い・上限を超えたら None (分けない)。
    fn chance_point(&mut self, p: f64, default: bool) -> Option<bool> {
        self.chance.as_mut()?.pass(p, default)
    }
    /// 平均ダメージの代わりに、倒せる目と倒せない目に分け、それぞれの平均を使う (確率は乱数の割合)。
    /// 連続技・みがわり相手・`DamageRoll::Average` 以外は分けない。
    fn roll_damage_split(&mut self, ctx: &AttackCtx, def: MonRef, critical: bool) -> i64 {
        let split = self.opt.damage_roll == DamageRoll::Average
            && ctx.hit_count <= 1
            && !self.mon(def).has_volatile(Volatile::Substitute);
        if !split {
            return self.roll_damage(ctx.attacker, def, &ctx.mv, critical);
        }
        let d = self.calc_damages(ctx.attacker, def, &ctx.mv, critical);
        let hp = self.mon(def).hp as i64;
        let n = d.iter().filter(|&&x| x >= hp).count();
        if n == 0 || n == d.len() {
            return average_roll(d.iter().copied());
        }
        let p = n as f64 / d.len() as f64;
        match self.chance_point(p, 2 * n >= d.len()) {
            Some(ko) => average_roll(d.iter().copied().filter(|&x| (x >= hp) == ko)),
            None => average_roll(d.iter().copied()),
        }
    }
    /// `check_hit_substitute` (`:261-279`)。
    pub fn check_hit_substitute(&mut self, ctx: &mut AttackCtx) -> bool {
        let d = ctx.mv.id.data();
        if d.target != MoveTarget::Foe {
            return false;
        }
        if ctx.mv.has_flag(MoveFlag::BypassSubstitute) || ctx.mv.has_flag(MoveFlag::Sound) {
            return false;
        }
        self.emit::<ev::OnCheckHitSubstitute>(ctx, true)
    }
    /// `check_substitute_blocks_effect` (`:281-296`)。
    pub fn check_substitute_blocks_effect(&mut self, ctx: &mut AttackCtx) -> bool {
        match ctx.defender {
            Some(d) if self.mon(d).has_volatile(Volatile::Substitute) => {}
            _ => return false,
        }
        self.emit::<ev::OnCheckHitSubstitute>(ctx, true)
    }
    /// `_check_hit_by_type` (`:407-418`)。
    pub fn check_hit_by_type(&mut self, ctx: &mut AttackCtx) -> bool {
        if self.calc_def_type_modifier(ctx) == 0 {
            let p = failure(&ctx.mv, "タイプ無効");
            self.log(LogSrc::Mon(ctx.attacker), LogCode::MoveImmuned, p);
            return false;
        }
        true
    }
    /// `_check_grass_type_powder_immunity` (`:420-441`)。
    pub fn check_grass_type_powder_immunity(&mut self, ctx: &mut AttackCtx) -> bool {
        let def = ctx.defender.expect("powder: defender None");
        if ctx.mv.has_flag(MoveFlag::Powder)
            && self.mon(def).has_type(Type::Grass)
            && self.mon(def).ability.name() != fj_data::Ability::SapSipper
        {
            let p = failure(&ctx.mv, "くさタイプ粉技無効");
            self.log(LogSrc::Mon(ctx.attacker), LogCode::MoveImmuned, p);
            return false;
        }
        true
    }
    /// `_check_target_fainted` (`:443-464`)。
    pub fn check_target_fainted(&mut self, ctx: &mut AttackCtx) -> bool {
        let def = ctx.defender.expect("target_fainted: defender None");
        if ctx.mv.id.data().target == MoveTarget::Foe && self.mon(def).fainted() {
            let p = failure(&ctx.mv, "相手がいない");
            self.log(LogSrc::Mon(ctx.attacker), LogCode::MoveFailed, p);
            return false;
        }
        true
    }
    /// `_execute_move` (`:466-646`)。
    pub fn execute_move(&mut self, ctx: &mut AttackCtx) {
        assert!(ctx.defender.is_some(), "execute_move: defender None");
        // 溜め技の準備
        if !self.emit::<ev::OnMoveCharge>(ctx, true) {
            return;
        }
        // 発動成功判定(1)
        let ok = self.emit::<ev::OnTryMove1>(ctx, true);
        self.mx.move_success = Some(ok);
        if !ok {
            if ctx.blocked_by_protect {
                self.begin_deferred_winner_log();
                self.emit::<ev::OnPayHp>(ctx, ());
                self.emit::<ev::OnMoveEnd>(ctx, ());
                self.end_deferred_winner_log();
                return;
            }
            if ctx.missed_hidden_target {
                self.mx.move_missed = true;
                self.emit::<ev::OnMiss>(ctx, ());
                self.emit::<ev::OnMoveEnd>(ctx, ());
                return;
            }
            self.emit::<ev::OnMoveEnd>(ctx, ());
            return;
        }

        self.begin_deferred_winner_log();
        self.execute_move_deferred(ctx);
        self.end_deferred_winner_log();
    }

    /// `_execute_move` の deferred 区間 (`:537-644`)。
    fn execute_move_deferred(&mut self, ctx: &mut AttackCtx) {
        self.emit::<ev::OnPayHp>(ctx, ());

        // 対象がすでに瀕死
        if !self.check_target_fainted(ctx) {
            self.mx.move_success = Some(false);
            self.emit::<ev::OnMoveEnd>(ctx, ());
            return;
        }
        // 攻撃技のタイプ相性判定
        if is_attack_category(ctx.mv.category) && !self.check_hit_by_type(ctx) {
            self.mx.move_success = Some(false);
            self.emit::<ev::OnMoveEnd>(ctx, ());
            return;
        }
        // 発動成功判定(2)
        let ok = self.emit::<ev::OnTryMove2>(ctx, true);
        self.mx.move_success = Some(ok);
        if !ok {
            self.emit::<ev::OnMoveEnd>(ctx, ());
            return;
        }
        // くさタイプ: 粉技無効
        if !self.check_grass_type_powder_immunity(ctx) {
            self.mx.move_success = Some(false);
            self.emit::<ev::OnMoveEnd>(ctx, ());
            return;
        }

        // 発動した技の確定
        let (att, id, slot) = (ctx.attacker, ctx.mv.id, ctx.mv.slot);
        self.mon_mut(att).last_move = Some(LastMove { id, slot });
        if !ctx.mv.has_flag(MoveFlag::NonNegoto) {
            self.last_used_move = Some(id);
        }

        // 反射判定
        if self.emit::<ev::OnCheckReflect>(ctx, false) {
            let def = ctx.defender.expect("reflect: defender None");
            let p = Payload::MoveAction {
                mv: Some(id),
                value: None,
                reason: ReasonStr::Empty,
            };
            self.log(LogSrc::Mon(def), LogCode::MoveReflected, p);
            let old_att = ctx.attacker;
            ctx.attacker = def;
            ctx.defender = Some(old_att);
            if let Some(r) = self.mx.running.last_mut() {
                r.attacker = ctx.attacker;
                r.defender = ctx.defender;
            }
        }

        let hit_count = self.resolve_hit_count(ctx);
        ctx.hit_count = hit_count as u8;

        let was_asleep = self.mon(ctx.attacker).has_ailment(&[Ailment::Sleep]);

        let flag_each = ctx.mv.has_flag(MoveFlag::CheckHitEachTime);
        let each = self.emit::<ev::OnModifyHitCheckEachTime>(ctx, flag_each);

        let has_accuracy = ctx.mv.id.data().accuracy.is_some();
        for hit_index in 1..=hit_count.max(0) {
            ctx.hit_index = hit_index as u8;

            let bp = self.resolve_hit_power(ctx, hit_index as u8);
            self.set_active_move_base_power(&mut ctx.mv, bp);
            self.mx.move_power = ctx.mv.base_power;

            let need_check = has_accuracy && (hit_index == 1 || each);
            if need_check && !self.check_hit(ctx) {
                self.mx.move_missed = true;
                let p = failure(&ctx.mv, "");
                self.log(LogSrc::Mon(ctx.attacker), LogCode::MoveMissed, p);
                self.emit::<ev::OnMiss>(ctx, ());
                break;
            }

            let applied = self.emit::<ev::OnBeforeApplyMove>(ctx, true);
            self.mx.move_applied = Some(applied);
            if !applied {
                // jpoke TODO (`:620-628`): ON_MOVE_END を発火しない
                return;
            }

            self.execute_hit(ctx);

            let def = ctx.defender.expect("hit loop: defender None");
            if self.mon(def).fainted() || self.mon(ctx.attacker).fainted() {
                break;
            }
            if !was_asleep && self.mon(ctx.attacker).has_ailment(&[Ailment::Sleep]) {
                break;
            }
        }

        self.emit::<ev::OnMoveEnd>(ctx, ());
    }

    /// `_execute_hit` (`:648-725`)。
    pub fn execute_hit(&mut self, ctx: &mut AttackCtx) {
        let def = ctx.defender.expect("execute_hit: defender None");
        if ctx.mv.category == MoveCategory::Status {
            self.execute_status_hit(ctx);
            return;
        }

        let critical = if ctx.mv.has_flag(MoveFlag::FixedDamage) {
            false
        } else {
            let c = self.check_critical(ctx);
            if c {
                let p = Payload::MoveAction {
                    mv: Some(ctx.mv.id),
                    value: None,
                    reason: ReasonStr::Empty,
                };
                self.log(LogSrc::Mon(ctx.attacker), LogCode::CriticalHit, p);
            }
            c
        };
        self.mx.critical = Some(critical);

        let mv = ctx.mv.clone();
        let damage = if self.chance.is_some() {
            self.roll_damage_split(ctx, def, critical)
        } else {
            self.roll_damage(ctx.attacker, def, &mv, critical)
        };
        let damage = self.emit::<ev::OnModifyMoveDamage>(ctx, damage as i32);

        self.begin_deferred_winner_log();
        self.execute_hit_deferred(ctx, def, damage);
        self.end_deferred_winner_log();
    }

    fn execute_hit_deferred(&mut self, ctx: &mut AttackCtx, def: MonRef, damage: i32) {
        let actual = -self.modify_hp(
            def,
            HpDelta::Value(-damage),
            Some(ctx.attacker),
            HpReason::MoveDamage,
        );

        self.emit::<ev::OnHit>(ctx, PyVal::Int(actual as i64));

        if actual <= 0 {
            if self.mon(def).fainted() {
                self.emit::<ev::OnMoveKo>(ctx, PyVal::Int(actual as i64));
            }
            return;
        }

        let cat = if ctx.mv.category == MoveCategory::Physical
            || ctx.mv.has_flag(MoveFlag::PhysicalDamage)
        {
            MoveCategory::Physical
        } else {
            MoveCategory::Special
        };
        {
            let d = self.mon_mut(def);
            d.mem_turn.hits_taken = d.mem_turn.hits_taken.saturating_add(1);
            d.mem_turn.last_damage_taken = (actual as u16, Some(cat));
        }

        self.emit::<ev::OnDamageHit>(ctx, PyVal::Int(actual as i64));

        if self.mon(def).fainted() {
            self.emit::<ev::OnMoveKo>(ctx, PyVal::Int(actual as i64));
        }

        let att = ctx.attacker;
        if self.mon(att).active_tera_type() == Some(Type::Stellar) {
            let ty = ctx.mv.ty;
            self.mon_mut(att).mem_battle.stellar_boosted_types |= 1u32 << (ty as u32);
        }
    }

    /// `_execute_status_hit` (`:727-753`)。直前ログ判定は `self.log.last_code`。
    pub fn execute_status_hit(&mut self, ctx: &mut AttackCtx) {
        let seq_before = self.log.seq;
        let r = self.emit::<ev::OnStatusHit>(ctx, PyVal::Bool(true));
        if !r.truthy() {
            self.mx.move_success = Some(false);
            let already =
                self.log.seq > seq_before && self.log.last_code == Some(LogCode::MoveFailed);
            if !already {
                let p = failure(&ctx.mv, "");
                self.log(LogSrc::Mon(ctx.attacker), LogCode::MoveFailed, p);
            }
        }
    }
    /// `resolve_move_type` (`:755-773`): 新規 AttackCtx で ON_MODIFY_MOVE_TYPE。
    pub fn resolve_move_type(&mut self, att: MonRef, mv: &ActiveMove) -> Type {
        let foe = self.foe(att);
        let mut c = AttackCtx::new(att, Some(foe), mv.clone());
        self.emit::<ev::OnModifyMoveType>(&mut c, mv.id.data().type_)
    }
    /// `resolve_move_category` (`:775-792`)。
    pub fn resolve_move_category(&mut self, att: MonRef, mv: &ActiveMove) -> MoveCategory {
        let foe = self.foe(att);
        let mut c = AttackCtx::new(att, Some(foe), mv.clone());
        self.emit::<ev::OnModifyMoveCategory>(&mut c, mv.category)
    }
    /// `resolve_base_power` (`:794-807`)。
    pub fn resolve_base_power(&mut self, ctx: &mut AttackCtx) -> Option<i32> {
        let bp = ctx.mv.base_power;
        self.emit::<ev::OnModifyBasePower>(ctx, bp)
    }
    /// `_consume_pp` (`:809-841`)。
    pub fn consume_pp(&mut self, ctx: &mut AttackCtx) {
        if let Some(s) = self.active_slot_mut(&ctx.mv) {
            s.revealed = true;
        }
        let v = if ctx.mv.is_forced_continuation {
            0
        } else {
            self.emit::<ev::OnModifyPpConsumed>(ctx, 1)
        };
        let pp = (self.active_move_pp(&ctx.mv) as i64 - v as i64).max(0);
        self.set_active_move_pp(&mut ctx.mv, pp as u32);
        let att = ctx.attacker;
        let id = ctx.mv.id;
        if v > 0 {
            let m = self.mon_mut(att);
            if !m.mem_switch.pp_consumed_moves.contains(&id) {
                m.mem_switch.pp_consumed_moves.push(id);
            }
            m.pp_consumed_move = Some(id);
        }
        let p = Payload::MoveAction {
            mv: Some(id),
            value: Some(v),
            reason: ReasonStr::Empty,
        };
        self.log(LogSrc::Mon(att), LogCode::PpConsumed, p);
        let pp = self.active_move_pp(&ctx.mv) as i32;
        self.emit::<ev::OnPpConsumed>(ctx, pp);
    }

    // ---- ActiveMove とスロットのミラー (DESIGN §1.6) ----------------------
    /// ActiveMove が指す jpoke の Move オブジェクト (スロット)。jpoke は Move オブジェクトを直接持つので、
    /// 実行中に技リストが差し替わる (へんしん: 元の技は `pre_transform_moves` へ移る / 交代で復元) と
    /// 元のオブジェクトへ書き込む。スロット添字の技 id が一致するものだけを同一オブジェクトとみなし、
    /// どこにも無ければ (差し替えで捨てられた技) None。
    fn active_slot_mut(&mut self, mv: &ActiveMove) -> Option<&mut crate::state::MoveSlot> {
        let (o, i) = mv.slot?;
        let i = i as usize;
        let m = self.mon_mut(o);
        if m.moves.get(i).is_some_and(|s| s.id == mv.id) {
            return m.moves.get_mut(i);
        }
        m.mem_switch
            .pre_transform_moves
            .as_mut()
            .and_then(|p| p.get_mut(i))
            .filter(|s| s.id == mv.id)
    }
    fn active_slot(&self, mv: &ActiveMove) -> Option<&crate::state::MoveSlot> {
        let (o, i) = mv.slot?;
        let i = i as usize;
        let m = self.mon(o);
        if let Some(s) = m.moves.get(i).filter(|s| s.id == mv.id) {
            return Some(s);
        }
        m.mem_switch
            .pre_transform_moves
            .as_ref()
            .and_then(|p| p.get(i))
            .filter(|s| s.id == mv.id)
    }
    /// 実行中技の type 書き換え (slot=Some ならスロットにもミラー)。
    pub fn set_active_move_type(&mut self, mv: &mut ActiveMove, ty: Type) {
        mv.ty = ty;
        if let Some(s) = self.active_slot_mut(mv) {
            s.ty = ty;
        }
    }
    pub fn set_active_move_category(&mut self, mv: &mut ActiveMove, cat: MoveCategory) {
        mv.category = cat;
        if let Some(s) = self.active_slot_mut(mv) {
            s.category = cat;
        }
    }
    pub fn set_active_move_base_power(&mut self, mv: &mut ActiveMove, bp: Option<i32>) {
        mv.base_power = bp;
        if let Some(s) = self.active_slot_mut(mv) {
            s.base_power = bp;
        }
    }
    /// 実行中技の pp (slot=Some ならスロット、None なら temp_pp)。
    pub fn active_move_pp(&self, mv: &ActiveMove) -> u32 {
        match mv.slot {
            Some(_) => self.active_slot(mv).map_or(mv.temp_pp, |s| s.pp as u32),
            None => mv.temp_pp,
        }
    }
    /// pp の書き込み (slot=Some ならスロット、None なら temp_pp)。
    pub(crate) fn set_active_move_pp(&mut self, mv: &mut ActiveMove, pp: u32) {
        match mv.slot {
            Some(_) => {
                if let Some(s) = self.active_slot_mut(mv) {
                    s.pp = pp.min(u8::MAX as u32) as u8;
                } else {
                    mv.temp_pp = pp;
                }
            }
            None => mv.temp_pp = pp,
        }
    }
    /// `Move.reset()` (`model/move.py:43`): ty/category/base_power をデータ値へ (スロット側も)。
    pub fn reset_active_move(&mut self, mv: &mut ActiveMove) {
        let d = mv.id.data();
        self.set_active_move_type(mv, d.type_);
        self.set_active_move_category(mv, d.category);
        self.set_active_move_base_power(mv, d.power.map(|p| p as i32));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// へんしん: 実行中の へんしん (元スロット 0) の reset が、差し替わった技リストのスロット 0 を汚さない。
    #[test]
    fn transform_does_not_clobber_new_slot() {
        use crate::handlers::test_util::*;
        let mut d = mon(fj_data::Species::Ditto, fj_data::Move::Transform);
        d.ability = fj_data::Ability::Limber;
        let mut z = mon(fj_data::Species::Blaziken, fj_data::Move::AuraSphere);
        z.moves.push(fj_data::Move::Feint);
        let mut b = battle_with(d, z);
        b.step([
            crate::state::Command::Move(0),
            crate::state::Command::Move(1),
        ]);
        let me = active(&b, 0);
        let s = &b.mon(me).moves[0];
        assert_eq!(s.id, fj_data::Move::AuraSphere);
        assert_eq!(s.category, MoveCategory::Special);
        assert_eq!(s.base_power, Some(80));
    }

    /// ドラゴンテールで引きずり出された ききかいひ の交代先を問い合わせる時点 (技の途中) の複製から進めても、
    /// 技のハンドラが残らない (残ると まとわりつく で相手が強制交代し、場に居ない相手に付いた バインド で panic)。
    #[test]
    fn copy_mid_move_finishes_the_move() {
        use crate::handlers::test_util::*;
        use crate::state::{Command, Interrupt, SwitchPolicy};
        use fj_data::{Ability, Move, SideField, Species};
        use std::sync::{Arc, Mutex};

        let mut bench = mon(Species::Golisopod, Move::AquaJet);
        bench.ability = Ability::EmergencyExit;
        let mut foe = mon(Species::Archaludon, Move::DragonTail);
        foe.moves.push(Move::Splash);
        let mut b = battle_teams(
            &[mon(Species::Toxapex, Move::Infestation), bench],
            &[foe, mon(Species::Snorlax, Move::Splash)],
        );
        b.test.accuracy = Some(100);
        b.activate_side(0, SideField::StealthRock, 1);
        b.states[0].team[1].hp = 100;

        let copies = Arc::new(Mutex::new(Vec::new()));
        let out = copies.clone();
        b.policies[0] = SwitchPolicy::External(Arc::new(move |b: &mut Battle, _| {
            out.lock().unwrap().extend([b.copy(false), b.branch()]);
            Command::Switch(0)
        }));
        b.step([Command::Move(0), Command::Move(0)]);
        assert!(!b.is_nested_move_execution() && b.mx.running.is_empty());

        let copies = std::mem::take(&mut *copies.lock().unwrap());
        assert_eq!(copies.len(), 2);
        for mut c in copies {
            assert_eq!(c.states[0].interrupt, Interrupt::Emergency);
            assert!(!c.is_nested_move_execution());
            assert!(!c.reg.has_any(crate::event::EventId::OnDamageHit));
            c.step([Command::Switch(0), Command::Move(1)]);
            c.states[0].required_command_type = None;
            c.step([Command::Move(0), Command::Move(1)]);
            let foe = active(&c, 1);
            assert_eq!(c.mon(foe).name(), Species::Archaludon);
            assert!(c.mon(foe).has_volatile(Volatile::PartiallyTrapped));
        }
    }

    /// `GuaranteedOnly`: 確定急所だけ急所になり、乱数の消費は `Normal` と同じ。
    #[test]
    fn guaranteed_only_keeps_sure_crits() {
        use crate::handlers::test_util::*;
        use fj_data::{Move, Species};
        for (mv, sure) in [(Move::FlowerTrick, true), (Move::NightSlash, false)] {
            for seed in 0..40 {
                let mut b = battle_with(mon(Species::Meowscarada, mv), mon(Species::Snorlax, mv));
                b.rng = crate::state::LazyRandom::Seeded(seed);
                let mut n = b.clone();
                b.opt.critical_mode = CriticalMode::GuaranteedOnly;
                let (att, def) = (active(&b, 0), active(&b, 1));
                let mut c = AttackCtx::new(att, Some(def), ActiveMove::temp(mv, false));
                assert_eq!(b.check_critical(&mut c.clone()), sure);
                n.check_critical(&mut c);
                assert_eq!(b.rng().random(), n.rng().random());
            }
        }
    }

    #[test]
    fn hit_rank_modifier_matches_python() {
        assert_eq!(hit_rank_modifier(0, 0), 1.0);
        assert_eq!(hit_rank_modifier(1, 0), 4.0 / 3.0);
        assert_eq!(hit_rank_modifier(0, 1), 3.0 / 4.0);
        assert_eq!(hit_rank_modifier(6, -6), 9.0 / 3.0); // clamp 6
        assert_eq!(hit_rank_modifier(-6, 6), 3.0 / 9.0);
        // int(100 * 4/3) == 133 (Python と同じ f64 演算)
        assert_eq!((100.0 * hit_rank_modifier(1, 0)) as i64, 133);
    }
}
