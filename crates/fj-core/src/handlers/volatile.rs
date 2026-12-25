//! jpoke `handlers/volatile.py` のハンドラ (DESIGN §6)。所有: H-vf。
//!
//! jpoke のモジュール内ヘルパ (`tick_volatile` / `remove_volatile` / `can_hit_hidden_target` / `restrict_commands` /
//! `_run_protect`) は非公開関数 (`pub fn` は gen_core が移植済み判定に使うため)。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

// ---------------------------------------------------------------------------
// モジュール内ヘルパ (jpoke `handlers/volatile.py:20-155, 1262-1332`)
// ---------------------------------------------------------------------------

/// `HIDDEN_MOVE_ALLOWED_MOVES` (`:20`)。マグニチュードは fj-data に無い (jpoke MOVES 未実装) ので省略。
fn hidden_move_allowed(v: Volatile, mv: Move) -> bool {
    match v {
        Volatile::Dig => matches!(mv, Move::Earthquake),
        Volatile::Fly => matches!(
            mv,
            Move::Gust | Move::Twister | Move::Thunder | Move::Hurricane | Move::SmackDown
        ),
        Volatile::Dive => matches!(mv, Move::Surf | Move::Whirlpool),
        _ => false,
    }
}

/// `tick_volatile` (`:48`): `ctx.source or ctx.attacker` の揮発状態を 1 減らす。
fn tick(b: &mut Battle, mon: MonRef, v: Volatile) {
    b.tick_volatile(mon, v);
}

/// `remove_volatile` (`:64`)。
fn remove(b: &mut Battle, mon: MonRef, v: Volatile) {
    b.remove_volatile(mon, v, ReasonStr::Empty);
}

fn src(c: &EventCtx) -> MonRef {
    c.source.expect("volatile handler: ctx.source が無い")
}

/// `can_hit_hidden_target` (`:99`, ON_TRY_MOVE_1)。
fn can_hit_hidden_target(b: &mut Battle, c: &mut AttackCtx, v: bool, vol: Volatile) -> HR<bool> {
    if c.mv.id.data().target != MoveTarget::Foe {
        return HR::cont(v);
    }
    if c.mv.id == Move::Curse && !b.mon(c.attacker).has_type(Type::Ghost) {
        return HR::cont(v);
    }
    if b.mon(c.attacker).ability.name() == Ability::NoGuard
        || b.mon(def(c)).ability.name() == Ability::NoGuard
    {
        return HR::cont(v);
    }
    if !hidden_move_allowed(vol, c.mv.id) {
        let p = Payload::Failure {
            mv: Some(c.mv.id),
            reason: ReasonStr::Empty,
        };
        b.log(LogSrc::Mon(c.attacker), LogCode::MoveMissed, p);
        c.missed_hidden_target = true;
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `restrict_commands` (`:139`): 揮発状態 `name` の固定技 (と交代) のみ残す。
fn restrict_commands(b: &Battle, c: &EventCtx, v: CmdList, name: Volatile) -> HR<CmdList> {
    let m = b.mon(src(c));
    let fixed = m
        .get_volatile(name)
        .expect("restrict_commands: 揮発状態が無い")
        .move_name;
    let out = v
        .into_iter()
        .filter(|cmd| {
            cmd.is_switch() || (cmd.is_move() && Some(m.moves[cmd.index() as usize].id) == fixed)
        })
        .collect();
    HR::cont(out)
}

/// 技コマンドのうち `pred(slot)` が真のものを除く (いちゃもん・かなしばり等の共通形)。
fn filter_move_commands(
    b: &Battle,
    c: &EventCtx,
    v: CmdList,
    exclude: impl Fn(&crate::state::MoveSlot) -> bool,
) -> HR<CmdList> {
    let m = b.mon(src(c));
    let out = v
        .into_iter()
        .filter(|cmd| !cmd.is_move() || !exclude(&m.moves[cmd.index() as usize]))
        .collect();
    HR::cont(out)
}

/// `ACTION_BLOCKED` (FailureLogPayload(move, display_reason)) を記録して停止。
fn block_action(b: &mut Battle, c: &AttackCtx, reason: ReasonStr) -> HR<bool> {
    let p = Payload::Failure {
        mv: Some(c.mv.id),
        reason,
    };
    b.log(LogSrc::Mon(c.attacker), LogCode::ActionBlocked, p);
    HR::stop(false)
}

/// `_run_protect` のオプション引数 (`:1278`)。
#[derive(Default)]
struct ProtectOpts {
    stats_change_on_contact: Option<&'static [(Stat, i8)]>,
    ailment_on_contact: Option<Ailment>,
    chip_on_contact: Option<f64>,
    /// jpoke `protect_non_attack=False` (既定 false = 変化技も防ぐ)。
    attack_only: bool,
    is_blocked: Option<bool>,
}

/// `is_blocked_by_protect` (`model/move.py:130`)。
fn is_blocked_by_protect(mv: &ActiveMove) -> bool {
    mv.id.data().target == MoveTarget::Foe && !mv.has_flag(MoveFlag::Unprotectable)
}

/// `is_blocked_by_wide_guard` (`model/move.py:142`)。
fn is_blocked_by_wide_guard(mv: &ActiveMove) -> bool {
    mv.has_flag(MoveFlag::Spread) && !mv.has_flag(MoveFlag::Unprotectable)
}

/// `_run_protect` (`:1278`): まもる系の共通骨格 (ON_TRY_MOVE_1)。
fn run_protect(b: &mut Battle, c: &mut AttackCtx, v: bool, o: ProtectOpts) -> HR<bool> {
    let is_blocked = o.is_blocked.unwrap_or_else(|| is_blocked_by_protect(&c.mv));
    // `_is_protect_candidate` (`:1262`)
    if !((!o.attack_only || c.mv.is_attack()) && is_blocked) {
        return HR::cont(v);
    }
    let d = def(c);
    if !b.emit::<ev::OnCheckProtect>(c, true) {
        let p = Payload::MoveAction {
            mv: Some(c.mv.id),
            value: None,
            reason: ReasonStr::Empty,
        };
        b.log(LogSrc::Mon(d), LogCode::ProtectFailed, p);
        return HR::cont(v);
    }
    let p = Payload::MoveAction {
        mv: Some(c.mv.id),
        value: None,
        reason: ReasonStr::Empty,
    };
    b.log(LogSrc::Mon(d), LogCode::ProtectSucceeded, p);

    if b.is_contact_reaction(c) {
        let att = c.attacker;
        if let Some(st) = o.stats_change_on_contact {
            b.modify_stats(att, st, c.defender, StatReason::None);
        }
        if let Some(a) = o.ailment_on_contact {
            let opts = AilmentOpts {
                source: c.defender,
                ..Default::default()
            };
            b.apply_ailment(att, a, opts);
        }
        if let Some(r) = o.chip_on_contact {
            b.modify_hp(att, HpDelta::Ratio(-r), None, HpReason::None);
        }
    }
    c.blocked_by_protect = true;
    HR::stop(false)
}

/// ターン終了時の 1/16 回復 (アクアリング / ねをはる 共通, `:157`, `:1121`)。
fn self_heal_sixteenth(b: &mut Battle, c: &mut EventCtx) -> HR<()> {
    let mon = src(c);
    let heal = (b.mon(mon).max_hp() as i32 / 16).max(1);
    let heal = b.emit::<ev::OnCalcDrain>(c, heal);
    b.modify_hp(mon, HpDelta::Value(heal), Some(mon), HpReason::None);
    HR::cont(())
}

// ---------------------------------------------------------------------------
// ハンドラ (五十音順, jpoke と同順)
// ---------------------------------------------------------------------------

/// `check_trapped_not_ghost` (`handlers/volatile.py:43`, ON_CHECK_TRAPPED)。
pub fn check_trapped_not_ghost(b: &mut Battle, c: &mut EventCtx, _v: bool) -> HR<bool> {
    HR::cont(c.source.is_some_and(|s| !b.mon(s).has_type(Type::Ghost)))
}

/// `force_command` (`:86`, ON_MODIFY_COMMAND_OPTIONS)。
pub fn force_command(_b: &mut Battle, _c: &mut EventCtx, _v: CmdList) -> HR<CmdList> {
    HR::stop([Command::Forced].into_iter().collect())
}

/// `アクアリング_self_heal` (`:157`, ON_TURN_END)。
pub fn アクアリング_self_heal(b: &mut Battle, c: &mut EventCtx, _v: ()) -> HR<()> {
    self_heal_sixteenth(b, c)
}

/// `あなをほる_boost_power` (`:165`, ON_CALC_POWER_MODIFIER)。マグニチュードは未実装技。
pub fn あなをほる_boost_power(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    HR::cont(if c.mv.id == Move::Earthquake {
        v * 2
    } else {
        v
    })
}

/// `あなをほる_can_hit_hidden_target` (`:172`, ON_TRY_MOVE_1)。
pub fn あなをほる_can_hit_hidden_target(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    can_hit_hidden_target(b, c, v, Volatile::Dig)
}

/// `あなをほる_remove_volatile` (`:177`, ON_MOVE_END)。
pub fn あなをほる_remove_volatile(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    remove(b, c.attacker, Volatile::Dig);
    HR::cont(v)
}

/// `あばれる_tick` (`:182`, ON_HIT): 0 になったら [R] こんらん (randint)。
pub fn あばれる_tick(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    tick(b, mon, Volatile::Thrash);
    if !b.mon(mon).has_volatile(Volatile::Thrash) {
        b.apply_confusion(Some(mon), None);
    }
    HR::cont(v)
}

/// `あめまみれ_turn_end` (`:209`, ON_TURN_END)。S-1 → tick。
pub fn あめまみれ_turn_end(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = src(c);
    b.modify_stats(mon, &[(Stat::Spe, -1)], Some(mon), StatReason::SyrupBomb);
    tick(b, mon, Volatile::SyrupBomb);
    HR::cont(v)
}

/// `アンコール_modify_move` (`:229`, ON_MODIFY_MOVE)。
pub fn アンコール_modify_move(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<ActiveMove>,
) -> HR<Option<ActiveMove>> {
    if b.is_nested_move_execution() {
        return HR::cont(v);
    }
    let att = c.attacker;
    let m = b.mon(att);
    let name = m
        .get_volatile(Volatile::Encore)
        .expect("アンコール_modify_move: アンコールが無い")
        .move_name;
    let mv = name
        .and_then(|n| m.find_move(n))
        .map(|i| ActiveMove::from_slot(att, i, &m.moves[i as usize]));
    HR::cont(mv)
}

/// `アンコール_restrict_commands` (`:257`, ON_MODIFY_COMMAND_OPTIONS)。
pub fn アンコール_restrict_commands(
    b: &mut Battle,
    c: &mut EventCtx,
    v: CmdList,
) -> HR<CmdList> {
    restrict_commands(b, c, v, Volatile::Encore)
}

/// `アンコール_tick_volatile` (`:261`, ON_TURN_END)。
pub fn アンコール_tick_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick(b, src(c), Volatile::Encore);
    HR::cont(v)
}

/// `いちゃもん_modify_command_options` (`:265`)。
pub fn いちゃもん_modify_command_options(
    b: &mut Battle,
    c: &mut EventCtx,
    v: CmdList,
) -> HR<CmdList> {
    let last = b
        .mon(src(c))
        .get_volatile(Volatile::Torment)
        .expect("いちゃもん: 揮発状態が無い")
        .move_name;
    filter_move_commands(b, c, v, |s| Some(s.id) == last)
}

/// `うちおとす_check_floating` (`:288`, ON_CHECK_FLOATING)。
pub fn うちおとす_check_floating(_b: &mut Battle, _c: &mut EventCtx, _v: bool) -> HR<bool> {
    HR::stop(false)
}

/// `エレクトロビーム_remove_volatile` (`:302`, ON_MOVE_END)。
pub fn エレクトロビーム_remove_volatile(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: (),
) -> HR<()> {
    remove(b, c.attacker, Volatile::ElectroShot);
    HR::cont(v)
}

/// `おんねん_deplete_attacking_move_pp` (`:307`, ON_MOVE_KO)。
pub fn おんねん_deplete_attacking_move_pp(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let pp = b.active_move_pp(&c.mv);
    if pp == 0 || c.mv.has_flag(MoveFlag::NonOnnen) {
        return HR::cont(v);
    }
    b.set_active_move_pp(&mut c.mv, 0);
    let p = Payload::MoveAction {
        mv: Some(c.mv.id),
        value: Some(pp as i32),
        reason: ReasonStr::Volatile(Volatile::Grudge),
    };
    b.log(LogSrc::Mon(c.attacker), LogCode::PpConsumed, p);
    HR::cont(v)
}

/// `おんねん_remove_volatile` (`:334`, ON_TRY_ACTION)。
pub fn おんねん_remove_volatile(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    remove(b, c.attacker, Volatile::Grudge);
    HR::cont(v)
}

/// `かいふくふうじ_block_heal` (`:338`, ON_MODIFY_HEAL)。
pub fn かいふくふうじ_block_heal(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    if matches!(c.hp_reason, HpReason::PainSplit | HpReason::BenchHeal) || v <= 0 {
        return HR::cont(v);
    }
    let p = Payload::Failure {
        mv: None,
        reason: ReasonStr::Volatile(Volatile::HealBlock),
    };
    let t = c.target.expect("かいふくふうじ_block_heal: target が無い");
    b.log(LogSrc::Mon(t), LogCode::HealBlocked, p);
    HR::cont(0)
}

/// `かいふくふうじ_modify_command_options` (`:364`)。
pub fn かいふくふうじ_modify_command_options(
    b: &mut Battle,
    c: &mut EventCtx,
    v: CmdList,
) -> HR<CmdList> {
    filter_move_commands(b, c, v, |s| s.id.data().has_flag(MoveFlag::Heal))
}

/// `かいふくふうじ_tick_volatile` (`:389`, ON_TURN_END)。
pub fn かいふくふうじ_tick_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick(b, src(c), Volatile::HealBlock);
    HR::cont(v)
}

