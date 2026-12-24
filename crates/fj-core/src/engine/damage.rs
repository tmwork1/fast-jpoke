//! ダメージ計算 (DESIGN §4, `core/damage.py`) と外部問い合わせ (§3.7, `core/battle.py:1676-1832`)。
//! 所有: P2-C。数値ヘルパは `crate::py`。
//!
//! 構成: `impl Battle` の各メソッドは状態の読み出しと ON_CALC_* の emit を担い、
//! 整数演算そのものは下の非公開純関数 (`stab_base` / `type_chart_modifier` / `final_power_arith` /
//! `final_stat_arith` / `max_damage` / `apply_rolls` / `tera_floor_applies` / `attack_stat_source`) に置く (ゴールデンテストが直接検証する)。

use fj_data::{Move, MoveCategory, Type};

use super::DamageRolls;
use crate::event::{ev, AttackCtx, EffectRef, EventSig};
use crate::py::{apply_modifier_half_down as amhd, round_half_down};
use crate::state::{ActiveMove, Battle, DamageMon, DamageRoll, MonRef, Stat, Subject};

#[cfg(test)]
#[path = "damage_tests.rs"]
mod tests;

// ---- 純関数 (jpoke の式を同順で) ------------------------------------------

/// `_calc_atk_type_modifier` の基礎値 (`core/damage.py:227-255`)。
/// `tera` は `active_tera_type` (テラ前は None)、`already_boosted` はステラで消費済みか。
pub(crate) fn stab_base(
    move_ty: Type,
    original_matches: bool,
    tera: Option<Type>,
    already_boosted: bool,
) -> i32 {
    match tera {
        None | Some(Type::None) => {
            if original_matches {
                6144
            } else {
                4096
            }
        }
        Some(Type::Stellar) => match (original_matches, already_boosted) {
            (true, true) => 6144,
            (true, false) => 8192,
            (false, true) => 4096,
            (false, false) => 4915,
        },
        Some(t) => {
            let tera_matches = t == move_ty;
            if tera_matches && original_matches {
                8192
            } else if tera_matches || original_matches {
                6144
            } else {
                4096
            }
        }
    }
}

/// `calc_def_type_modifier` の相性表部分 (`core/damage.py:281-298`)。
/// `ground_floating` は技がじめんのときのみ `Some(is_floating(def))`。
pub(crate) fn type_chart_modifier(
    move_ty: Type,
    def_types: &[Type],
    ground_floating: Option<bool>,
) -> i32 {
    let mut base: i64 = 4096;
    let grounded = ground_floating == Some(false);
    if ground_floating == Some(true) {
        base = 0;
    }
    for &t in def_types {
        // 浮いていないひこうにじめんは等倍 (`:292-293`)
        let rate = if grounded && t == Type::Flying {
            1.0
        } else {
            move_ty.effectiveness_against(t)
        };
        base = (base as f64 * rate) as i64;
    }
    base as i32
}

/// `_calc_final_power` の演算部 (`core/damage.py:342-349`)。
pub(crate) fn final_power_arith(base_power: i32, modifier: i32, tera_floor: bool) -> i32 {
    let mut p = amhd(base_power as i64, modifier as i64);
    if tera_floor {
        p = p.max(60);
    }
    p.max(1) as i32
}

/// `_calc_final_attack/_defense` の演算部 (`:412-418`, `:458-463`):
/// `max(1, amhd(int(stat * r), m))`。`r` は急所補正適用済みのランク倍率。
pub(crate) fn final_stat_arith(stat: i32, r: f64, modifier: i32) -> i32 {
    let scaled = (stat as f64 * r) as i64;
    amhd(scaled, modifier as i64).max(1) as i32
}

/// 最大乱数ダメージ (`core/damage.py:110-121`)。
pub(crate) fn max_damage(level: u8, power: i32, attack: i32, defense: i32, critical: bool) -> i64 {
    let level_factor = (level as f64 * 0.4 + 2.0) as i64;
    // Python: int*int*int / int は真の除算 (値は 2^53 未満なので f64 で一致)
    let num = level_factor * power as i64 * attack as i64;
    let base_damage = (num as f64 / defense as f64) as i64;
    let mut maxd = (base_damage as f64 / 50.0 + 2.0) as i64;
    if critical {
        maxd = round_half_down(maxd as f64 * 1.5);
    }
    maxd
}

