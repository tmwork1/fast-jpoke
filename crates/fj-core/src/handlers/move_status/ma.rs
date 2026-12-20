//! `handlers/move_status.py`: 先頭が「ma」行の関数。

use crate::event::{effect_handlers, EffectRef, EventId};
#[allow(unused_imports)]
use crate::handlers::prelude::*;
use crate::state::{Gender, Subject, TypeList};

/// attacker に MOVE_FAILED (`FailureLogPayload(move=ctx.move.name, display_reason=reason)`) を出して `HR(False, stop)`。
fn fail(b: &mut Battle, c: &AttackCtx, reason: &'static str) -> HR<bool> {
    let p = Payload::Failure {
        mv: Some(c.mv.id),
        reason: ReasonStr::Static(reason),
    };
    b.log(LogSrc::Mon(c.attacker), LogCode::MoveFailed, p);
    HR::stop(false)
}

fn def(c: &AttackCtx) -> MonRef {
    c.defender.expect("defender が無い")
}

/// 技 `mv` 自身の `events` のハンドラを attacker から一時的に off/on する (共通化候補, na.rs と同じ)。
fn toggle_move_handlers(b: &mut Battle, mv: Move, att: MonRef, events: &[EventId], on: bool) {
    let hs = effect_handlers(EffectRef::Move(mv));
    for &e in events {
        for &(ev, key) in hs.iter().filter(|(ev, _)| *ev == e) {
            if on {
                b.reg.on(ev, key, Subject::Mon(att));
            } else {
                b.reg.off(ev, key, Subject::Mon(att));
            }
        }
    }
}

/// HP 満タンなら `HR(False, stop)`、それ以外は最大 HP の 1/2 回復 (なまける・ミルクのみ 等)。
fn heal_half(b: &mut Battle, mon: MonRef, v: PyVal) -> HR<PyVal> {
    let m = b.mon(mon);
    if m.hp == m.max_hp() {
        return HR::stop(PyVal::Bool(false));
    }
    b.modify_hp(mon, HpDelta::Ratio(0.5), None, HpReason::None);
    HR::cont(v)
}

/// `types == [t]`。
fn types_eq_single(b: &Battle, mon: MonRef, t: Type) -> bool {
    b.mon(mon).types().as_slice() == [t]
}

/// `まきびし_set_field` (`handlers/move_status.py:2809`)。
pub fn まきびし_set_field(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    if !b.activate_side(def(c).seat(), SideField::Spikes, 1) {
        return HR::stop(PyVal::Bool(false));
    }
    HR::cont(v)
}

/// `マジックルーム_activate_global_field` (`:2817`): 有効なら解除、無効なら 5 ターン。
pub fn マジックルーム_activate_global_field(
    b: &mut Battle,
    _c: &mut AttackCtx,
    _v: PyVal,
) -> HR<PyVal> {
    if b.field_count(Field::MagicRoom, None) > 0 {
        return HR::cont(PyVal::Bool(b.deactivate_global(GlobalField::MagicRoom)));
    }
    HR::cont(PyVal::Bool(b.activate_global(GlobalField::MagicRoom, 5)))
}

/// `まねっこ_can_use` (`:2824`, ON_BEFORE_APPLY_MOVE)。
pub fn まねっこ_can_use(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let Some(last) = b.last_used_move else {
        return fail(b, c, "まねっこ_使用技なし");
    };
    if last.data().has_flag(MoveFlag::NonCopycat) || last.data().has_flag(MoveFlag::Protect) {
        return fail(b, c, "まねっこ_コピー不可技");
    }
    HR::cont(v)
}