/// `かいふくふうじ_try_action` (`:393`, ON_TRY_ACTION)。
pub fn かいふくふうじ_try_action(b: &mut Battle, c: &mut AttackCtx, _v: bool) -> HR<bool> {
    if c.mv.has_flag(MoveFlag::Heal) {
        return block_action(b, c, ReasonStr::Volatile(Volatile::HealBlock));
    }
    HR::cont(true)
}

/// `かえんのまもり_protect` (`:417`, ON_TRY_MOVE_1)。
pub fn かえんのまもり_protect(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let o = ProtectOpts {
        ailment_on_contact: Some(Ailment::Burn),
        attack_only: true,
        ..Default::default()
    };
    run_protect(b, c, v, o)
}

/// `かえんのまもり_remove_volatile` (`:422`, ON_TURN_END)。
pub fn かえんのまもり_remove_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    remove(b, src(c), Volatile::BurningBulwark);
    HR::cont(v)
}

/// `かなしばり_modify_command_options` (`:426`)。
pub fn かなしばり_modify_command_options(
    b: &mut Battle,
    c: &mut EventCtx,
    v: CmdList,
) -> HR<CmdList> {
    let forbidden = b
        .mon(src(c))
        .get_volatile(Volatile::Disable)
        .expect("かなしばり: 揮発状態が無い")
        .move_name;
    filter_move_commands(b, c, v, |s| Some(s.id) == forbidden)
}

/// `かなしばり_tick_volatile` (`:448`, ON_TURN_END)。
pub fn かなしばり_tick_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick(b, src(c), Volatile::Disable);
    HR::cont(v)
}

/// `かなしばり_try_action` (`:452`, ON_TRY_ACTION)。
pub fn かなしばり_try_action(b: &mut Battle, c: &mut AttackCtx, _v: bool) -> HR<bool> {
    let forbidden = b
        .mon(c.attacker)
        .get_volatile(Volatile::Disable)
        .expect("かなしばり: 揮発状態が無い")
        .move_name;
    if Some(c.mv.id) == forbidden {
        return block_action(b, c, ReasonStr::Volatile(Volatile::Disable));
    }
    HR::cont(true)
}

/// `きゅうしょアップ_boost_critical_rank` (`:473`, ON_CALC_CRITICAL_RANK)。
pub fn きゅうしょアップ_boost_critical_rank(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    let n = b
        .mon(c.attacker)
        .get_volatile(Volatile::CritUp)
        .and_then(|x| x.count)
        .expect("きゅうしょアップ: count が無い");
    HR::cont(v + n as i32)
}

/// `きょけんとつげき_double_damage` (`:488`, ON_CALC_DAMAGE_MODIFIER)。
pub fn きょけんとつげき_double_damage(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    HR::cont(apply_fixed_modifier(v as i64, 8192) as i32)
}

/// `きょけんとつげき_guaranteed_hit` (`:496`, ON_MODIFY_ACCURACY)。
pub fn きょけんとつげき_guaranteed_hit(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    _v: Option<i32>,
) -> HR<Option<i32>> {
    HR::stop(None)
}

/// `きょけんとつげき_remove` (`:501`, ON_TRY_ACTION)。
pub fn きょけんとつげき_remove(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    remove(b, c.attacker, Volatile::GlaiveRush);
    HR::cont(v)
}

/// `キングシールド_protect` (`:506`, ON_TRY_MOVE_1)。
pub fn キングシールド_protect(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let o = ProtectOpts {
        stats_change_on_contact: Some(&[(Stat::Atk, -1)]),
        attack_only: true,
        ..Default::default()
    };
    run_protect(b, c, v, o)
}