/// 16 段階乱数と補正の適用 (`core/damage.py:146-169`)。
/// `mods` = [atk_type, def_type, burn, damage, protect]。
pub(crate) fn apply_rolls(maxd: i64, mods: [i32; 5]) -> DamageRolls {
    let floor_one = mods[1] as i64 * mods[3] as i64 > 0;
    let mut out = DamageRolls::new();
    for i in 0..16 {
        let mut d = maxd * (85 + i) / 100;
        for &m in &mods {
            d = amhd(d, m as i64);
        }
        if floor_one && d < 1 {
            d = 1;
        }
        out.push(d);
    }
    out
}

/// テラスタル威力 60 底上げの条件 (`core/damage.py:355-373`)。
pub(crate) fn tera_floor_applies(tera: Option<Type>, mv: &ActiveMove) -> bool {
    let tera = match tera {
        None | Some(Type::None) => return false,
        Some(t) => t,
    };
    if mv.ty != tera {
        return false;
    }
    let data = mv.id.data();
    if data.multi_hit.as_ref().map_or(1, |h| h.max) > 1 {
        return false;
    }
    data.priority < 1
}

/// 攻撃に使う実数値 (`core/damage.py:392-404`): (防御側の値を使うか, ステータス)。
pub(crate) fn attack_stat_source(mv: &ActiveMove) -> (bool, Stat) {
    if mv.id == Move::FoulPlay {
        (true, Stat::Atk)
    } else if mv.id == Move::BodyPress {
        (false, Stat::Def)
    } else if mv.category == MoveCategory::Physical {
        (false, Stat::Atk)
    } else {
        (false, Stat::Spa)
    }
}

/// ランク倍率の急所補正 (`:408-409` 攻撃側 `max(r,1)`, `:454-455` 防御側 `min(r,1)`)。
#[inline]
pub(crate) fn crit_rank(r: f64, critical: bool, attacking: bool) -> f64 {
    if !critical {
        r
    } else if attacking {
        if r < 1.0 {
            1.0
        } else {
            r
        }
    } else if r > 1.0 {
        1.0
    } else {
        r
    }
}

/// 乱数の平均 (`round_half_down`)。
pub(crate) fn average_roll(d: impl Iterator<Item = i64>) -> i64 {
    let (s, n) = d.fold((0, 0), |(s, n), x| (s + x, n + 1));
    round_half_down(s as f64 / n as f64)
}

#[inline]
fn stellar_bit(t: Type) -> u32 {
    1u32 << (t as u32)
}