/// `まねっこ_execute` (`:2850`): 最後に使われた技 (一時技) を run_move。
/// 実行中はまねっこ自身の ON_BEFORE_APPLY_MOVE / ON_STATUS_HIT を off。
pub fn まねっこ_execute(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let att = c.attacker;
    let copied = b
        .last_used_move
        .expect("まねっこ_execute: last_used_move_name が無い");
    b.mon_mut(att).mem_turn.copycat_active = true;
    let evs = [EventId::OnBeforeApplyMove, EventId::OnStatusHit];
    toggle_move_handlers(b, c.mv.id, att, &evs, false);
    b.run_move(att, ActiveMove::temp(copied, false));
    toggle_move_handlers(b, c.mv.id, att, &evs, true);
    b.mon_mut(att).mem_turn.copycat_active = false;
    HR::cont(v)
}

/// `まねっこ_suppress_pp` (`:2893`)。
pub fn まねっこ_suppress_pp(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if b.mon(c.attacker).mem_turn.copycat_active {
        return HR::stop(0);
    }
    HR::cont(v)
}

/// `まほうのこな_apply` (`:2900`)。
pub fn まほうのこな_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::MagicPowder, VolatileInit::default(), 1.0)
}

/// `まほうのこな_can_apply` (`:2905`)。
pub fn まほうのこな_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let d = def(c);
    let m = b.mon(d);
    if types_eq_single(b, d, Type::Psychic)
        || m.is_terastallized
        || matches!(m.name(), Species::Arceus | Species::Silvally)
    {
        return fail(b, c, "まほうのこな");
    }
    HR::cont(v)
}

/// `まもる_apply` (`:2922`)。
pub fn まもる_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_attacker(b, c, v, Volatile::Protect, VolatileInit::default(), 1.0)
}

/// `まもる系_連続使用失敗チェック` (`:2926`, ON_TRY_MOVE_2)。
pub fn まもる系_連続使用失敗チェック(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    let m = b.mon(c.attacker);
    if m.last_move
        .is_some_and(|l| l.id.data().has_flag(MoveFlag::Protect))
        && !m.mem_switch.failed_or_immobile
    {
        return fail(b, c, "まもる系_連続使用");
    }
    HR::cont(v)
}

/// `まるくなる_apply` (`:2952`)。
pub fn まるくなる_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    b.modify_stats(mon, &[(Stat::Def, 1)], Some(mon), StatReason::None);
    b.apply_volatile(mon, Volatile::DefenseCurl, VolatileInit::default());
    HR::cont(v)
}

/// `みかづきのいのり_apply` (`:2960`): HP 満タンかつ状態異常なしなら失敗。
pub fn みかづきのいのり_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    let m = b.mon(mon);
    if m.hp == m.max_hp() && !m.ailment.is_active() {
        return HR::stop(PyVal::Bool(false));
    }
    b.modify_hp(mon, HpDelta::Ratio(0.25), None, HpReason::None);
    b.remove_ailment(mon);
    HR::cont(v)
}

/// `みかづきのまい_apply` (`:2975`)。
pub fn みかづきのまい_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    b.activate_side(mon.seat(), SideField::LunarDance, 1);
    b.faint(mon, None, HpReason::None);
    HR::cont(v)
}

/// `みかづきのまい_can_apply` (`:2987`)。
pub fn みかづきのまい_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if !b.has_available_bench(c.attacker.seat()) {
        return fail(b, c, "みかづきのまい");
    }
    HR::cont(v)
}

/// `みがわり_apply` (`:2999`): 最大 HP // 4 を消費 (self_cost) → みがわり → バインド解除。
pub fn みがわり_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    let hp = b.mon(mon).max_hp() / 4;
    b.modify_hp(
        mon,
        HpDelta::Value(-(hp as i32)),
        Some(mon),
        HpReason::SelfCost,
    );
    let init = VolatileInit {
        hp,
        ..Default::default()
    };
    b.apply_volatile(mon, Volatile::Substitute, init);
    b.remove_volatile(mon, Volatile::PartiallyTrapped, ReasonStr::Empty);
    HR::cont(v)
}

/// `みがわり_check` (`:3014`, ON_BEFORE_APPLY_MOVE)。
pub fn みがわり_check(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let m = b.mon(c.attacker);
    if m.has_volatile(Volatile::Substitute) || m.hp <= m.max_hp() / 4 {
        return fail(b, c, "みがわり");
    }
    HR::cont(v)
}

