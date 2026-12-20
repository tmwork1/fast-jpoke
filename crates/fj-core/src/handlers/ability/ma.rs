//! `handlers/ability.py`: 先頭が「ma」行の関数 (H-ab2)。

use crate::event::EffectRef;
#[allow(unused_imports)]
use crate::handlers::prelude::*;
use crate::state::{AbilityStateKind, HpPolicy, Interrupt, Subject};

use super::common::{
    _activate_terrain, _announce_ability_triggered, _modify_by_move_condition, _prevent_volatile,
};
use super::ta::{_cure_ailment_on_enable, _cure_volatile_on_enable, _overwrite_ability_on_contact};

/// `_メガソーラー_WEATHER_SETTING_MOVES` (`handlers/ability.py:77`)。
const _メガソーラー_WEATHER_SETTING_MOVES: [Move; 5] = [
    Move::SunnyDay,
    Move::RainDance,
    Move::Sandstorm,
    Move::Snowscape,
    Move::ChillyReception,
];

/// `マイティチェンジ_change_form` (`:4180`, ON_SWITCH_OUT)。
pub fn マイティチェンジ_change_form(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("マイティチェンジ: source が無い");
    let m = b.mon_mut(mon);
    if m.species == Species::Palafin
        && m.alive()
        && m.set_form_ex(Species::PalafinHero, HpPolicy::KeepAbsolute, false)
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `マイペース_block_intimidate` (`:4189`, ON_BEFORE_MODIFY_STAT)。
pub fn マイペース_block_intimidate(
    _b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    if c.stat_reason == StatReason::Intimidate {
        return HR::cont(StatDelta::new());
    }
    HR::cont(v)
}

/// `マイペース_cure_confusion_on_enable` (`:4196`, ON_ABILITY_ENABLED)。
pub fn マイペース_cure_confusion_on_enable(
    b: &mut Battle,
    c: &mut EventCtx,
    _v: (),
) -> HR<()> {
    _cure_volatile_on_enable(b, c, &[Volatile::Confusion])
}

/// `マイペース_prevent_volatile` (`:4204`, ON_BEFORE_APPLY_VOLATILE)。
pub fn マイペース_prevent_volatile(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    _prevent_volatile(b, c, v, Some(&[Volatile::Confusion]))
}

/// `マグマのよろい_cure_freeze_on_enable` (`:4208`, ON_ABILITY_ENABLED)。
pub fn マグマのよろい_cure_freeze_on_enable(
    b: &mut Battle,
    c: &mut EventCtx,
    _v: (),
) -> HR<()> {
    _cure_ailment_on_enable(b, c, &[Ailment::Freeze])
}

/// `まけんき_boost_atk_on_stat_drop` (`:4216`, ON_MODIFY_STAT): 下がった能力の数だけ こうげき +2。
pub fn まけんき_boost_atk_on_stat_drop(
    b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    let n = v.iter().filter(|(_, d)| *d < 0).count();
    if n > 0 && c.source != c.target {
        let t = c.target.expect("まけんき: target が無い");
        for _ in 0..n {
            if !b
                .modify_stats(t, &[(Stat::Atk, 2)], c.source, StatReason::None)
                .is_empty()
            {
                _announce_ability_triggered(b, t);
            }
        }
    }
    HR::cont(v)
}

/// `マジシャン_steal_item` (`:4252`, ON_DAMAGE_HIT)。なげつける は除外。
pub fn マジシャン_steal_item(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    if c.mv.id == Move::Fling {
        return HR::cont(v);
    }
    let def = c.defender.expect("マジシャン: defender が無い");
    let fainted = b.mon(def).fainted();
    b.take_item(def, fainted);
    HR::cont(v)
}

/// `マジックガード_ignore_damage` (`:4263`, ON_MODIFY_NON_MOVE_DAMAGE)。
pub fn マジックガード_ignore_damage(_b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    if !matches!(
        c.hp_reason,
        HpReason::MoveDamage
            | HpReason::PainSplit
            | HpReason::SelfAttack
            | HpReason::SelfCost
            | HpReason::Perish
    ) {
        return HR::cont(0);
    }
    HR::cont(v)
}

/// `マジックミラー_reflect` (`:4271`, ON_CHECK_REFLECT): 値は `move.is_reflectable` に置き換わる。
pub fn マジックミラー_reflect(b: &mut Battle, c: &mut AttackCtx, _v: bool) -> HR<bool> {
    let v = c.mv.category == MoveCategory::Status
        && matches!(c.mv.id.data().target, MoveTarget::Foe | MoveTarget::FoeSide)
        && !c.mv.has_flag(MoveFlag::Unreflectable);
    if v {
        _announce_ability_triggered(b, c.defender.expect("マジックミラー: defender が無い"));
    }
    HR::cont(v)
}

/// `マルチスケイル_reduce_damage` (`:4279`, ON_CALC_DAMAGE_MODIFIER)。
pub fn マルチスケイル_reduce_damage(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let d = b.mon(c.defender.expect("マルチスケイル: defender が無い"));
    let mut v = v;
    if d.hp == d.max_hp() && c.mv.id != Move::ConfusionSelfHit {
        v = apply_fixed_modifier(v as i64, 2048) as i32;
    }
    HR::cont(v)
}

fn _plate_type(item: Item) -> Option<Type> {
    fj_data::PLATE_TO_TYPE
        .iter()
        .find(|(i, _)| *i == item)
        .map(|x| x.1)
}

/// `マルチタイプ_apply_type` (`:4292`, ON_SWITCH_IN) = `_apply_multitype` (`:4878`)。
pub fn マルチタイプ_apply_type(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let m = b.mon_mut(c.source.expect("マルチタイプ: source が無い"));
    let item = if m.has_item(None, false) {
        m.item.name()
    } else {
        Item::None
    };
    m.mem_switch.ability_override_type = _plate_type(item);
    HR::cont(v)
}

/// `マルチタイプ_block_item_change` (`:4298`, ON_CHECK_ITEM_CHANGE) + `_block_item_change` (`:4883`)。
/// 防がない場合も値は True に置き換わる (jpoke どおり)。
pub fn マルチタイプ_block_item_change(
    b: &mut Battle,
    c: &mut EventCtx,
    _v: bool,
) -> HR<bool> {
    let mon = c.target.expect("マルチタイプ: target が無い");
    if c.is_exchange && _plate_type(b.mon(b.foe(mon)).item.name()).is_some() {
        return HR::stop(false);
    }
    let m = b.mon(mon);
    let item = if m.has_item(None, false) {
        m.item.name()
    } else {
        Item::None
    };
    if _plate_type(item).is_some() {
        return HR::stop(false);
    }
    HR::cont(true)
}

/// `ミイラ_overwrite_attacker_ability` (`:4337`, ON_DAMAGE_HIT)。
pub fn ミイラ_overwrite_attacker_ability(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if _overwrite_ability_on_contact(b, c, Ability::Mummy) {
        _announce_ability_triggered(b, c.defender.expect("ミイラ: defender が無い"));
    }
    HR::cont(v)
}

/// `ミストメイカー_activate_terrain` (`:4344`)。
pub fn ミストメイカー_activate_terrain(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _activate_terrain(b, c.source, v, Terrain::MistyTerrain, 5)
}

/// `みずがため_boost_B_on_water` (`:4348`, ON_DAMAGE_HIT)。
pub fn みずがため_boost_B_on_water(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    if c.mv.ty != Type::Water {
        return HR::cont(v);
    }
    let mon = c.defender.expect("みずがため: defender が無い");
    if !b
        .modify_stats(mon, &[(Stat::Def, 2)], Some(c.attacker), StatReason::None)
        .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `みずのベール_cure_burn_on_enable` (`:4358`, ON_ABILITY_ENABLED / ON_SWITCH_IN)。
pub fn みずのベール_cure_burn_on_enable(b: &mut Battle, c: &mut EventCtx, _v: ()) -> HR<()> {
    _cure_ailment_on_enable(b, c, &[Ailment::Burn])
}

/// `ミラクルスキン_reduce_accuracy` (`:4371`, ON_MODIFY_ACCURACY)。
pub fn ミラクルスキン_reduce_accuracy(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    match v {
        Some(x) if !c.mv.is_attack() => HR::cont(Some(x.min(50))),
        _ => HR::cont(v),
    }
}

/// `ミラーアーマー_reflect_stat_drop` (`:4378`, ON_BEFORE_MODIFY_STAT)。
pub fn ミラーアーマー_reflect_stat_drop(
    b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    if !c.is_foe_target() || c.stat_reason == StatReason::MirrorArmor {
        return HR::cont(v);
    }
    let drops: StatDelta = v.iter().copied().filter(|&(_, d)| d < 0).collect();
    if drops.is_empty() {
        return HR::cont(v);
    }
    let target = c.target.expect("ミラーアーマー: target が無い");
    let source = c.source.expect("ミラーアーマー: source が無い");
    let changed = b.modify_stats(source, &drops, Some(target), StatReason::MirrorArmor);
    let v: StatDelta = v.into_iter().filter(|&(_, d)| d > 0).collect();
    if !changed.is_empty() {
        _announce_ability_triggered(b, target);
    }
    if b.mon(target).item.name() == Item::EjectPack {
        let seat = target.seat();
        if b.has_available_bench(seat) {
            b.state_mut(seat).interrupt = Interrupt::EjectpackRequested;
        }
    }
    HR::cont(v)
}

/// ムラっけ用 `modify_stats(..., reason="ムラっけ")`。jpoke の StatChangeReason に無い文字列を渡しているため
/// `StatReason` で表せない (ctx.stat_change_reason を比較するハンドラは全て不一致 = `StatReason::None` と同値)。
/// engine `Battle::modify_stats` (`core/status_manager.py:136-192`) と同手順で、ログの display_reason のみ "ムラっけ"。
/// 共通化候補 (契約に `StatReason::Moody` を足せば不要)。
fn _modify_stats_moody(b: &mut Battle, target: MonRef, stat: Stat, delta: i8) -> bool {
    let mut ctx = EventCtx {
        target: Some(target),
        source: Some(target),
        ..Default::default()
    };
    let stats = b.emit::<ev::OnBeforeModifyStat>(&mut ctx, stats(&[(stat, delta)]));
    let mut actual = StatDelta::new();
    for &(s, value) in &stats {
        if value == 0 {
            continue;
        }
        let a = b.mon_mut(target).modify_stat(s, value);
        if a == 0 {
            continue;
        }
        if let Some(e) = actual.iter_mut().find(|(x, _)| *x == s) {
            e.1 = a;
        } else {
            actual.push((s, a));
        }
    }
    let reason = ReasonStr::Static("ムラっけ");
    if !actual.is_empty() {
        let m = b.mon_mut(target);
        if actual.iter().any(|(_, v)| *v < 0) {
            m.mem_turn.stat_lowered = true;
        }
        if actual.iter().any(|(_, v)| *v > 0) {
            m.mem_turn.stat_raised = true;
        }
        let payload = Payload::StatChange {
            stats: actual.clone(),
            source: Some(b.mon(target).name()),
            reason,
        };
        b.log(LogSrc::Mon(target), LogCode::StatChanged, payload);
        b.emit::<ev::OnModifyStat>(&mut ctx, actual.clone());
    } else {
        let payload = Payload::Failure { mv: None, reason };
        b.log(LogSrc::Mon(target), LogCode::StatChangeBlocked, payload);
    }
    !actual.is_empty()
}

/// `ムラっけ_boost_stats` (`:4407`, ON_TURN_END)。[R] 上げ候補があれば choice、下げ候補があれば choice。
pub fn ムラっけ_boost_stats(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    const STATS: [Stat; 5] = [Stat::Atk, Stat::Def, Stat::Spa, Stat::Spd, Stat::Spe];
    let mon = c.source.expect("ムラっけ: source が無い");
    let mut raised: Option<Stat> = None;
    let mut changed = false;

    let up: arrayvec::ArrayVec<Stat, 5> = STATS
        .into_iter()
        .filter(|s| b.mon(mon).boosts[s.idx()] < 6)
        .collect();
    if !up.is_empty() {
        let s = up[b.rng().choice_index(up.len())];
        raised = Some(s);
        changed = _modify_stats_moody(b, mon, s, 2) || changed;
    }
    let down: arrayvec::ArrayVec<Stat, 5> = STATS
        .into_iter()
        .filter(|s| b.mon(mon).boosts[s.idx()] > -6 && Some(*s) != raised)
        .collect();
    if !down.is_empty() {
        let s = down[b.rng().choice_index(down.len())];
        changed = _modify_stats_moody(b, mon, s, -1) || changed;
    }
    if changed {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// 天候スロットの owner (0, 1) に対する register / unregister (`Field.register_handlers` / `unregister_handlers`)。
fn _weather_handlers(b: &mut Battle, w: Weather, register: bool) {
    let f = w.field();
    let enabled = b.weather.slots[w as usize].disabled.is_empty();
    for o in 0..2u8 {
        if register {
            b.register_effect(EffectRef::Field(f), enabled, Subject::Seat(o));
        } else {
            b.unregister_effect(EffectRef::Field(f), Subject::Seat(o));
        }
    }
}

/// `メガソーラー_activate` (`:4430`, ON_SETUP_MOVE): 技使用前に天候を はれ に仮想上書き (change_version は進めない)。
pub fn メガソーラー_activate(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    if _メガソーラー_WEATHER_SETTING_MOVES.contains(&c.mv.id) {
        return HR::cont(v);
    }
    let mon = c.attacker;
    if b.mon(mon).ability.weather_override_depth == 0 {
        let original = b.weather.current;
        let sun_count = b.weather.slots[Weather::Sun as usize].count;
        {
            let a = &mut b.mon_mut(mon).ability;
            a.saved_weather = original;
            a.saved_weather_count = sun_count;
        }
        if original != Weather::Sun {
            if b.weather.slots[original as usize].is_active() {
                _weather_handlers(b, original, false);
            }
            b.weather.slots[Weather::Sun as usize].count = 1;
            _weather_handlers(b, Weather::Sun, true);
        }
        b.weather.current = Weather::Sun;
        let ver = b.weather.change_version;
        let a = &mut b.mon_mut(mon).ability;
        a.saved_weather_version = ver;
        a.state = AbilityStateKind::Active;
    }
    b.mon_mut(mon).ability.weather_override_depth += 1;
    HR::cont(v)
}

/// `メガソーラー_deactivate` (`:4466`, ON_TEARDOWN_MOVE)。
pub fn メガソーラー_deactivate(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    if _メガソーラー_WEATHER_SETTING_MOVES.contains(&c.mv.id) {
        return HR::cont(v);
    }
    let mon = c.attacker;
    if b.mon(mon).ability.state != AbilityStateKind::Active {
        return HR::cont(v);
    }
    let a = &mut b.mon_mut(mon).ability;
    a.weather_override_depth -= 1;
    if a.weather_override_depth > 0 {
        return HR::cont(v);
    }
    let (saved_ver, original, saved_count) = (
        a.saved_weather_version,
        a.saved_weather,
        a.saved_weather_count,
    );
    if b.weather.change_version == saved_ver {
        if original != Weather::Sun {
            _weather_handlers(b, Weather::Sun, false);
            b.weather.slots[Weather::Sun as usize].count = saved_count;
            if b.weather.slots[original as usize].is_active() {
                _weather_handlers(b, original, true);
            }
        }
        b.weather.current = original;
    }
    let a = &mut b.mon_mut(mon).ability;
    a.state = AbilityStateKind::None;
    a.saved_weather = Weather::None;
    a.saved_weather_count = 0;
    a.saved_weather_version = 0;
    HR::cont(v)
}

/// `メガソーラー_force_weather_enabled` (`:4508`, ON_CHECK_WEATHER_ENABLED)。
pub fn メガソーラー_force_weather_enabled(
    b: &mut Battle,
    c: &mut EventCtx,
    v: bool,
) -> HR<bool> {
    if b.mon(c.source.expect("メガソーラー: source が無い"))
        .ability
        .state
        == AbilityStateKind::Active
    {
        return HR::stop(true);
    }
    HR::cont(v)
}

/// `メガランチャー_modify_power` (`:4515`, ON_CALC_POWER_MODIFIER)。
pub fn メガランチャー_modify_power(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _modify_by_move_condition(&c.mv, v, 6144, None, Some(MoveFlag::Pulse))
}

/// `メロメロボディ_maybe_infatuate_attacker` (`:4520`, ON_DAMAGE_HIT)。[R] 条件を満たせば random() 1 回。
pub fn メロメロボディ_maybe_infatuate_attacker(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    use crate::state::Gender;
    let attacker = c.attacker;
    let defender = c.defender.expect("メロメロボディ: defender が無い");
    let (ag, dg) = (b.mon(attacker).gender, b.mon(defender).gender);
    if dg != Gender::None
        && ag != Gender::None
        && ag != dg
        && b.is_contact_reaction(c)
        && b.rng().random() < 0.3
    {
        let init = VolatileInit {
            source: Some(defender),
            ..Default::default()
        };
        if b.apply_volatile(attacker, Volatile::Attract, init) {
            _announce_ability_triggered(b, defender);
        }
    }
    HR::cont(v)
}

/// `めんえき_cure_poison_on_enable` (`:4541`, ON_ABILITY_ENABLED)。
pub fn めんえき_cure_poison_on_enable(b: &mut Battle, c: &mut EventCtx, _v: ()) -> HR<()> {
    _cure_ailment_on_enable(b, c, &[Ailment::Poison, Ailment::Toxic])
}

/// `ものひろい_pickup_foe_item` (`:4549`, ON_TURN_END)。
pub fn ものひろい_pickup_foe_item(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let Some(mon) = c.source else {
        return HR::cont(v);
    };
    if b.mon(mon).has_item(None, false) {
        return HR::cont(v);
    }
    let foe = b.foe(mon);
    let mem = &b.mon(foe).mem_battle;
    if mem.last_lost_item_turn != b.turn {
        return HR::cont(v);
    }
    let item = mem.last_lost_item;
    if item == Item::None {
        return HR::cont(v);
    }
    if b.gain_item(mon, item) {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `もふもふ_modify_damage` (`:4566`, ON_CALC_DAMAGE_MODIFIER)。
pub fn もふもふ_modify_damage(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if b.is_contact(c) {
        v = apply_fixed_modifier(v as i64, 2048) as i32;
    }
    if c.mv.ty == Type::Fire {
        v = apply_fixed_modifier(v as i64, 8192) as i32;
    }
    HR::cont(v)
}

/// `もらいび_block_fire` (`:4575`, ON_BEFORE_APPLY_MOVE)。
pub fn もらいび_block_fire(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if c.mv.id.data().target != MoveTarget::Foe || c.mv.ty != Type::Fire {
        return HR::cont(v);
    }
    let def = c.defender.expect("もらいび: defender が無い");
    let init = VolatileInit {
        source: Some(def),
        ..Default::default()
    };
    b.apply_volatile(def, Volatile::FlashFire, init);
    _announce_ability_triggered(b, def);
    let payload = Payload::Failure {
        mv: Some(c.mv.id),
        reason: ReasonStr::Static("もらいび"),
    };
    b.log(LogSrc::Mon(c.attacker), LogCode::MoveImmuned, payload);
    HR::stop(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;

    fn with_ability(sp: Species, a: Ability) -> crate::state::PokemonBuild {
        let mut p = mon(sp, Move::Tackle);
        p.ability = a;
        p
    }

    /// jpoke: まけんき はいかくで こうげき -1 → +2。
    #[test]
    fn defiant_on_intimidate() {
        let b = battle_with(
            with_ability(Species::Pikachu, Ability::Intimidate),
            with_ability(Species::Pikachu, Ability::Defiant),
        );
        assert_eq!(b.mon(foe_of(&b, 0)).boosts[Stat::Atk.idx()], 1);
        assert!(!b.unsupported);
    }

    #[test]
    fn own_tempo_blocks_intimidate() {
        let b = battle_with(
            with_ability(Species::Pikachu, Ability::Intimidate),
            with_ability(Species::Pikachu, Ability::OwnTempo),
        );
        assert_eq!(b.mon(foe_of(&b, 0)).boosts[Stat::Atk.idx()], 0);
    }

    #[test]
    fn mirror_armor_reflects_intimidate() {
        let b = battle_with(
            with_ability(Species::Pikachu, Ability::Intimidate),
            with_ability(Species::Pikachu, Ability::MirrorArmor),
        );
        assert_eq!(b.mon(foe_of(&b, 0)).boosts[Stat::Atk.idx()], 0);
        assert_eq!(b.mon(active(&b, 0)).boosts[Stat::Atk.idx()], -1);
    }

    #[test]
    fn magic_guard_reasons() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = EventCtx {
            target: Some(active(&b, 0)),
            hp_reason: HpReason::Burn,
            ..Default::default()
        };
        assert_eq!(マジックガード_ignore_damage(&mut b, &mut c, -10).value, 0);
        c.hp_reason = HpReason::MoveDamage;
        assert_eq!(マジックガード_ignore_damage(&mut b, &mut c, -10).value, -10);
    }

    #[test]
    fn multiscale_full_hp() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            マルチスケイル_reduce_damage(&mut b, &mut c, 4096).value,
            2048
        );
        let d = foe_of(&b, 0);
        b.mon_mut(d).hp -= 1;
        assert_eq!(
            マルチスケイル_reduce_damage(&mut b, &mut c, 4096).value,
            4096
        );
    }

    #[test]
    fn moody_two_choices() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let m = active(&b, 0);
        let mut r = b.clone();
        let up = r.rng().choice_index(5);
        let down = r.rng().choice_index(4);
        let mut c = EventCtx::source(m);
        ムラっけ_boost_stats(&mut b, &mut c, ());
        let st = [Stat::Atk, Stat::Def, Stat::Spa, Stat::Spd, Stat::Spe];
        let raised = st[up];
        let rest: Vec<Stat> = st.into_iter().filter(|s| *s != raised).collect();
        assert_eq!(b.mon(m).boosts[raised.idx()], 2);
        assert_eq!(b.mon(m).boosts[rest[down].idx()], -1);
        assert_eq!(b.rng().random(), r.rng().random());
    }

    #[test]
    fn mega_sol_override_and_restore() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        b.apply_weather(Weather::Rain, 5, None);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        メガソーラー_activate(&mut b, &mut c, ());
        assert_eq!(b.weather.current, Weather::Sun);
        assert_eq!(b.weather(), Weather::Sun);
        メガソーラー_deactivate(&mut b, &mut c, ());
        assert_eq!(b.weather.current, Weather::Rain);
        assert_eq!(b.weather.slots[Weather::Sun as usize].count, 0);
        assert_eq!(b.weather.slots[Weather::Rain as usize].count, 5);
    }

    #[test]
    fn flash_fire_absorbs() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Flamethrower);
        assert_eq!(もらいび_block_fire(&mut b, &mut c, true), HR::stop(false));
        assert!(b.mon(foe_of(&b, 0)).has_volatile(Volatile::FlashFire));
    }

    #[test]
    fn mummy_overwrites_on_contact() {
        let mut b = battle_with(
            mon(Species::Pikachu, Move::Tackle),
            with_ability(Species::Pikachu, Ability::Mummy),
        );
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        ミイラ_overwrite_attacker_ability(&mut b, &mut c, PyVal::Int(1));
        assert_eq!(b.mon(active(&b, 0)).ability.id, Ability::Mummy);
    }

    #[test]
    fn miracle_skin_caps_status() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Growl);
        assert_eq!(
            ミラクルスキン_reduce_accuracy(&mut b, &mut c, Some(100)).value,
            Some(50)
        );
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            ミラクルスキン_reduce_accuracy(&mut b, &mut c, Some(100)).value,
            Some(100)
        );
    }
}