impl Battle {
    /// `DamageCalculator.reset_monitor_attributes` (`core/damage.py:40`)。
    pub fn reset_damage_monitor(&mut self) {
        self.dmg = DamageMon::default();
    }
    /// `DamageCalculator.calc_damages` (`core/damage.py:73-171`)。ctx は内部で新規生成 (§1.8)。
    pub fn calc_damages(
        &mut self,
        att: MonRef,
        def: MonRef,
        mv: &ActiveMove,
        critical: bool,
    ) -> DamageRolls {
        self.reset_damage_monitor();
        if !matches!(mv.base_power, Some(p) if p != 0) {
            let mut z = DamageRolls::new();
            z.push(0);
            return z;
        }
        let mut ctx = AttackCtx::new(att, Some(def), mv.clone());
        ctx.critical = critical;

        let power = self.calc_final_power_ctx(&mut ctx);
        let attack = self.calc_final_attack(&mut ctx);
        let defense = self.calc_final_defense(&mut ctx);
        let level = self.mon(att).level;
        let maxd = max_damage(level, power, attack, defense, ctx.critical);

        let m_atk_type = self.calc_atk_type_modifier(&mut ctx);
        self.dmg.atk_type_modifier = Some(m_atk_type);
        let m_def_type = self.calc_def_type_modifier(&mut ctx);
        self.dmg.def_type_modifier = Some(m_def_type);
        let m_burn = self.emit::<ev::OnCalcBurnModifier>(&mut ctx, 4096);
        self.dmg.burn_modifier = Some(m_burn);
        let m_damage = self.emit::<ev::OnCalcDamageModifier>(&mut ctx, 4096);
        self.dmg.damage_modifier = Some(m_damage);
        let m_protect = self.emit::<ev::OnCalcProtectModifier>(&mut ctx, 4096);
        self.dmg.protect_modifier = Some(m_protect);

        apply_rolls(maxd, [m_atk_type, m_def_type, m_burn, m_damage, m_protect])
    }
    /// `DamageCalculator.roll_damage` (`core/damage.py:173-211`)。damage_roll==Normal のときのみ random() 1 回。
    pub fn roll_damage(
        &mut self,
        att: MonRef,
        def: MonRef,
        mv: &ActiveMove,
        critical: bool,
    ) -> i64 {
        let d = self.calc_damages(att, def, mv, critical);
        let n = d.len();
        match self.opt.damage_roll {
            DamageRoll::Average => average_roll(d.iter().copied()),
            DamageRoll::Max => *d.iter().max().unwrap(),
            DamageRoll::Min => *d.iter().min().unwrap(),
            DamageRoll::Normal => {
                let idx = ((self.rng().random() * n as f64) as usize).min(n - 1);
                d[idx]
            }
        }
    }
    /// `_calc_atk_type_modifier` (`core/damage.py:213-257`)。
    pub fn calc_atk_type_modifier(&mut self, ctx: &mut AttackCtx) -> i32 {
        let ty = ctx.mv.ty;
        let m = self.mon(ctx.attacker);
        let original_matches = m.types_before_tera().contains(&ty);
        let tera = m.active_tera_type();
        let already_boosted = m.mem_battle.stellar_boosted_types & stellar_bit(ty) != 0;
        let base = stab_base(ty, original_matches, tera, already_boosted);
        self.emit::<ev::OnCalcAtkTypeModifier>(ctx, base)
    }
    /// `calc_def_type_modifier` (`core/damage.py:259-300`)。move_exec のタイプ無効判定でも呼ぶ。
    pub fn calc_def_type_modifier(&mut self, ctx: &mut AttackCtx) -> i32 {
        let def = ctx
            .defender
            .expect("calc_def_type_modifier: defender is None");
        let ty = ctx.mv.ty;
        if ty == Type::Stellar && self.mon(def).is_terastallized {
            return self.emit::<ev::OnCalcDefTypeModifier>(ctx, 8192);
        }
        let floating = if ty == Type::Ground {
            Some(self.is_floating(def))
        } else {
            None
        };
        let types = self.mon(def).types();
        let base = type_chart_modifier(ty, &types, floating);
        self.emit::<ev::OnCalcDefTypeModifier>(ctx, base)
    }
    /// `calc_final_power` (`core/damage.py:302-326`, 公開版)。
    /// jpoke は critical 引数を持たない (ctx.critical=False)。呼び出し側は通常 false を渡す。
    pub fn calc_final_power(
        &mut self,
        att: MonRef,
        def: MonRef,
        mv: &ActiveMove,
        critical: bool,
    ) -> i32 {
        self.reset_damage_monitor();
        if !matches!(mv.base_power, Some(p) if p != 0) {
            return 0;
        }
        let mut ctx = AttackCtx::new(att, Some(def), mv.clone());
        ctx.critical = critical;
        self.calc_final_power_ctx(&mut ctx)
    }
    /// `_calc_final_power` (`core/damage.py:327-353`)。
    pub fn calc_final_power_ctx(&mut self, ctx: &mut AttackCtx) -> i32 {
        let power = ctx.mv.base_power.expect("威力を持たない技のダメージ計算");
        let m = self.emit::<ev::OnCalcPowerModifier>(ctx, 4096);
        let floor = self.can_apply_terastal_power_floor(ctx);
        let p = final_power_arith(power, m, floor);
        self.dmg.final_power = Some(p);
        self.dmg.power_modifier = Some(m);
        p
    }
    /// `_can_apply_terastal_power_floor` (`core/damage.py:355-373`)。
    pub fn can_apply_terastal_power_floor(&self, ctx: &AttackCtx) -> bool {
        tera_floor_applies(self.mon(ctx.attacker).active_tera_type(), &ctx.mv)
    }
    /// `_calc_final_attack` (`core/damage.py:375-423`)。
    pub fn calc_final_attack(&mut self, ctx: &mut AttackCtx) -> i32 {
        let def = ctx.defender.expect("calc_final_attack: defender is None");
        let (use_def, stat) = attack_stat_source(&ctx.mv);
        let src = self.mon(if use_def { def } else { ctx.attacker });
        let (stat_val, r) = (src.stats[stat as usize], src.rank_modifier(stat));
        let r = self.emit::<ev::OnCalcAtkRankModifier>(ctx, r);
        let r = crit_rank(r, ctx.critical, true);
        let m = self.emit::<ev::OnCalcAtkModifier>(ctx, 4096);
        let a = final_stat_arith(stat_val as i32, r, m);
        self.dmg.atk_modifier = Some(m);
        self.dmg.final_attack = Some(a);
        a
    }
    /// `_calc_final_defense` (`core/damage.py:425-468`)。
    pub fn calc_final_defense(&mut self, ctx: &mut AttackCtx) -> i32 {
        let def = ctx.defender.expect("calc_final_defense: defender is None");
        let stat = if self.deals_physical_damage(ctx.attacker, &ctx.mv) {
            Stat::Def
        } else {
            Stat::Spd
        };
        let d = self.mon(def);
        let (stat_val, r) = (d.stats[stat as usize], d.rank_modifier(stat));
        let r = self.emit::<ev::OnCalcDefRankModifier>(ctx, r);
        let r = crit_rank(r, ctx.critical, false);
        let m = self.emit::<ev::OnCalcDefModifier>(ctx, 4096);
        let v = final_stat_arith(stat_val as i32, r, m);
        self.dmg.def_modifier = Some(m);
        self.dmg.final_defense = Some(v);
        v
    }