/// `キングシールド_remove_volatile` (`:511`, ON_TURN_END)。
pub fn キングシールド_remove_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    remove(b, src(c), Volatile::KingsShield);
    HR::cont(v)
}

/// `くちばしキャノン_burn_on_contact` (`:515`, ON_DAMAGE_HIT)。
pub fn くちばしキャノン_burn_on_contact(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if b.is_contact_reaction(c) {
        let opts = AilmentOpts {
            source: c.defender,
            ..Default::default()
        };
        b.apply_ailment(c.attacker, Ailment::Burn, opts);
    }
    HR::cont(v)
}

/// `くちばしキャノン_end_heating` (`:526`, ON_TRY_ACTION)。
pub fn くちばしキャノン_end_heating__ON_TRY_ACTION(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    remove(b, c.attacker, Volatile::BeakBlast);
    HR::cont(v)
}

/// `くちばしキャノン_end_heating` (`:526`, ON_TURN_END)。
pub fn くちばしキャノン_end_heating__ON_TURN_END(
    b: &mut Battle,
    c: &mut EventCtx,
    v: (),
) -> HR<()> {
    remove(b, src(c), Volatile::BeakBlast);
    HR::cont(v)
}

/// `こだわり_restrict_commands` (`:537`)。持ち物が無効の間は、固定を残したまま制限しない。
pub fn こだわり_restrict_commands(b: &mut Battle, c: &mut EventCtx, v: CmdList) -> HR<CmdList> {
    if !b.mon(src(c)).item.enabled() {
        return HR::cont(v);
    }
    restrict_commands(b, c, v, Volatile::ChoiceLock)
}

/// `こらえる_endure` (`:541`, ON_MODIFY_MOVE_DAMAGE)。
pub fn こらえる_endure(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mon = def(c);
    let hp = b.mon(mon).hp as i32;
    let mut v = v;
    if v >= hp {
        if hp <= 1 {
            b.mon_mut(mon).mem_turn.hits_taken += 1;
        }
        v = hp - 1;
    }
    HR::cont(v)
}

/// `こらえる_remove_volatile` (`:556`, ON_TURN_END)。
pub fn こらえる_remove_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    remove(b, src(c), Volatile::Endure);
    HR::cont(v)
}

/// `ころがる_boost_power` (`:560`, ON_MODIFY_BASE_POWER)。
pub fn ころがる_boost_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if let Some(st) = b.mon(c.attacker).get_volatile(Volatile::Rollout) {
        let n = st.count.expect("ころがる: count が無い");
        let v = v.expect("ころがる: 基礎威力が None");
        return HR::cont(Some(v * 2i32.pow(n as u32)));
    }
    HR::cont(v)
}

/// `ころがる_check_interrupt` (`:573`, ON_TURN_END)。
pub fn ころがる_check_interrupt(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = src(c);
    if b.mon(mon).mem_switch.failed_or_immobile {
        b.remove_volatile(mon, Volatile::Rollout, ReasonStr::Static("ミス・行動失敗"));
    }
    HR::cont(v)
}

/// `こんらん_try_action` (`:585`, ON_TRY_ACTION): tick → [R] random() < 1/3 → 自傷 (ダメージ乱数 [R])。
pub fn こんらん_try_action(b: &mut Battle, c: &mut AttackCtx, _v: bool) -> HR<bool> {
    let mon = c.attacker;
    tick(b, mon, Volatile::Confusion);
    if !b.mon(mon).has_volatile(Volatile::Confusion) {
        return HR::cont(true);
    }
    let confused = match b.test.trigger_volatile {
        Some(t) => t,
        None => b.event_chance(crate::state::Event::Confusion, mon, 1.0 / 3.0),
    };
    if !confused {
        return HR::cont(true);
    }
    let mv = ActiveMove::temp(Move::ConfusionSelfHit, false);
    let damage = b.roll_damage(mon, mon, &mv, false);
    let p = Payload::Failure {
        mv: Some(c.mv.id),
        reason: ReasonStr::Volatile(Volatile::Confusion),
    };
    b.log(LogSrc::Mon(mon), LogCode::ActionBlocked, p);
    b.modify_hp(
        mon,
        HpDelta::Value(-(damage as i32)),
        None,
        HpReason::SelfAttack,
    );
    HR::stop(false)
}

/// `コールドフレア_remove_volatile` (`:632`, ON_MOVE_END)。
pub fn コールドフレア_remove_volatile(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    remove(b, c.attacker, Volatile::IceBurn);
    HR::cont(v)
}

/// `ゴッドバード_remove_volatile` (`:637`, ON_MOVE_END)。
pub fn ゴッドバード_remove_volatile(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    remove(b, c.attacker, Volatile::SkyAttack);
    HR::cont(v)
}

/// `さわぐ_apply_to_new_opponent` (`:642`, ON_SWITCH_IN)。
pub fn さわぐ_apply_to_new_opponent(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let new_mon = src(c);
    let holder = b.foe(new_mon);
    let count = b
        .mon(holder)
        .get_volatile(Volatile::Uproar)
        .expect("さわぐ: 揮発状態が無い")
        .count;
    let init = VolatileInit {
        count,
        ..Default::default()
    };
    b.apply_volatile(new_mon, Volatile::UproarState, init);
    HR::cont(v)
}

/// `さわぐ_prevent_sleep` (`:659`, ON_BEFORE_APPLY_AILMENT)。
pub fn さわぐ_prevent_sleep(b: &mut Battle, c: &mut EventCtx, v: Ailment) -> HR<Ailment> {
    if v == Ailment::Sleep {
        let t = c.target.expect("さわぐ_prevent_sleep: target が無い");
        let p = Payload::Ailment {
            ailment: v,
            source: None,
            reason: ReasonStr::Volatile(Volatile::Uproar),
        };
        b.log(LogSrc::Mon(t), LogCode::AilmentPrevented, p);
        return HR::stop(Ailment::None);
    }
    HR::cont(v)
}

/// `さわぐ_remove_さわがしい` (`:680`, ON_VOLATILE_END)。
pub fn さわぐ_remove_さわがしい(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    if v != Volatile::Uproar {
        return HR::cont(v);
    }
    let foe = b.foe(src(c));
    remove(b, foe, Volatile::UproarState);
    HR::cont(v)
}

/// `さわぐ_start` (`:695`, ON_VOLATILE_START)。jpoke は値を True に置き換えるが、同じチェーンの他ハンドラ
/// (ふくつのこころ・メンタルハーブ等) は「さわぐ」でも True でも不一致なので値は素通しで同値。
pub fn さわぐ_start(b: &mut Battle, c: &mut EventCtx, v: Volatile) -> HR<Volatile> {
    let me = src(c);
    let foe = b.foe(me);
    let count = b
        .mon(me)
        .get_volatile(Volatile::Uproar)
        .expect("さわぐ: 揮発状態が無い")
        .count;
    let init = VolatileInit {
        count,
        ..Default::default()
    };
    b.apply_volatile(foe, Volatile::UproarState, init);
    for mon in b.actives() {
        if b.mon(mon).fainted() {
            continue;
        }
        if b.mon(mon).has_ailment(&[Ailment::Sleep]) {
            b.remove_ailment(mon);
        }
    }
    HR::cont(v)
}

/// `さわぐ_tick_volatile` (`:716`, ON_TURN_END)。
pub fn さわぐ_tick_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick(b, src(c), Volatile::Uproar);
    HR::cont(v)
}

/// `しおづけ_damage` (`:720`, ON_TURN_END)。
pub fn しおづけ_damage(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = src(c);
    let mut r = -1.0 / 16.0;
    if b.mon(mon).has_type(Type::Water) || b.mon(mon).has_type(Type::Steel) {
        r *= 2.0;
    }
    b.modify_hp(mon, HpDelta::Ratio(r), None, HpReason::None);
    HR::cont(v)
}

/// `シャドーダイブ_can_hit_hidden_target` (`:743`, ON_TRY_MOVE_1)。
pub fn シャドーダイブ_can_hit_hidden_target(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    can_hit_hidden_target(b, c, v, Volatile::ShadowForce)
}

/// `シャドーダイブ_remove_volatile` (`:748`, ON_MOVE_END)。
pub fn シャドーダイブ_remove_volatile(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    remove(b, c.attacker, Volatile::ShadowForce);
    HR::cont(v)
}

/// `じごくづき_restrict_commands` (`:753`)。
pub fn じごくづき_restrict_commands(
    b: &mut Battle,
    c: &mut EventCtx,
    v: CmdList,
) -> HR<CmdList> {
    filter_move_commands(b, c, v, |s| s.id.data().has_flag(MoveFlag::Sound))
}

/// `じごくづき_tick_volatile` (`:774`, ON_TURN_END)。
pub fn じごくづき_tick_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick(b, src(c), Volatile::ThroatChop);
    HR::cont(v)
}