/// `みきり_apply` (`:3029`): まもる状態。
pub fn みきり_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_attacker(b, c, v, Volatile::Protect, VolatileInit::default(), 1.0)
}

/// `ミストフィールド_activate_terrain` (`:3033`)。
pub fn ミストフィールド_activate_terrain(
    b: &mut Battle,
    _c: &mut AttackCtx,
    _v: PyVal,
) -> HR<PyVal> {
    HR::cont(PyVal::Bool(b.apply_terrain(Terrain::MistyTerrain, 5, None)))
}

/// `みずびたし_apply` (`:3038`)。
pub fn みずびたし_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Soak, VolatileInit::default(), 1.0)
}

/// `みずびたし_can_apply` (`:3043`)。
pub fn みずびたし_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let d = def(c);
    let m = b.mon(d);
    if types_eq_single(b, d, Type::Water)
        || m.is_terastallized
        || matches!(m.name(), Species::Arceus | Species::Silvally)
    {
        return fail(b, c, "みずびたし");
    }
    HR::cont(v)
}

/// `みちづれ_apply` (`:3060`)。
pub fn みちづれ_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_attacker(b, c, v, Volatile::DestinyBond, VolatileInit::default(), 1.0)
}

/// `みちづれ_連続使用失敗チェック` (`:3064`, ON_TRY_MOVE_2)。
pub fn みちづれ_連続使用失敗チェック(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    let m = b.mon(c.attacker);
    if m.last_move.is_some_and(|l| l.id == Move::DestinyBond) && !m.mem_switch.failed_or_immobile {
        return fail(b, c, "みちづれ_連続使用");
    }
    HR::cont(v)
}

/// `ミラータイプ_取得_対象タイプ` (`:3126`): `list(defender.types) or ["ノーマル"]`。
fn ミラータイプ_取得_対象タイプ(b: &Battle, mon: MonRef) -> TypeList {
    let t = b.mon(mon).types();
    if t.is_empty() {
        std::iter::once(Type::Normal).collect()
    } else {
        t
    }
}

/// `ミラータイプ_apply` (`:3085`): move_override_types = 対象のタイプ、added_types をリセット。
/// 契約の `move_override_types` は最大 2 タイプ。3 タイプ以上 (追加タイプ込み) は表現できないので
/// `unsupported` を立てて先頭 2 つ (契約変更依頼)。
pub fn ミラータイプ_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let t = ミラータイプ_取得_対象タイプ(b, def(c));
    if t.len() > 2 {
        b.unsupported = true;
    }
    let m = b.mon_mut(c.attacker);
    m.mem_switch.move_override_types = Some(t.iter().copied().take(2).collect());
    m.mem_switch.added_types.clear();
    HR::cont(v)
}

/// `ミラータイプ_can_apply` (`:3102`)。
pub fn ミラータイプ_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if b.mon(c.attacker).is_terastallized {
        return fail(b, c, "ミラータイプ_テラスタル中");
    }
    let mut target = ミラータイプ_取得_対象タイプ(b, def(c));
    let mut mine = b.mon(c.attacker).types();
    // sorted(a) == sorted(b) は多重集合の一致 (並べ順のキーに依らない)。
    target.sort_by_key(|t| *t as u8);
    mine.sort_by_key(|t| *t as u8);
    if mine == target {
        return fail(b, c, "ミラータイプ_タイプ同じ");
    }
    HR::cont(v)
}

/// `ミルクのみ_self_heal` (`:3136`)。
pub fn ミルクのみ_self_heal(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    heal_half(b, c.attacker, v)
}

/// `みをけずる_apply` (`:3147`): A/C/S +2、実際に変化したときだけ HP 1/2 消費。
pub fn みをけずる_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let result = modify_attacker_stats(
        b,
        c,
        v,
        &[(Stat::Atk, 2), (Stat::Spa, 2), (Stat::Spe, 2)],
        1.0,
    );
    if result.value.truthy() {
        b.modify_hp(c.attacker, HpDelta::Ratio(-0.5), None, HpReason::None);
    }
    result
}