    // ---- 外部問い合わせ (Battle 公開 API, §3.7) --------------------------

    /// `_prepare_move_for_query` (`core/battle.py:1791-1832`): 関連イベントのハンドラも技ハンドラも無ければ素通し。
    /// そうでなければ技を一時登録 → ON_SETUP_MOVE → type(data.type 基準) → category(現在値基準) → base_power
    /// → `f` → ON_TEARDOWN_MOVE → 解除。一時技 (slot=None) なので reset はコピーを捨てるだけ。
    fn with_query_move<R>(
        &mut self,
        att: MonRef,
        def: MonRef,
        mv: Move,
        f: impl FnOnce(&mut Battle, &ActiveMove) -> R,
    ) -> R {
        let am = ActiveMove::temp(mv, false);
        let relevant = [
            ev::OnModifyMoveType::ID,
            ev::OnModifyMoveCategory::ID,
            ev::OnModifyBasePower::ID,
            ev::OnSetupMove::ID,
        ];
        if mv.data().handlers.is_empty() && !relevant.iter().any(|&e| self.reg.has_any(e)) {
            return f(self, &am);
        }
        let mut ctx = AttackCtx::new(att, Some(def), am);
        self.register_effect(EffectRef::Move(mv), true, Subject::Mon(att));
        self.emit::<ev::OnSetupMove>(&mut ctx, ());
        let data_ty = mv.data().type_;
        ctx.mv.ty = self.emit::<ev::OnModifyMoveType>(&mut ctx, data_ty);
        let cat = ctx.mv.category;
        ctx.mv.category = self.emit::<ev::OnModifyMoveCategory>(&mut ctx, cat);
        ctx.mv.base_power = self.resolve_base_power(&mut ctx);
        let prepared = ctx.mv.clone();
        let r = f(self, &prepared);
        self.emit::<ev::OnTeardownMove>(&mut ctx, ());
        self.unregister_effect(EffectRef::Move(mv), Subject::Mon(att));
        r
    }

    /// `Battle.calc_damages(attacker, defender, move)` (`core/battle.py:1702`) — `_prepare_move_for_query` (`:1791-1832`) 経由。
    pub fn query_calc_damages(
        &mut self,
        att: MonRef,
        def: MonRef,
        mv: Move,
        critical: bool,
    ) -> DamageRolls {
        self.with_query_move(att, def, mv, |b, m| b.calc_damages(att, def, m, critical))
    }
    /// `query_calc_damages` の fallible 版 (PyO3 用)。攻撃側が場に居なければ実行前に `Err`
    /// (jpoke は `foe(attacker)` の ValueError。fj の `foe` は panic で、技ハンドラ登録の途中で盤面が壊れる)。
    /// 攻撃側が場に居なければ技・持ち物によらず Err (jpoke 2026-12-21 以降の `ValueError` と同じ契約・文言)。
    pub fn try_query_calc_damages(
        &mut self,
        att: MonRef,
        def: MonRef,
        mv: Move,
        critical: bool,
    ) -> Result<DamageRolls, String> {
        if !self.is_active(att) {
            return Err(format!(
                "{} は場に出ていないため、ダメージを計算できません。",
                self.mon(att).name().name()
            ));
        }
        Ok(self.query_calc_damages(att, def, mv, critical))
    }
    /// `Battle.roll_damage` (`core/battle.py:1676`)。
    pub fn query_roll_damage(&mut self, att: MonRef, def: MonRef, mv: Move, critical: bool) -> i64 {
        self.with_query_move(att, def, mv, |b, m| b.roll_damage(att, def, m, critical))
    }
    /// `Battle.calc_move_base_power` (`core/battle.py:1730`)。
    pub fn query_move_base_power(&mut self, att: MonRef, def: MonRef, mv: Move) -> i32 {
        self.with_query_move(att, def, mv, |_, m| m.base_power.unwrap_or(0))
    }
    /// `Battle.calc_move_power` (`core/battle.py:1760`)。
    pub fn query_move_power(&mut self, att: MonRef, def: MonRef, mv: Move) -> i32 {
        self.with_query_move(att, def, mv, |b, m| b.calc_final_power(att, def, m, false))
    }
}