/// `じごくづき_try_action` (`:778`, ON_TRY_ACTION)。
pub fn じごくづき_try_action(b: &mut Battle, c: &mut AttackCtx, _v: bool) -> HR<bool> {
    if c.mv.has_flag(MoveFlag::Sound) {
        return block_action(b, c, ReasonStr::Volatile(Volatile::ThroatChop));
    }
    HR::cont(true)
}

/// `じゅうでん_boost_electric` (`:789`, ON_CALC_POWER_MODIFIER)。
pub fn じゅうでん_boost_electric(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if c.mv.ty == Type::Electric {
        v *= 2;
        remove(b, c.attacker, Volatile::Charge);
    }
    HR::cont(v)
}

/// `スレッドトラップ_protect` (`:806`, ON_TRY_MOVE_1)。
pub fn スレッドトラップ_protect(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let o = ProtectOpts {
        stats_change_on_contact: Some(&[(Stat::Spe, -1)]),
        attack_only: true,
        ..Default::default()
    };
    run_protect(b, c, v, o)
}

/// `スレッドトラップ_remove_volatile` (`:811`, ON_TURN_END)。
pub fn スレッドトラップ_remove_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    remove(b, src(c), Volatile::SilkTrap);
    HR::cont(v)
}

/// `そうでん_move_type` (`:815`, ON_MODIFY_MOVE_TYPE)。
pub fn そうでん_move_type(_b: &mut Battle, c: &mut AttackCtx, v: Type) -> HR<Type> {
    if c.mv.id != Move::Struggle {
        return HR::cont(Type::Electric);
    }
    HR::cont(v)
}

/// `そうでん_turn_end` (`:825`, ON_TURN_END)。
pub fn そうでん_turn_end(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    remove(b, src(c), Volatile::Electrify);
    HR::cont(v)
}

/// `そらをとぶ_boost_power` (`:831`, ON_CALC_POWER_MODIFIER)。
pub fn そらをとぶ_boost_power(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    HR::cont(if matches!(c.mv.id, Move::Gust | Move::Twister) {
        v * 2
    } else {
        v
    })
}

/// `そらをとぶ_can_hit_hidden_target` (`:838`, ON_TRY_MOVE_1)。
pub fn そらをとぶ_can_hit_hidden_target(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    can_hit_hidden_target(b, c, v, Volatile::Fly)
}

/// `そらをとぶ_remove_volatile` (`:843`, ON_MOVE_END)。
pub fn そらをとぶ_remove_volatile(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    remove(b, c.attacker, Volatile::Fly);
    HR::cont(v)
}

/// `ソーラービーム_remove_volatile` (`:848`, ON_MOVE_END)。
pub fn ソーラービーム_remove_volatile(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    remove(b, c.attacker, Volatile::SolarBeam);
    HR::cont(v)
}

/// `ソーラーブレード_remove_volatile` (`:853`, ON_MOVE_END)。
pub fn ソーラーブレード_remove_volatile(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: (),
) -> HR<()> {
    remove(b, c.attacker, Volatile::SolarBlade);
    HR::cont(v)
}

/// `たこがため_lower_def_spd` (ON_TURN_END): ぼうぎょ・とくぼう −1。みがわり中は使用者がすりぬけのときだけ。
pub fn たこがため_lower_def_spd(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = src(c);
    let foe = b.foe(mon);
    if b.mon(foe).fainted() {
        remove(b, mon, Volatile::Octolock);
        return HR::cont(v);
    }
    if b.mon(mon).has_volatile(Volatile::Substitute) {
        let mut ctx = EventCtx {
            source: Some(foe),
            target: Some(mon),
            ..Default::default()
        };
        if !b.emit::<ev::OnCheckBypassStatusGuard>(&mut ctx, false) {
            return HR::cont(v);
        }
    }
    b.modify_stats(
        mon,
        &[(Stat::Def, -1), (Stat::Spd, -1)],
        Some(foe),
        StatReason::Octolock,
    );
    HR::cont(v)
}

/// `たこがため_remove` (ON_SWITCH_OUT)。
pub fn たこがため_remove(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let foe = b.foe(src(c));
    remove(b, foe, Volatile::Octolock);
    HR::cont(v)
}

/// `タールショット_boost_fire` (`:858`, ON_CALC_DEF_TYPE_MODIFIER)。
pub fn タールショット_boost_fire(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    HR::cont(if c.mv.ty == Type::Fire { v * 2 } else { v })
}

/// `ダイビング_boost_power` (`:874`, ON_CALC_POWER_MODIFIER)。
pub fn ダイビング_boost_power(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    HR::cont(if matches!(c.mv.id, Move::Surf | Move::Whirlpool) {
        v * 2
    } else {
        v
    })
}

/// `ダイビング_can_hit_hidden_target` (`:881`, ON_TRY_MOVE_1)。
pub fn ダイビング_can_hit_hidden_target(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    can_hit_hidden_target(b, c, v, Volatile::Dive)
}

/// `ダイビング_remove_volatile` (`:886`, ON_MOVE_END)。
pub fn ダイビング_remove_volatile(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    remove(b, c.attacker, Volatile::Dive);
    HR::cont(v)
}

/// `ちいさくなる_boost_power` (`:891`, ON_CALC_POWER_MODIFIER)。
pub fn ちいさくなる_boost_power(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    HR::cont(if c.mv.has_flag(MoveFlag::Minimize) {
        v * 2
    } else {
        v
    })
}

/// `ちいさくなる_guaranteed_hit` (`:907`, ON_MODIFY_ACCURACY)。
pub fn ちいさくなる_guaranteed_hit(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if c.mv.has_flag(MoveFlag::Minimize) {
        return HR::stop(None);
    }
    HR::cont(v)
}

/// `ちょうはつ_modify_command_options` (`:923`)。
pub fn ちょうはつ_modify_command_options(
    b: &mut Battle,
    c: &mut EventCtx,
    v: CmdList,
) -> HR<CmdList> {
    filter_move_commands(b, c, v, |s| s.category == MoveCategory::Status)
}

/// `ちょうはつ_tick_volatile` (`:944`, ON_TURN_END)。
pub fn ちょうはつ_tick_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick(b, src(c), Volatile::Taunt);
    HR::cont(v)
}

/// `ちょうはつ_try_action` (`:948`, ON_TRY_ACTION)。
pub fn ちょうはつ_try_action(b: &mut Battle, c: &mut AttackCtx, _v: bool) -> HR<bool> {
    if c.mv.category == MoveCategory::Status {
        return block_action(b, c, ReasonStr::Volatile(Volatile::Taunt));
    }
    HR::cont(true)
}

/// `デカハンマー_modify_command_options` (`:968`)。
pub fn デカハンマー_modify_command_options(
    b: &mut Battle,
    c: &mut EventCtx,
    v: CmdList,
) -> HR<CmdList> {
    filter_move_commands(b, c, v, |s| s.id == Move::GigatonHammer)
}

/// `デカハンマー_tick_volatile` (`:983`, ON_TURN_END)。
pub fn デカハンマー_tick_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick(b, src(c), Volatile::GigatonHammer);
    HR::cont(v)
}

/// `でんじふゆう_check_floating` (`:988`, ON_CHECK_FLOATING)。
pub fn でんじふゆう_check_floating(_b: &mut Battle, _c: &mut EventCtx, _v: bool) -> HR<bool> {
    HR::cont(true)
}

/// `でんじふゆう_tick_volatile` (`:993`, ON_TURN_END)。
pub fn でんじふゆう_tick_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick(b, src(c), Volatile::MagnetRise);
    HR::cont(v)
}

/// `とくせいなし_disable_ability` (`:997`, ON_VOLATILE_START)。
pub fn とくせいなし_disable_ability(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    b.add_ability_disabled_reason(src(c), DisableReason::NoAbility);
    HR::cont(v)
}

/// `とくせいなし_enable_ability` (`:1003`, ON_VOLATILE_END)。
pub fn とくせいなし_enable_ability(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    if v != Volatile::NoAbility {
        return HR::cont(v);
    }
    let me = src(c);
    if b.switching_out == Some(me) {
        return HR::cont(v);
    }
    b.remove_ability_disabled_reason(me, DisableReason::NoAbility);
    HR::cont(v)
}

/// `トーチカ_protect` (`:1027`, ON_TRY_MOVE_1)。
pub fn トーチカ_protect(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let o = ProtectOpts {
        ailment_on_contact: Some(Ailment::Poison),
        ..Default::default()
    };
    run_protect(b, c, v, o)
}

/// `トーチカ_remove_volatile` (`:1032`, ON_TURN_END)。
pub fn トーチカ_remove_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    remove(b, src(c), Volatile::BanefulBunker);
    HR::cont(v)
}