/// `みをけずる_can_apply` (`:3157`)。
pub fn みをけずる_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let m = b.mon(c.attacker);
    if m.hp <= m.max_hp() / 2 {
        return fail(b, c, "みをけずる");
    }
    HR::cont(v)
}

/// `めいそう_boost_attacker_spa_spd` (`:3169`)。
pub fn めいそう_boost_attacker_spa_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spa, 1), (Stat::Spd, 1)], 1.0)
}

/// `メロメロ_apply` (`:3173`)。
pub fn メロメロ_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Attract, VolatileInit::default(), 1.0)
}

/// `メロメロ_check_gender` (`:3178`, ON_TRY_MOVE_2): 性別不明・同性なら失敗。
pub fn メロメロ_check_gender(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let ag = b.mon(c.attacker).gender;
    let dg = b.mon(def(c)).gender;
    if dg == Gender::None || ag == Gender::None || ag == dg {
        return fail(b, c, "メロメロ_性別不一致");
    }
    HR::cont(v)
}

/// `もりののろい_apply` (`:3194`)。
pub fn もりののろい_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(
        b,
        c,
        v,
        Volatile::ForestsCurse,
        VolatileInit::default(),
        1.0,
    )
}

/// `もりののろい_can_apply` (`:3199`)。
pub fn もりののろい_can_apply(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let m = b.mon(def(c));
    if m.has_type(Type::Grass) || m.is_terastallized {
        return fail(b, c, "もりののろい");
    }
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;
    use crate::state::{Command, LastMove, PokemonBuild};

    #[test]
    fn substitute_costs_quarter_and_blocks_reuse() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Substitute);
        let me = c.attacker;
        let max = b.mon(me).max_hp();
        assert_eq!(みがわり_check(&mut b, &mut c, true), HR::cont(true));
        みがわり_apply(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.mon(me).hp, max - max / 4);
        assert_eq!(b.mon(me).sub_hp(), max / 4);
        assert_eq!(みがわり_check(&mut b, &mut c, true), HR::stop(false));
    }

    #[test]
    fn protect_consecutive_fails_unless_previous_failed() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Protect);
        let me = c.attacker;
        assert_eq!(
            まもる系_連続使用失敗チェック(&mut b, &mut c, true),
            HR::cont(true)
        );
        b.mon_mut(me).last_move = Some(LastMove {
            id: Move::Protect,
            slot: None,
        });
        assert_eq!(
            まもる系_連続使用失敗チェック(&mut b, &mut c, true),
            HR::stop(false)
        );
        b.mon_mut(me).mem_switch.failed_or_immobile = true;
        assert_eq!(
            まもる系_連続使用失敗チェック(&mut b, &mut c, true),
            HR::cont(true)
        );
    }

    #[test]
    fn destiny_bond_consecutive() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::DestinyBond);
        b.mon_mut(c.attacker).last_move = Some(LastMove {
            id: Move::DestinyBond,
            slot: None,
        });
        assert_eq!(
            みちづれ_連続使用失敗チェック(&mut b, &mut c, true),
            HR::stop(false)
        );
    }

    #[test]
    fn soak_and_magic_powder_fail_on_same_single_type() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Soak);
        assert_eq!(みずびたし_can_apply(&mut b, &mut c, true), HR::stop(false));
        let mut c = attack_ctx(&b, 1, Move::Soak);
        assert_eq!(みずびたし_can_apply(&mut b, &mut c, true), HR::cont(true));
        let mut c = attack_ctx(&b, 0, Move::MagicPowder);
        assert_eq!(まほうのこな_can_apply(&mut b, &mut c, true), HR::cont(true));
    }

    #[test]
    fn reflect_type_copies_and_detects_same() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::ReflectType);
        assert_eq!(ミラータイプ_can_apply(&mut b, &mut c, true), HR::cont(true));
        ミラータイプ_apply(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.mon(c.attacker).types().as_slice(), &[Type::Water]);
        assert_eq!(
            ミラータイプ_can_apply(&mut b, &mut c, true),
            HR::stop(false)
        );
    }

    #[test]
    fn attract_gender_check() {
        let mut p0 = PokemonBuild::new(Species::Snorlax);
        p0.gender = Gender::Male;
        let mut p1 = PokemonBuild::new(Species::Magikarp);
        p1.gender = Gender::Male;
        let mut b = battle_with(p0, p1);
        let mut c = attack_ctx(&b, 0, Move::Attract);
        assert_eq!(メロメロ_check_gender(&mut b, &mut c, true), HR::stop(false));
        b.mon_mut(c.defender.unwrap()).gender = Gender::Female;
        assert_eq!(メロメロ_check_gender(&mut b, &mut c, true), HR::cont(true));
    }

    #[test]
    fn magic_room_toggles() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::MagicRoom);
        マジックルーム_activate_global_field(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.field_count(Field::MagicRoom, None), 5);
        let r = マジックルーム_activate_global_field(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(r.value, PyVal::Bool(true));
        assert_eq!(b.field_count(Field::MagicRoom, None), 0);
    }

    #[test]
    fn lunar_dance_needs_bench_and_faints() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::LunarDance);
        assert_eq!(
            みかづきのまい_can_apply(&mut b, &mut c, true),
            HR::stop(false)
        );
        let mut b = battle3(&[Species::Snorlax, Species::Eevee], &[Species::Magikarp]);
        let mut c = attack_ctx(&b, 0, Move::LunarDance);
        assert_eq!(
            みかづきのまい_can_apply(&mut b, &mut c, true),
            HR::cont(true)
        );
        みかづきのまい_apply(&mut b, &mut c, PyVal::Bool(true));
        assert!(b.mon(c.attacker).fainted());
        assert_eq!(b.field_count(Field::LunarDance, Some(0)), 1);
    }

    #[test]
    fn shed_tail_like_clangorous_soul_costs_only_on_change() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::FilletAway);
        let me = c.attacker;
        let max = b.mon(me).max_hp();
        みをけずる_apply(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.mon(me).hp, max - max / 2);
        b.mon_mut(me).boosts = [0, 6, 0, 6, 0, 6, 0, 0];
        let hp = b.mon(me).hp;
        let r = みをけずる_apply(&mut b, &mut c, PyVal::Bool(true));
        assert!(!r.value.truthy());
        assert_eq!(b.mon(me).hp, hp);
    }

    #[test]
    fn copycat_uses_last_move_and_restores() {
        let mut b = battle_with(
            mon(Species::Snorlax, Move::Copycat),
            mon(Species::Magikarp, Move::Growl),
        );
        let mut c = attack_ctx(&b, 0, Move::Copycat);
        assert_eq!(まねっこ_can_use(&mut b, &mut c, true), HR::stop(false));
        b.last_used_move = Some(Move::Protect);
        assert_eq!(まねっこ_can_use(&mut b, &mut c, true), HR::stop(false));
        b.last_used_move = Some(Move::Growl);
        assert_eq!(まねっこ_can_use(&mut b, &mut c, true), HR::cont(true));
        まねっこ_execute(&mut b, &mut c, PyVal::Bool(true));
        assert_eq!(b.mon(foe_of(&b, 0)).boosts[Stat::Atk as usize], -1);
        assert!(!b.mon(c.attacker).mem_turn.copycat_active);
    }

    #[test]
    fn calm_mind_turn() {
        let mut b = battle_with(
            mon(Species::Snorlax, Move::CalmMind),
            mon(Species::Magikarp, Move::Splash),
        );
        b.step([Command::Move(0), Command::Move(0)]);
        let me = active(&b, 0);
        assert_eq!(b.mon(me).boosts[Stat::Spa as usize], 1);
        assert_eq!(b.mon(me).boosts[Stat::Spd as usize], 1);
    }
}