/// `にげられない_remove_on_foe_switch` (`:1036`, ON_SWITCH_OUT)。
pub fn にげられない_remove_on_foe_switch(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let foe = b.foe(src(c));
    let Some(st) = b.mon(foe).get_volatile(Volatile::Trapped) else {
        return HR::cont(v);
    };
    if st.move_name == Some(Move::NoRetreat) {
        return HR::cont(v);
    }
    remove(b, foe, Volatile::Trapped);
    HR::cont(v)
}

/// `ニードルガード_protect` (`:1065`, ON_TRY_MOVE_1)。
pub fn ニードルガード_protect(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let o = ProtectOpts {
        chip_on_contact: Some(1.0 / 8.0),
        ..Default::default()
    };
    run_protect(b, c, v, o)
}

/// `ニードルガード_remove_volatile` (`:1070`, ON_TURN_END)。
pub fn ニードルガード_remove_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    remove(b, src(c), Volatile::SpikyShield);
    HR::cont(v)
}

/// `ねむけ_remove_and_apply_sleep` (`:1074`, ON_VOLATILE_END): [R] random() < 1/3 → count 2、他 3。
pub fn ねむけ_remove_and_apply_sleep(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    if v != Volatile::YawnState {
        return HR::cont(v);
    }
    let me = src(c);
    if b.switching_out == Some(me) {
        return HR::cont(v);
    }
    let count = if b.event_chance(crate::state::Event::SleepTurns, me, 1.0 / 3.0) {
        2
    } else {
        3
    };
    let opts = AilmentOpts {
        count: Some(count),
        ..Default::default()
    };
    b.apply_ailment(me, Ailment::Sleep, opts);
    HR::cont(v)
}

/// `ねむけ_tick_volatile` (`:1107`, ON_TURN_END)。
pub fn ねむけ_tick_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick(b, src(c), Volatile::YawnState);
    HR::cont(v)
}

/// `ねをはる_block_blow` (`:1111`, ON_TRY_BLOW)。
pub fn ねをはる_block_blow(_b: &mut Battle, _c: &mut AttackCtx, _v: bool) -> HR<bool> {
    HR::stop(false)
}

/// `ねをはる_check_floating` (`:1116`, ON_CHECK_FLOATING)。
pub fn ねをはる_check_floating(_b: &mut Battle, _c: &mut EventCtx, _v: bool) -> HR<bool> {
    HR::stop(false)
}

/// `ねをはる_self_heal` (`:1121`, ON_TURN_END)。
pub fn ねをはる_self_heal(b: &mut Battle, c: &mut EventCtx, _v: ()) -> HR<()> {
    self_heal_sixteenth(b, c)
}

/// `のろい_damage` (`:1131`, ON_TURN_END)。
pub fn のろい_damage(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    b.modify_hp(src(c), HpDelta::Ratio(-1.0 / 4.0), None, HpReason::None);
    HR::cont(v)
}

/// `はねやすめ_remove_flying` (`:1146`, ON_VOLATILE_START)。
pub fn はねやすめ_remove_flying(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    let rt = &mut b.mon_mut(src(c)).mem_switch.removed_types;
    if !rt.contains(&Type::Flying) {
        rt.push(Type::Flying);
    }
    HR::cont(v)
}

/// `はねやすめ_restore_flying` (`:1154`, ON_TURN_END)。
pub fn はねやすめ_restore_flying(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = src(c);
    let rt = &mut b.mon_mut(mon).mem_switch.removed_types;
    if let Some(i) = rt.iter().position(|t| *t == Type::Flying) {
        rt.remove(i);
    }
    remove(b, mon, Volatile::Roost);
    HR::cont(v)
}

/// `added_types` に追加 (ハロウィン / もりののろい)。
fn add_type(b: &mut Battle, mon: MonRef, t: Type) {
    let at = &mut b.mon_mut(mon).mem_switch.added_types;
    if !at.contains(&t) {
        at.push(t);
    }
}

/// `added_types` から除去 (ハロウィン / もりののろい)。
fn remove_added_type(b: &mut Battle, mon: MonRef, t: Type) {
    let at = &mut b.mon_mut(mon).mem_switch.added_types;
    if let Some(i) = at.iter().position(|x| *x == t) {
        at.remove(i);
    }
}

/// `ハロウィン_add_type` (`:1163`, ON_VOLATILE_START)。
pub fn ハロウィン_add_type(b: &mut Battle, c: &mut EventCtx, v: Volatile) -> HR<Volatile> {
    add_type(b, src(c), Type::Ghost);
    HR::cont(v)
}

/// `ハロウィン_remove_type` (`:1170`, ON_VOLATILE_END)。
pub fn ハロウィン_remove_type(b: &mut Battle, c: &mut EventCtx, v: Volatile) -> HR<Volatile> {
    if v != Volatile::TrickOrTreat {
        return HR::cont(v);
    }
    remove_added_type(b, src(c), Type::Ghost);
    HR::cont(v)
}

/// `バインド_damage` (`:1185`, ON_TURN_END)。
pub fn バインド_damage(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = src(c);
    let foe = b.foe(mon);
    if b.mon(foe).fainted() {
        remove(b, mon, Volatile::PartiallyTrapped);
        return HR::cont(v);
    }
    tick(b, mon, Volatile::PartiallyTrapped);
    let Some(st) = b.mon(mon).get_volatile(Volatile::PartiallyTrapped) else {
        return HR::cont(v);
    };
    let r = st.bind_damage_ratio;
    b.modify_hp(mon, HpDelta::Ratio(-r), None, HpReason::None);
    HR::cont(v)
}

/// `バインド_remove` (`:1224`, ON_SWITCH_OUT)。
pub fn バインド_remove(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let foe = b.foe(src(c));
    remove(b, foe, Volatile::PartiallyTrapped);
    HR::cont(v)
}

/// `ひるみ_block_action` (`:1240`, ON_TRY_ACTION)。
pub fn ひるみ_block_action(b: &mut Battle, c: &mut AttackCtx, _v: bool) -> HR<bool> {
    block_action(b, c, ReasonStr::Volatile(Volatile::Flinch))
}

/// `ひるみ_remove_volatile` (`:1258`, ON_TURN_END)。
pub fn ひるみ_remove_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    remove(b, src(c), Volatile::Flinch);
    HR::cont(v)
}

/// `ファストガード_protect` (`:1335`, ON_TRY_MOVE_1)。実効優先度 (いたずらごころ等込み) ≥ 1 のみ。
pub fn ファストガード_protect(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let prio = b.calc_move_priority(c.attacker, &c.mv);
    if prio < 1 {
        return HR::cont(v);
    }
    run_protect(b, c, v, ProtectOpts::default())
}

/// `ファストガード_remove_volatile` (`:1348`, ON_TURN_END)。
pub fn ファストガード_remove_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    remove(b, src(c), Volatile::QuickGuard);
    HR::cont(v)
}

/// `ふういん_try_action` (`:1352`, ON_TRY_ACTION)。
pub fn ふういん_try_action(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if b.mon(def(c)).has_move(c.mv.id) {
        return block_action(b, c, ReasonStr::Volatile(Volatile::Imprison));
    }
    HR::cont(v)
}

/// `フリーズボルト_remove_volatile` (`:1363`, ON_MOVE_END)。
pub fn フリーズボルト_remove_volatile(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    remove(b, c.attacker, Volatile::FreezeShock);
    HR::cont(v)
}

/// `ブラッドムーン_modify_command_options` (`:1368`)。
pub fn ブラッドムーン_modify_command_options(
    b: &mut Battle,
    c: &mut EventCtx,
    v: CmdList,
) -> HR<CmdList> {
    filter_move_commands(b, c, v, |s| s.id == Move::BloodMoon)
}

/// `ブラッドムーン_tick_volatile` (`:1383`, ON_TURN_END)。
pub fn ブラッドムーン_tick_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick(b, src(c), Volatile::BloodMoon);
    HR::cont(v)
}

/// `ほろびのうた_faint` (`:1388`, ON_VOLATILE_END)。
pub fn ほろびのうた_faint(b: &mut Battle, c: &mut EventCtx, v: Volatile) -> HR<Volatile> {
    if v != Volatile::PerishSong {
        return HR::cont(v);
    }
    let mon = src(c);
    if b.switching_out == Some(mon) {
        return HR::cont(v);
    }
    let hp = b.mon(mon).hp as i32;
    b.modify_hp(mon, HpDelta::Value(-hp), None, HpReason::Perish);
    HR::cont(v)
}

/// `ほろびのうた_tick_volatile` (`:1412`, ON_TURN_END)。
pub fn ほろびのうた_tick_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick(b, src(c), Volatile::PerishSong);
    HR::cont(v)
}

/// `マジックコート_reflect` (`:1416`, ON_CHECK_REFLECT): `is_reflectable` (`model/move.py:161`)。
pub fn マジックコート_reflect(_b: &mut Battle, c: &mut AttackCtx, _v: bool) -> HR<bool> {
    let mv = &c.mv;
    let reflectable = mv.category == MoveCategory::Status
        && matches!(mv.id.data().target, MoveTarget::Foe | MoveTarget::FoeSide)
        && !mv.has_flag(MoveFlag::Unreflectable);
    HR::cont(reflectable)
}

/// `マジックコート_turn_end` (`:1421`, ON_TURN_END)。
pub fn マジックコート_turn_end(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    remove(b, src(c), Volatile::MagicCoat);
    HR::cont(v)
}

/// `まほうのこな_clear_type` (`:1426`, ON_VOLATILE_END)。
pub fn まほうのこな_clear_type(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    if v != Volatile::MagicPowder {
        return HR::cont(v);
    }
    b.mon_mut(src(c)).mem_switch.volatile_override_type = None;
    HR::cont(v)
}

/// `まほうのこな_set_type` (`:1440`, ON_VOLATILE_START)。
pub fn まほうのこな_set_type(b: &mut Battle, c: &mut EventCtx, v: Volatile) -> HR<Volatile> {
    let ms = &mut b.mon_mut(src(c)).mem_switch;
    ms.clear_type_changes();
    ms.volatile_override_type = Some(Type::Psychic);
    HR::cont(v)
}

/// `まもる_protect` (`:1447`, ON_TRY_MOVE_1)。
pub fn まもる_protect(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    run_protect(b, c, v, ProtectOpts::default())
}

/// `まもる_remove_volatile` (`:1452`, ON_TURN_END)。
pub fn まもる_remove_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    remove(b, src(c), Volatile::Protect);
    HR::cont(v)
}

/// `まるくなる_boost_power` (`:1456`, ON_MODIFY_BASE_POWER)。アイスボールは未実装技。
pub fn まるくなる_boost_power(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if c.mv.id == Move::Rollout {
        let v = v.expect("まるくなる: 基礎威力が None");
        return HR::cont(Some(v * 2));
    }
    HR::cont(v)
}

/// `みがわり_block_damage` (`:1476`, ON_MODIFY_MOVE_DAMAGE)。
pub fn みがわり_block_damage(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if !b.check_hit_substitute(c) {
        return HR::cont(v);
    }
    let d = def(c);
    let p = Payload::MoveAction {
        mv: Some(c.mv.id),
        value: None,
        reason: ReasonStr::Empty,
    };
    b.log(LogSrc::Mon(d), LogCode::SubstituteHit, p);
    let st = b
        .mon_mut(d)
        .get_volatile_mut(Volatile::Substitute)
        .expect("みがわり: 揮発状態が無い");
    let damage = (st.hp as i32).min(v);
    st.hp = (st.hp as i32 - damage) as u16;
    let left = st.hp;
    c.substitute_damage = damage;
    if left == 0 {
        remove(b, d, Volatile::Substitute);
    }
    HR::cont(0)
}

/// `みがわり_immune` (`:1502`, ON_BEFORE_APPLY_MOVE)。
pub fn みがわり_immune(b: &mut Battle, c: &mut AttackCtx, _v: bool) -> HR<bool> {
    let hit_substitute = b.check_hit_substitute(c);
    if hit_substitute && c.mv.category == MoveCategory::Status {
        let p = Payload::Failure {
            mv: Some(c.mv.id),
            reason: ReasonStr::Volatile(Volatile::Substitute),
        };
        b.log(LogSrc::Mon(def(c)), LogCode::MoveImmuned, p);
        return HR::stop(false);
    }
    HR::cont(true)
}

/// `みずびたし_clear_type` (`:1517`, ON_VOLATILE_END)。
pub fn みずびたし_clear_type(b: &mut Battle, c: &mut EventCtx, v: Volatile) -> HR<Volatile> {
    if v != Volatile::Soak {
        return HR::cont(v);
    }
    b.mon_mut(src(c)).mem_switch.volatile_override_type = None;
    HR::cont(v)
}

/// `みずびたし_set_type` (`:1533`, ON_VOLATILE_START)。
pub fn みずびたし_set_type(b: &mut Battle, c: &mut EventCtx, v: Volatile) -> HR<Volatile> {
    let ms = &mut b.mon_mut(src(c)).mem_switch;
    ms.clear_type_changes();
    ms.volatile_override_type = Some(Type::Water);
    HR::cont(v)
}

/// `みちづれ_faint` (`:1540`, ON_MOVE_KO)。
pub fn みちづれ_faint(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    let hp = b.mon(mon).hp as i32;
    b.modify_hp(mon, HpDelta::Value(-hp), None, HpReason::Perish);
    let p = Payload::Volatile {
        volatile: Volatile::DestinyBond,
        source: None,
        reason: ReasonStr::Empty,
    };
    b.log(LogSrc::Mon(mon), LogCode::VolatileDisplay, p);
    HR::cont(v)
}

/// `みちづれ_remove` (`:1551`, ON_TRY_ACTION)。
pub fn みちづれ_remove(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    remove(b, c.attacker, Volatile::DestinyBond);
    HR::cont(v)
}

/// `めいちゅうアップ_boost_accuracy` (`:1556`, ON_MODIFY_ACCURACY)。
pub fn めいちゅうアップ_boost_accuracy(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    remove(b, c.attacker, Volatile::AccuracyUp);
    HR::cont(v.map(|x| apply_fixed_modifier(x as i64, 4915) as i32))
}

/// `めいちゅうアップ_clear_after_move` (`:1568`, ON_END_MOVE)。
pub fn めいちゅうアップ_clear_after_move(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: (),
) -> HR<()> {
    let mon = c.attacker;
    if !b.mon(mon).has_volatile(Volatile::AccuracyUp) {
        return HR::cont(v);
    }
    let mx = &b.mx;
    if mx.action_success == Some(false) {
        return HR::cont(v);
    }
    if mx.move_success.is_none() && mx.move_applied.is_none() && !mx.move_missed {
        return HR::cont(v);
    }
    remove(b, mon, Volatile::AccuracyUp);
    HR::cont(v)
}

/// `メテオビーム_remove_volatile` (`:1591`, ON_MOVE_END)。
pub fn メテオビーム_remove_volatile(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    remove(b, c.attacker, Volatile::MeteorBeam);
    HR::cont(v)
}

/// `メロメロ_try_action` (`:1596`, ON_TRY_ACTION): [R] random() < 0.5 で行動不能。
pub fn メロメロ_try_action(b: &mut Battle, c: &mut AttackCtx, _v: bool) -> HR<bool> {
    let p = Payload::Volatile {
        volatile: Volatile::Attract,
        source: None,
        reason: ReasonStr::Empty,
    };
    b.log(LogSrc::Mon(c.attacker), LogCode::VolatileDisplay, p);
    let blocked = match b.test.trigger_volatile {
        Some(t) => t,
        None => b.event_chance(crate::state::Event::Attract, c.attacker, 0.5),
    };
    if blocked {
        return block_action(b, c, ReasonStr::Volatile(Volatile::Attract));
    }
    HR::cont(true)
}

/// `もらいび_modify_power` (`:1628`, ON_CALC_POWER_MODIFIER)。
pub fn もらいび_modify_power(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if c.mv.ty == Type::Fire {
        return HR::cont(apply_fixed_modifier(v as i64, 6144) as i32);
    }
    HR::cont(v)
}

/// `もりののろい_add_type` (`:1638`, ON_VOLATILE_START)。
pub fn もりののろい_add_type(b: &mut Battle, c: &mut EventCtx, v: Volatile) -> HR<Volatile> {
    add_type(b, src(c), Type::Grass);
    HR::cont(v)
}

/// `もりののろい_remove_type` (`:1645`, ON_VOLATILE_END)。
pub fn もりののろい_remove_type(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    if v != Volatile::ForestsCurse {
        return HR::cont(v);
    }
    remove_added_type(b, src(c), Type::Grass);
    HR::cont(v)
}

/// `やどりぎのタネ_drain_hp` (`:1660`, ON_TURN_END)。
pub fn やどりぎのタネ_drain_hp(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let from = src(c);
    let to = b.foe(from);
    let damage = b.modify_hp(from, HpDelta::Ratio(-1.0 / 8.0), None, HpReason::Drain);
    if damage != 0 && !b.mon(to).fainted() {
        let mut dc = EventCtx {
            source: Some(to),
            ..c.clone()
        };
        let heal = b.emit::<ev::OnCalcDrain>(&mut dc, -damage);
        b.modify_hp(to, HpDelta::Value(heal), None, HpReason::Drain);
    }
    HR::cont(v)
}

/// `リチャージ_block_action` (`:1673`, ON_TRY_ACTION)。
pub fn リチャージ_block_action(b: &mut Battle, c: &mut AttackCtx, _v: bool) -> HR<bool> {
    let mon = c.attacker;
    let p = Payload::Failure {
        mv: Some(c.mv.id),
        reason: ReasonStr::Volatile(Volatile::Recharge),
    };
    b.log(LogSrc::Mon(mon), LogCode::ActionBlocked, p);
    remove(b, mon, Volatile::Recharge);
    HR::stop(false)
}

/// `れんぞくぎり_reset_on_turn_end` (`:1684`, ON_TURN_END)。
pub fn れんぞくぎり_reset_on_turn_end(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = src(c);
    if b.mon(mon).last_move_name() != Some(Move::FuryCutter) {
        remove(b, mon, Volatile::FuryCutter);
    }
    HR::cont(v)
}

/// `ロックオン_guarantee_hit` (`:1692`, ON_MODIFY_ACCURACY)。
pub fn ロックオン_guarantee_hit(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    _v: Option<i32>,
) -> HR<Option<i32>> {
    HR::stop(None)
}

/// `ロックオン_remove_volatile` (`:1706`, ON_SWITCH_OUT)。
pub fn ロックオン_remove_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = b.foe(src(c));
    remove(b, mon, Volatile::LockOn);
    HR::cont(v)
}

/// `ロックオン_tick_volatile` (`:1713`, ON_TURN_END)。
pub fn ロックオン_tick_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick(b, src(c), Volatile::LockOn);
    HR::cont(v)
}

/// `ワイドガード_protect` (`:1717`, ON_TRY_MOVE_1)。
pub fn ワイドガード_protect(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let o = ProtectOpts {
        is_blocked: Some(is_blocked_by_wide_guard(&c.mv)),
        ..Default::default()
    };
    run_protect(b, c, v, o)
}

/// `ワイドガード_remove_volatile` (`:1729`, ON_TURN_END)。
pub fn ワイドガード_remove_volatile(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    remove(b, src(c), Volatile::WideGuard);
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;

    /// あめまみれ: ターン終了で S-1 (display_reason "あめまみれ") → count を減らす。
    #[test]
    fn syrup_bomb_turn_end_lowers_speed() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        assert!(b.apply_volatile(
            me,
            Volatile::SyrupBomb,
            VolatileInit {
                count: Some(3),
                ..Default::default()
            }
        ));
        let mut c = EventCtx {
            source: Some(me),
            ..Default::default()
        };
        あめまみれ_turn_end(&mut b, &mut c, ());
        assert_eq!(b.mon(me).boosts[Stat::Spe.idx()], -1);
        assert_eq!(
            b.mon(me).get_volatile(Volatile::SyrupBomb).unwrap().count,
            Some(2)
        );
        let l = b
            .event_logs(None)
            .iter()
            .rev()
            .find(|l| l.code == LogCode::StatChanged)
            .unwrap()
            .to_json();
        assert!(l.contains("あめまみれ"), "{l}");
    }

    fn give(b: &mut Battle, m: MonRef, v: Volatile, init: VolatileInit) {
        assert!(b.apply_volatile(m, v, init));
    }

    fn cnt(n: i16) -> VolatileInit {
        VolatileInit {
            count: Some(n),
            ..Default::default()
        }
    }

    // ---- こんらん / メロメロ / ひるみ / リチャージ (test_volatile_ka/hamayarawa) ----

    #[test]
    fn confusion_self_hit_blocks_and_damages() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        give(&mut b, me, Volatile::Confusion, cnt(3));
        b.test.trigger_volatile = Some(true);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        let hp = b.mon(me).hp;
        assert_eq!(こんらん_try_action(&mut b, &mut c, true), HR::stop(false));
        assert!(b.mon(me).hp < hp);
        assert_eq!(
            b.mon(me).get_volatile(Volatile::Confusion).unwrap().count,
            Some(2)
        );
        let codes = log_codes(&b);
        let i = codes
            .iter()
            .rposition(|x| *x == LogCode::ActionBlocked)
            .unwrap();
        assert_eq!(codes[i + 1], LogCode::HpChanged);
        // 自傷しなければ行動可
        b.test.trigger_volatile = Some(false);
        assert_eq!(こんらん_try_action(&mut b, &mut c, true), HR::cont(true));
    }

    #[test]
    fn confusion_ends_without_roll() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        give(&mut b, me, Volatile::Confusion, cnt(1));
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        let mut r = b.clone();
        assert_eq!(こんらん_try_action(&mut b, &mut c, true), HR::cont(true));
        assert!(!b.mon(me).has_volatile(Volatile::Confusion));
        // 乱数を消費しない
        assert_eq!(b.rng().random(), r.rng().random());
    }

    #[test]
    fn attract_and_flinch_and_recharge() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        b.test.trigger_volatile = Some(true);
        assert_eq!(メロメロ_try_action(&mut b, &mut c, true), HR::stop(false));
        b.test.trigger_volatile = Some(false);
        assert_eq!(メロメロ_try_action(&mut b, &mut c, true), HR::cont(true));
        assert_eq!(ひるみ_block_action(&mut b, &mut c, true), HR::stop(false));
        give(&mut b, me, Volatile::Recharge, cnt(1));
        assert_eq!(
            リチャージ_block_action(&mut b, &mut c, true),
            HR::stop(false)
        );
        assert!(!b.mon(me).has_volatile(Volatile::Recharge));
    }

    // ---- まもる系 ----

    #[test]
    fn protect_blocks_foe_move_and_skips_self_move() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(まもる_protect(&mut b, &mut c, true), HR::stop(false));
        assert!(c.blocked_by_protect);
        assert_eq!(*log_codes(&b).last().unwrap(), LogCode::ProtectSucceeded);
        let n = log_codes(&b).len();
        let mut c = attack_ctx(&b, 0, Move::SwordsDance);
        assert_eq!(まもる_protect(&mut b, &mut c, true), HR::cont(true));
        assert_eq!(log_codes(&b).len(), n);
        // キングシールド は変化技を防がない
        let mut c = attack_ctx(&b, 0, Move::Growl);
        assert_eq!(キングシールド_protect(&mut b, &mut c, true), HR::cont(true));
    }

    #[test]
    fn spiky_shield_and_kings_shield_on_contact() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        let max = b.mon(me).max_hp();
        assert_eq!(
            ニードルガード_protect(&mut b, &mut c, true),
            HR::stop(false)
        );
        assert_eq!(b.mon(me).hp, max - max / 8);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        キングシールド_protect(&mut b, &mut c, true);
        assert_eq!(b.mon(me).boosts[Stat::Atk as usize], -1);
        // 非接触は反撃なし
        let mut c = attack_ctx(&b, 0, Move::Surf);
        キングシールド_protect(&mut b, &mut c, true);
        assert_eq!(b.mon(me).boosts[Stat::Atk as usize], -1);
    }

    #[test]
    fn quick_guard_only_priority_moves() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(ファストガード_protect(&mut b, &mut c, true), HR::cont(true));
        let mut c = attack_ctx(&b, 0, Move::QuickAttack);
        assert_eq!(
            ファストガード_protect(&mut b, &mut c, true),
            HR::stop(false)
        );
    }

    // ---- みがわり / こらえる ----

    #[test]
    fn substitute_absorbs_damage_and_breaks() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let foe = foe_of(&b, 0);
        give(
            &mut b,
            foe,
            Volatile::Substitute,
            VolatileInit {
                hp: 30,
                ..Default::default()
            },
        );
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(みがわり_block_damage(&mut b, &mut c, 20), HR::cont(0));
        assert_eq!(c.substitute_damage, 20);
        assert_eq!(
            b.mon(foe).get_volatile(Volatile::Substitute).unwrap().hp,
            10
        );
        assert_eq!(みがわり_block_damage(&mut b, &mut c, 50), HR::cont(0));
        assert_eq!(c.substitute_damage, 10);
        assert!(!b.mon(foe).has_volatile(Volatile::Substitute));
        // 音技は貫通
        give(
            &mut b,
            foe,
            Volatile::Substitute,
            VolatileInit {
                hp: 30,
                ..Default::default()
            },
        );
        let mut c = attack_ctx(&b, 0, Move::HyperVoice);
        assert_eq!(みがわり_block_damage(&mut b, &mut c, 20), HR::cont(20));
        let mut c = attack_ctx(&b, 0, Move::Growl);
        assert_eq!(みがわり_immune(&mut b, &mut c, true), HR::cont(true));
    }

    #[test]
    fn endure_leaves_one_hp() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let foe = foe_of(&b, 0);
        let hp = b.mon(foe).hp as i32;
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(こらえる_endure(&mut b, &mut c, 999), HR::cont(hp - 1));
        assert_eq!(こらえる_endure(&mut b, &mut c, 1), HR::cont(1));
        b.mon_mut(foe).hp = 1;
        assert_eq!(こらえる_endure(&mut b, &mut c, 5), HR::cont(0));
        assert_eq!(b.mon(foe).mem_turn.hits_taken, 1);
    }

    // ---- 潜伏 ----

    #[test]
    fn hidden_target_evades_except_allowed_moves() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            そらをとぶ_can_hit_hidden_target(&mut b, &mut c, true),
            HR::stop(false)
        );
        assert!(c.missed_hidden_target);
        let mut c = attack_ctx(&b, 0, Move::Gust);
        assert_eq!(
            そらをとぶ_can_hit_hidden_target(&mut b, &mut c, true),
            HR::cont(true)
        );
        let mut c = attack_ctx(&b, 0, Move::Earthquake);
        assert_eq!(
            あなをほる_can_hit_hidden_target(&mut b, &mut c, true),
            HR::cont(true)
        );
        assert_eq!(あなをほる_boost_power(&mut b, &mut c, 4096), HR::cont(8192));
        // 自分対象の技は対象外
        let mut c = attack_ctx(&b, 0, Move::SwordsDance);
        assert_eq!(
            シャドーダイブ_can_hit_hidden_target(&mut b, &mut c, true),
            HR::cont(true)
        );
    }

    // ---- コマンド制限 ----

    #[test]
    fn command_restrictions() {
        let mut p = mon(Species::Pikachu, Move::Tackle);
        p.moves = [Move::Tackle, Move::Growl, Move::Recover]
            .into_iter()
            .collect();
        let mut b = battle_with(p, mon(Species::Magikarp, Move::Splash));
        let me = active(&b, 0);
        let all: CmdList = [
            Command::Move(0),
            Command::Move(1),
            Command::Move(2),
            Command::Switch(1),
        ]
        .into_iter()
        .collect();
        let mut c = EventCtx::source(me);
        let r = ちょうはつ_modify_command_options(&mut b, &mut c, all.clone()).value;
        assert_eq!(r.as_slice(), &[Command::Move(0), Command::Switch(1)]);
        let r = かいふくふうじ_modify_command_options(&mut b, &mut c, all.clone()).value;
        assert_eq!(
            r.as_slice(),
            &[Command::Move(0), Command::Move(1), Command::Switch(1)]
        );
        give(
            &mut b,
            me,
            Volatile::Encore,
            VolatileInit {
                count: Some(3),
                move_name: Some(Move::Growl),
                ..Default::default()
            },
        );
        let r = アンコール_restrict_commands(&mut b, &mut c, all.clone()).value;
        assert_eq!(r.as_slice(), &[Command::Move(1), Command::Switch(1)]);
        give(
            &mut b,
            me,
            Volatile::Disable,
            VolatileInit {
                count: Some(3),
                move_name: Some(Move::Tackle),
                ..Default::default()
            },
        );
        let r = かなしばり_modify_command_options(&mut b, &mut c, all).value;
        assert_eq!(
            r.as_slice(),
            &[Command::Move(1), Command::Move(2), Command::Switch(1)]
        );
        // アンコール: 固定技へ差し替え
        let mut ac = attack_ctx(&b, 0, Move::Tackle);
        let m = アンコール_modify_move(&mut b, &mut ac, None).value.unwrap();
        assert_eq!((m.id, m.slot), (Move::Growl, Some((me, 1))));
        // かなしばり / ちょうはつ の行動時判定
        assert_eq!(
            かなしばり_try_action(&mut b, &mut ac, true),
            HR::stop(false)
        );
        let mut ac = attack_ctx(&b, 0, Move::Growl);
        assert_eq!(
            ちょうはつ_try_action(&mut b, &mut ac, true),
            HR::stop(false)
        );
        assert_eq!(かなしばり_try_action(&mut b, &mut ac, true), HR::cont(true));
    }

    // ---- ターン終了系 ----

    #[test]
    fn leech_seed_drains_to_foe() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        let foe = foe_of(&b, 0);
        b.mon_mut(foe).hp = 1;
        let max = b.mon(me).max_hp();
        やどりぎのタネ_drain_hp(&mut b, &mut EventCtx::source(me), ());
        assert_eq!(b.mon(me).hp, max - max / 8);
        assert_eq!(b.mon(foe).hp as u32, 1 + (max / 8) as u32);
    }

    #[test]
    fn bind_ticks_then_damages_and_ends() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        give(&mut b, me, Volatile::PartiallyTrapped, cnt(2));
        let max = b.mon(me).max_hp();
        バインド_damage(&mut b, &mut EventCtx::source(me), ());
        assert_eq!(b.mon(me).hp, max - max / 8);
        バインド_damage(&mut b, &mut EventCtx::source(me), ());
        assert!(!b.mon(me).has_volatile(Volatile::PartiallyTrapped));
        assert_eq!(b.mon(me).hp, max - max / 8);
    }

    #[test]
    fn octolock_lowers_def_spd_unless_substitute() {
        let mut b = battle1(Species::Pikachu, Species::Grapploct);
        let me = active(&b, 0);
        give(&mut b, me, Volatile::Octolock, VolatileInit::default());
        たこがため_lower_def_spd(&mut b, &mut EventCtx::source(me), ());
        give(&mut b, me, Volatile::Substitute, VolatileInit::default());
        たこがため_lower_def_spd(&mut b, &mut EventCtx::source(me), ());
        let m = b.mon(me);
        assert_eq!(
            (m.boosts[Stat::Def.idx()], m.boosts[Stat::Spd.idx()]),
            (-1, -1)
        );
        assert!(m.has_volatile(Volatile::Octolock));
    }

    #[test]
    fn perish_song_faints_unless_switching() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        give(&mut b, me, Volatile::PerishSong, cnt(1));
        b.switching_out = Some(me);
        b.remove_volatile(me, Volatile::PerishSong, ReasonStr::Empty);
        assert!(b.mon(me).alive());
        b.switching_out = None;
        give(&mut b, me, Volatile::PerishSong, cnt(1));
        ほろびのうた_tick_volatile(&mut b, &mut EventCtx::source(me), ());
        assert!(b.mon(me).fainted());
    }

    #[test]
    fn yawn_end_applies_sleep() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        give(&mut b, me, Volatile::YawnState, cnt(1));
        ねむけ_tick_volatile(&mut b, &mut EventCtx::source(me), ());
        assert_eq!(b.mon(me).ailment.id, Ailment::Sleep);
        assert!(matches!(b.mon(me).ailment.count, Some(2 | 3)));
    }

    #[test]
    fn uproar_wakes_and_blocks_sleep() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        let foe = foe_of(&b, 0);
        b.apply_ailment(foe, Ailment::Sleep, AilmentOpts::default());
        assert_eq!(b.mon(foe).ailment.id, Ailment::Sleep);
        give(&mut b, me, Volatile::Uproar, cnt(3));
        assert_eq!(b.mon(foe).ailment.id, Ailment::None);
        assert_eq!(
            b.mon(foe)
                .get_volatile(Volatile::UproarState)
                .unwrap()
                .count,
            Some(3)
        );
        let mut c = EventCtx {
            target: Some(me),
            ..Default::default()
        };
        assert_eq!(
            さわぐ_prevent_sleep(&mut b, &mut c, Ailment::Sleep),
            HR::stop(Ailment::None)
        );
        b.remove_volatile(me, Volatile::Uproar, ReasonStr::Empty);
        assert!(!b.mon(foe).has_volatile(Volatile::UproarState));
    }

    #[test]
    fn type_changing_volatiles() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        give(&mut b, me, Volatile::TrickOrTreat, VolatileInit::default());
        assert!(b.mon(me).has_type(Type::Ghost));
        give(&mut b, me, Volatile::Soak, VolatileInit::default());
        assert_eq!(b.mon(me).types().as_slice(), &[Type::Water]);
        // 無関係な解除では戻らない
        give(&mut b, me, Volatile::Flinch, VolatileInit::default());
        b.remove_volatile(me, Volatile::Flinch, ReasonStr::Empty);
        assert_eq!(b.mon(me).types().as_slice(), &[Type::Water]);
        b.remove_volatile(me, Volatile::Soak, ReasonStr::Empty);
        assert_eq!(b.mon(me).types().as_slice(), &[Type::Electric]);
    }

    #[test]
    fn grudge_zeroes_pp() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        let mut c = AttackCtx::new(
            me,
            Some(foe_of(&b, 0)),
            ActiveMove::from_slot(me, 0, &b.mon(me).moves[0].clone()),
        );
        let pp = b.mon(me).moves[0].pp;
        assert!(pp > 0);
        おんねん_deplete_attacking_move_pp(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.mon(me).moves[0].pp, 0);
        assert_eq!(*log_codes(&b).last().unwrap(), LogCode::PpConsumed);
    }

    #[test]
    fn rollout_power_doubles_per_count() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        give(&mut b, me, Volatile::Rollout, cnt(2));
        let mut c = attack_ctx(&b, 0, Move::Rollout);
        assert_eq!(
            ころがる_boost_power(&mut b, &mut c, Some(30)),
            HR::cont(Some(120))
        );
        assert_eq!(
            まるくなる_boost_power(&mut b, &mut c, Some(30)),
            HR::cont(Some(60))
        );
    }
}
