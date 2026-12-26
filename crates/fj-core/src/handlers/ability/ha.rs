//! `handlers/ability.py`: 先頭が「ha」行の関数 (H-ab2)。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

use super::common::*;
use super::common::{
    _activate_terrain, _activate_weather, _announce_ability_triggered, _block_stat_drop_by_foe,
    _modify_by_move_condition, _prevent_ailment, _prevent_volatile,
};

/// `_PROTECT_VOLATILES` (`handlers/ability.py:66`)。
const _PROTECT_VOLATILES: [Volatile; 8] = [
    Volatile::Protect,
    Volatile::BanefulBunker,
    Volatile::KingsShield,
    Volatile::SilkTrap,
    Volatile::BurningBulwark,
    Volatile::SpikyShield,
    Volatile::QuickGuard,
    Volatile::WideGuard,
];

/// `_EFFECT_SPORE_AILMENTS` (`:71`)。
const _EFFECT_SPORE_AILMENTS: [(f64, Ailment); 3] = [
    (0.09, Ailment::Poison),
    (0.19, Ailment::Paralysis),
    (0.30, Ailment::Sleep),
];

/// `_BARRIER_SCREENS` (`:3486`)。
const _BARRIER_SCREENS: [SideField; 3] = [
    SideField::Reflect,
    SideField::LightScreen,
    SideField::AuroraVeil,
];

/// `_BEAST_BOOST_ORDER` (`:3649`)。
const _BEAST_BOOST_ORDER: [Stat; 5] = [Stat::Atk, Stat::Def, Stat::Spa, Stat::Spd, Stat::Spe];

/// 防御側の特性で技を無効化する共通形 (ぼうおん/ぼうじん/ぼうだん: 特性表示 → MOVE_IMMUNED → False/stop)。
fn _immune_by_ability(b: &mut Battle, c: &AttackCtx, reason: &'static str) -> HR<bool> {
    _announce_ability_triggered(b, c.defender.expect("defender が無い"));
    let payload = Payload::Failure {
        mv: Some(c.mv.id),
        reason: ReasonStr::Static(reason),
    };
    b.log(LogSrc::Mon(c.attacker), LogCode::MoveImmuned, payload);
    HR::stop(false)
}

/// `はがねつかい_modify_atk` (`:3191`, ON_CALC_ATK_MODIFIER)。
pub fn はがねつかい_modify_atk(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _modify_by_move_condition(&c.mv, v, 6144, Some(Type::Steel), None)
}

/// `はがねのせいしん_modify_power` (`:3196`, ON_CALC_POWER_MODIFIER)。
pub fn はがねのせいしん_modify_power(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_by_move_condition(&c.mv, v, 6144, Some(Type::Steel), None)
}

/// `はじまりのうみ_activate_weather` (`:3201`)。
pub fn はじまりのうみ_activate_weather(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _activate_weather(b, c.source, v, Weather::PrimordialSea, 1)
}

/// `はじまりのうみ_deactivate_strong_weather` (`:3205`)。
pub fn はじまりのうみ_deactivate_strong_weather(
    b: &mut Battle,
    c: &mut EventCtx,
    _v: (),
) -> HR<()> {
    _deactivate_strong_weather(b, c, Weather::PrimordialSea)
}

/// `はっこう_block_acc_drop` (`:3209`, ON_BEFORE_MODIFY_STAT)。
pub fn はっこう_block_acc_drop(
    _b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    HR::cont(_block_stat_drop_by_foe(v, c, Some(Stat::Accuracy)))
}

/// `はっこう_ignore_evasion` (`:3215`, ON_GET_STAT_RANK)。
pub fn はっこう_ignore_evasion(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    v: (i8, i8),
) -> HR<(i8, i8)> {
    HR::cont((v.0, 0))
}

/// `はとむね_block_B_drop` (`:3221`, ON_BEFORE_MODIFY_STAT)。
pub fn はとむね_block_B_drop(_b: &mut Battle, c: &mut EventCtx, v: StatDelta) -> HR<StatDelta> {
    HR::cont(_block_stat_drop_by_foe(v, c, Some(Stat::Def)))
}

/// `はどうのぼうご_reduce_damage` (`:3227`, ON_CALC_DAMAGE_MODIFIER)。
pub fn はどうのぼうご_reduce_damage(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _modify_by_move_condition(&c.mv, v, 2048, None, Some(MoveFlag::Contact))
}

/// `ハドロンエンジン_activate_terrain` (`:3234`)。
pub fn ハドロンエンジン_activate_terrain(
    b: &mut Battle,
    c: &mut EventCtx,
    v: (),
) -> HR<()> {
    _activate_terrain(b, c.source, v, Terrain::ElectricTerrain, 5)
}

/// `ハドロンエンジン_modify_atk` (`:3238`, ON_CALC_ATK_MODIFIER)。
pub fn ハドロンエンジン_modify_atk(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if b.terrain() == Terrain::ElectricTerrain && c.mv.category == MoveCategory::Special {
        v = apply_fixed_modifier(v as i64, 5461) as i32;
    }
    HR::cont(v)
}

/// `はやあし_modify_speed` (`:3248`, ON_CALC_SPEED): まひなら ×3 (後続の まひ_speed で 1/2)。
pub fn はやあし_modify_speed(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    let m = b.mon(c.source.expect("はやあし: source が無い"));
    if !m.ailment.is_active() {
        return HR::cont(v);
    }
    if m.has_ailment(&[Ailment::Paralysis]) {
        HR::cont(v * 3)
    } else {
        HR::cont(apply_fixed_modifier(v as i64, 6144) as i32)
    }
}

/// `はやおき_extra_decrement` (`:3269`, ON_TRY_ACTION)。
pub fn はやおき_extra_decrement(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let mon = c.attacker;
    let m = b.mon(mon);
    if m.mem_turn.sleep_talk_active {
        return HR::cont(v);
    }
    if !m.has_ailment(&[Ailment::Sleep]) {
        return HR::cont(v);
    }
    if !matches!(c.mv.id, Move::Snore | Move::SleepTalk) && m.has_volatile(Volatile::Confusion) {
        return HR::cont(v);
    }
    b.tick_ailment(mon);
    HR::cont(v)
}

/// `はやてのつばさ_modify_priority` (`:3295`, ON_MODIFY_MOVE_PRIORITY)。
pub fn はやてのつばさ_modify_priority(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let m = b.mon(c.attacker);
    if c.mv.ty == Type::Flying && m.hp == m.max_hp() {
        return HR::cont(v + 1);
    }
    HR::cont(v)
}

/// `はらぺこスイッチ_on_switch_out` (`:3306`, ON_SWITCH_OUT)。
pub fn はらぺこスイッチ_on_switch_out(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let m = b.mon_mut(c.source.expect("はらぺこスイッチ: source が無い"));
    if m.fainted() || !m.is_terastallized {
        m.ability.is_hangry = false;
    }
    HR::cont(v)
}

/// `はらぺこスイッチ_on_turn_end` (`:3322`, ON_TURN_END)。
pub fn はらぺこスイッチ_on_turn_end(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let m = b.mon_mut(c.source.expect("はらぺこスイッチ: source が無い"));
    if m.is_terastallized {
        return HR::cont(v);
    }
    m.ability.is_hangry = !m.ability.is_hangry;
    HR::cont(v)
}

/// `はりきり_modify_accuracy` (`:3332`, ON_MODIFY_ACCURACY)。
pub fn はりきり_modify_accuracy(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    match v {
        Some(x) if c.mv.category == MoveCategory::Physical && !c.mv.has_flag(MoveFlag::Ohko) => {
            HR::cont(Some(apply_fixed_modifier(x as i64, 3277) as i32))
        }
        _ => HR::cont(v),
    }
}

/// `はりきり_modify_atk` (`:3347`, ON_CALC_ATK_MODIFIER)。
pub fn はりきり_modify_atk(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if c.mv.category == MoveCategory::Physical {
        v = apply_fixed_modifier(v as i64, 6144) as i32;
    }
    HR::cont(v)
}

/// `はりこみ_modify_atk` (`:3354`, ON_CALC_ATK_MODIFIER)。
pub fn はりこみ_modify_atk(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let Some(def) = c.defender else {
        return HR::cont(v);
    };
    let st = b.state(def.seat());
    let mut v = v;
    if st.has_switched && !st.switched_in_by_faint {
        v = apply_fixed_modifier(v as i64, 8192) as i32;
    }
    HR::cont(v)
}

/// `はんすう_on_turn_end` (`:3370`, ON_TURN_END)。
pub fn はんすう_on_turn_end(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("はんすう: source が無い");
    let a = &mut b.mon_mut(mon).ability;
    if a.cud_chew_turns == 0 {
        return HR::cont(v);
    }
    a.cud_chew_turns -= 1;
    if a.cud_chew_turns > 0 {
        return HR::cont(v);
    }
    let item = a.cud_chew_item;
    a.cud_chew_item = Item::None;
    if item == Item::None || b.mon(mon).has_item(None, false) {
        return HR::cont(v);
    }
    _announce_ability_triggered(b, mon);
    b.suppress_berry_consumed = true;
    b.gain_item(mon, item);
    b.force_trigger_berry(mon, false);
    b.suppress_berry_consumed = false;
    HR::cont(v)
}

/// `はんすう_start_counter` (`:3411`, ON_BERRY_CONSUMED)。
pub fn はんすう_start_counter(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let item = c.item_name;
    let a = &mut b
        .mon_mut(c.source.expect("はんすう: source が無い"))
        .ability;
    a.cud_chew_item = item;
    a.cud_chew_turns = 2;
    HR::cont(v)
}

/// `ハードロック_reduce_effective` (`:3422`, ON_CALC_DAMAGE_MODIFIER)。
pub fn ハードロック_reduce_effective(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if b.is_super_effective(c) {
        v = apply_fixed_modifier(v as i64, 3072) as i32;
    }
    HR::cont(v)
}

/// `ばけのかわ_block_confusion_damage` (`:3429`, ON_MODIFY_NON_MOVE_DAMAGE)。
pub fn ばけのかわ_block_confusion_damage(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    if c.hp_reason != HpReason::SelfAttack {
        return HR::cont(v);
    }
    let mon = c.target.expect("ばけのかわ: target が無い");
    b.add_ability_disabled_reason(mon, DisableReason::Consumed);
    _announce_ability_triggered(b, mon);
    b.modify_hp(mon, HpDelta::Ratio(-1.0 / 8.0), None, HpReason::None);
    HR::cont(0)
}

/// `ばけのかわ_block_damage` (`:3450`, ON_MODIFY_MOVE_DAMAGE)。
pub fn ばけのかわ_block_damage(b: &mut Battle, c: &mut AttackCtx, _v: i32) -> HR<i32> {
    let def = c.defender.expect("ばけのかわ: defender が無い");
    b.add_ability_disabled_reason(def, DisableReason::Consumed);
    b.modify_hp(def, HpDelta::Ratio(-1.0 / 8.0), None, HpReason::None);
    b.mon_mut(def).mem_turn.hits_taken += 1;
    _announce_ability_triggered(b, def);
    HR::cont(0)
}

/// `バトルスイッチ_change_form` (`:3463`, ON_TRY_ACTION)。
pub fn バトルスイッチ_change_form(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let mon = c.attacker;
    let sp = b.mon(mon).species;
    let next = if sp == Species::Aegislash && c.mv.is_attack() {
        Some(Species::AegislashBlade)
    } else if sp == Species::AegislashBlade && c.mv.id == Move::KingsShield {
        Some(Species::Aegislash)
    } else {
        None
    };
    if let Some(n) = next {
        b.mon_mut(mon)
            .set_form(n, crate::state::HpPolicy::KeepAbsolute);
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `バトルスイッチ_revert_form` (`:3478`, ON_SWITCH_OUT)。
pub fn バトルスイッチ_revert_form(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let m = b.mon_mut(c.source.expect("バトルスイッチ: source が無い"));
    if m.species == Species::AegislashBlade {
        m.set_form(Species::Aegislash, crate::state::HpPolicy::KeepAbsolute);
    }
    HR::cont(v)
}

/// `バリアフリー_remove_screens` (`:3489`, ON_SWITCH_IN): 席 0 → 1 の順に各壁を解除。
pub fn バリアフリー_remove_screens(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("バリアフリー: source が無い");
    let mut triggered = false;
    for seat in 0..2u8 {
        for s in _BARRIER_SCREENS {
            if b.deactivate_side(seat, s) {
                triggered = true;
            }
        }
    }
    if triggered {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `ばんけん_block_blow` (`:3502`, ON_TRY_BLOW)。
pub fn ばんけん_block_blow(_b: &mut Battle, _c: &mut AttackCtx, _v: bool) -> HR<bool> {
    HR::stop(false)
}

/// `ばんけん_boost_atk_on_intimidate` (`:3514`, ON_BEFORE_MODIFY_STAT): いかくの atk 低下を +1 に。
pub fn ばんけん_boost_atk_on_intimidate(
    b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    if c.stat_reason != StatReason::Intimidate || !v.iter().any(|(s, _)| *s == Stat::Atk) {
        return HR::cont(v);
    }
    let t = c.target.expect("ばんけん: target が無い");
    if b.mon(t).boosts[Stat::Atk.idx()] < 6 {
        _announce_ability_triggered(b, t);
    }
    // {**value, "atk": 1}: 既存キーは位置を保って上書き
    let mut v = v;
    for e in v.iter_mut() {
        if e.0 == Stat::Atk {
            e.1 = 1;
        }
    }
    HR::cont(v)
}

/// `パステルベール_cure_poison_on_enable` (`:3529`, ON_ABILITY_ENABLED)。
pub fn パステルベール_cure_poison_on_enable(
    b: &mut Battle,
    c: &mut EventCtx,
    _v: (),
) -> HR<()> {
    super::common::_cure_ailment_on_enable(b, c, &[Ailment::Poison, Ailment::Toxic])
}

/// `パンクロック_modify_power` (`:3537`, ON_CALC_POWER_MODIFIER)。
pub fn パンクロック_modify_power(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _modify_by_move_condition(&c.mv, v, 5325, None, Some(MoveFlag::Sound))
}

/// `パンクロック_reduce_damage` (`:3544`, ON_CALC_DAMAGE_MODIFIER)。
pub fn パンクロック_reduce_damage(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _modify_by_move_condition(&c.mv, v, 2048, None, Some(MoveFlag::Sound))
}

/// `ひでり_activate_weather` (`:3554`)。
pub fn ひでり_activate_weather(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _activate_weather(b, c.source, v, Weather::Sun, 5)
}

/// `ひとでなし_modify_critical_rank` (`:3558`, ON_CALC_CRITICAL_RANK)。
pub fn ひとでなし_modify_critical_rank(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let d = b.mon(c.defender.expect("ひとでなし: defender が無い"));
    if d.has_ailment(&[Ailment::Poison, Ailment::Toxic]) {
        return HR::cont(10);
    }
    HR::cont(v)
}

/// `ひひいろのこどう_activate_weather` (`:3565`)。
pub fn ひひいろのこどう_activate_weather(
    b: &mut Battle,
    c: &mut EventCtx,
    v: (),
) -> HR<()> {
    _activate_weather(b, c.source, v, Weather::Sun, 5)
}

/// `ひひいろのこどう_modify_atk` (`:3569`, ON_CALC_ATK_MODIFIER)。
pub fn ひひいろのこどう_modify_atk(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if is_sunny(b.weather_for(c.attacker))
        && c.mv.category == MoveCategory::Physical
        && c.mv.id != Move::ConfusionSelfHit
    {
        v = apply_fixed_modifier(v as i64, 5461) as i32;
    }
    HR::cont(v)
}

/// `ひらいしん_absorb_electric` (`:3584`, ON_BEFORE_APPLY_MOVE)。
pub fn ひらいしん_absorb_electric(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    _apply_type_absorb(b, c, v, Type::Electric, 0.0, Some(&[(Stat::Spa, 1)]))
}

/// `ヒーリングシフト_modify_priority` (`:3589`, ON_MODIFY_MOVE_PRIORITY)。
pub fn ヒーリングシフト_modify_priority(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if c.mv.has_flag(MoveFlag::Heal) {
        return HR::cont(v + 3);
    }
    HR::cont(v)
}

/// `びびり_boost_spd_on_fear_move` (`:3596`, ON_DAMAGE_HIT)。
pub fn びびり_boost_spd_on_fear_move(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    if !matches!(c.mv.ty, Type::Dark | Type::Ghost | Type::Bug) {
        return HR::cont(v);
    }
    let mon = c.defender.expect("びびり: defender が無い");
    if !b
        .modify_stats(mon, &[(Stat::Spe, 1)], Some(c.attacker), StatReason::None)
        .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `びびり_boost_spd_on_intimidate` (`:3606`, ON_BEFORE_MODIFY_STAT)。
pub fn びびり_boost_spd_on_intimidate(
    b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    let mon = c.target.expect("びびり: target が無い");
    if c.stat_reason != StatReason::Intimidate
        || !v.iter().any(|(s, _)| *s == Stat::Atk)
        || b.mon(mon).boosts[Stat::Atk.idx()] <= -6
    {
        return HR::cont(v);
    }
    if !b
        .modify_stats(mon, &[(Stat::Spe, 1)], c.source, StatReason::None)
        .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `びんじょう_copy_stat_rise` (`:3629`, ON_MODIFY_STAT): 所持者は ctx.target の相手。
pub fn びんじょう_copy_stat_rise(
    b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    if matches!(
        c.stat_reason,
        StatReason::Opportunist | StatReason::MirrorHerb
    ) {
        return HR::cont(v);
    }
    let rises: StatDelta = v.iter().copied().filter(|&(_, d)| d > 0).collect();
    if rises.is_empty() {
        return HR::cont(v);
    }
    let target = c.target.expect("びんじょう: target が無い");
    let self_mon = b.foe(target);
    if !b
        .modify_stats(self_mon, &rises, Some(target), StatReason::Opportunist)
        .is_empty()
    {
        _announce_ability_triggered(b, self_mon);
    }
    HR::cont(v)
}

/// `ビーストブースト_boost_best_stat_on_ko` (`:3652`, ON_MOVE_KO)。同値は先頭 (Python max)。
pub fn ビーストブースト_boost_best_stat_on_ko(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let mon = c.attacker;
    let mut st = b.mon(mon).stats;
    if b.global.slots[GlobalField::WonderRoom as usize].is_active() {
        st.swap(Stat::Def.idx(), Stat::Spd.idx());
    }
    let mut best = _BEAST_BOOST_ORDER[0];
    for s in _BEAST_BOOST_ORDER {
        if st[s.idx()] > st[best.idx()] {
            best = s;
        }
    }
    if !b
        .modify_stats(mon, &[(best, 1)], Some(mon), StatReason::None)
        .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `ファーコート_boost_B` (`:3668`, ON_CALC_DEF_MODIFIER)。
pub fn ファーコート_boost_B(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if c.mv.id != Move::ConfusionSelfHit && b.deals_physical_damage(c.attacker, &c.mv) {
        v = apply_fixed_modifier(v as i64, 8192) as i32;
    }
    HR::cont(v)
}

/// `ふうりょくでんき_on_damage` (`:3681`, ON_HIT)。
pub fn ふうりょくでんき_on_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if !c.mv.has_flag(MoveFlag::Wind) || c.substitute_damage != 0 {
        return HR::cont(v);
    }
    let mon = c.defender.expect("ふうりょくでんき: defender が無い");
    b.apply_volatile(mon, Volatile::Charge, VolatileInit::default());
    _announce_ability_triggered(b, mon);
    HR::cont(v)
}

/// `ふうりょくでんき_on_field_activate` (`:3697`, ON_FIELD_ACTIVATE)。
pub fn ふうりょくでんき_on_field_activate(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Field,
) -> HR<Field> {
    let Some(mon) = c.source else {
        return HR::cont(v);
    };
    if !b.is_active(mon)
        || v != Field::Tailwind
        || !b.sides[mon.seat() as usize].slots[SideField::Tailwind as usize].is_active()
    {
        return HR::cont(v);
    }
    b.apply_volatile(mon, Volatile::Charge, VolatileInit::default());
    _announce_ability_triggered(b, mon);
    HR::cont(v)
}

/// `フェアリーオーラ_boost_power` (`:3712`, ON_CALC_POWER_MODIFIER)。
pub fn フェアリーオーラ_boost_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if c.mv.ty != Type::Fairy {
        return HR::cont(v);
    }
    let def = c.defender.expect("フェアリーオーラ: defender が無い");
    let aura_break = b.mon(c.attacker).ability.name() == Ability::AuraBreak
        || b.mon(def).ability.name() == Ability::AuraBreak;
    let m = if aura_break { 3072 } else { 5448 };
    HR::cont(apply_fixed_modifier(v as i64, m) as i32)
}

/// `フェアリースキン_modify_move_type` (`:3724`)。
pub fn フェアリースキン_modify_move_type(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Type,
) -> HR<Type> {
    _skin_modify_move_type(b, c, v, Type::Normal, Type::Fairy)
}

/// `フェアリースキン_modify_power` (`:3728`)。
pub fn フェアリースキン_modify_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _skin_boost_power(b, c, v, Type::Normal)
}

/// `ふかしのこぶし_bypass_protect` (`:3732`, ON_CHECK_PROTECT)。
pub fn ふかしのこぶし_bypass_protect(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    if b.is_contact(c) {
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `ふかしのこぶし_reduce_damage` (`:3739`, ON_CALC_PROTECT_MODIFIER)。
pub fn ふかしのこぶし_reduce_damage(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let blocked_by_protect =
        c.mv.id.data().target == MoveTarget::Foe && !c.mv.has_flag(MoveFlag::Unprotectable);
    if !b.is_contact(c) || !blocked_by_protect {
        return HR::cont(v);
    }
    let d = b.mon(c.defender.expect("ふかしのこぶし: defender が無い"));
    if !_PROTECT_VOLATILES.iter().any(|&x| d.has_volatile(x)) {
        return HR::cont(v);
    }
    HR::cont(1024)
}

/// `ふくがん_boost_accuracy` (`:3750`, ON_MODIFY_ACCURACY)。
pub fn ふくがん_boost_accuracy(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    match v {
        Some(x) if !c.mv.has_flag(MoveFlag::Ohko) => {
            HR::cont(Some(apply_fixed_modifier(x as i64, 5325) as i32))
        }
        _ => HR::cont(v),
    }
}

fn _boost_self(b: &mut Battle, mon: MonRef, stat: Stat) {
    if !b
        .modify_stats(mon, &[(stat, 1)], Some(mon), StatReason::None)
        .is_empty()
    {
        _announce_ability_triggered(b, mon);
    }
}

/// `ふくつのこころ_boost_spd_on_flinch` (`:3760`, ON_VOLATILE_START)。
pub fn ふくつのこころ_boost_spd_on_flinch(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    let Some(mon) = c.source else {
        return HR::cont(v);
    };
    if v != Volatile::Flinch {
        return HR::cont(v);
    }
    _boost_self(b, mon, Stat::Spe);
    HR::cont(v)
}

/// `ふくつのたて_boost_B` (`:3774`, ON_SWITCH_IN / ON_ABILITY_ENABLED): バトル中 1 回。
pub fn ふくつのたて_boost_B(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let Some(mon) = c.source else {
        return HR::cont(v);
    };
    b.add_ability_disabled_reason(mon, DisableReason::Consumed);
    _boost_self(b, mon, Stat::Def);
    HR::cont(v)
}

/// `ふしぎなうろこ_boost_B` (`:3785`, ON_CALC_DEF_MODIFIER)。
pub fn ふしぎなうろこ_boost_B(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let def = c.defender.expect("ふしぎなうろこ: defender が無い");
    let mut v = v;
    if b.mon(def).ailment.is_active()
        && c.mv.id != Move::ConfusionSelfHit
        && b.deals_physical_damage(c.attacker, &c.mv)
    {
        v = apply_fixed_modifier(v as i64, 6144) as i32;
    }
    HR::cont(v)
}

/// `ふしぎなまもり_block_non_effective` (`:3799`, ON_TRY_MOVE_1)。
pub fn ふしぎなまもり_block_non_effective(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    if !c.mv.is_attack() || c.mv.ty == Type::None || b.is_super_effective(c) {
        return HR::cont(v);
    }
    _immune_by_ability(b, c, "ふしぎなまもり")
}

/// `ふとうのけん_boost_A` (`:3820`, ON_SWITCH_IN / ON_ABILITY_ENABLED): バトル中 1 回。
pub fn ふとうのけん_boost_A(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let Some(mon) = c.source else {
        return HR::cont(v);
    };
    b.add_ability_disabled_reason(mon, DisableReason::Consumed);
    _boost_self(b, mon, Stat::Atk);
    HR::cont(v)
}

/// `ふみん_cure_sleep_on_enable` (`:3835`, ON_ABILITY_ENABLED / ON_SWITCH_IN)。
pub fn ふみん_cure_sleep_on_enable(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let Some(mon) = c.source else {
        return HR::cont(v);
    };
    if b.mon(mon).ailment.id.data().is_sleep && b.remove_ailment(mon) {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `ふみん_prevent_volatile` (`:3855`, ON_BEFORE_APPLY_VOLATILE)。
pub fn ふみん_prevent_volatile(b: &mut Battle, c: &mut EventCtx, v: Volatile) -> HR<Volatile> {
    _prevent_volatile(b, c, v, Some(&[Volatile::YawnState]))
}

/// `ふゆう_float` (`:3859`, ON_CHECK_FLOATING)。
pub fn ふゆう_float(_b: &mut Battle, _c: &mut EventCtx, _v: bool) -> HR<bool> {
    HR::cont(true)
}

/// `フラワーギフト_modify_atk` (`:3864`, ON_CALC_ATK_MODIFIER)。
pub fn フラワーギフト_modify_atk(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mut v = v;
    if is_sunny(b.weather_for(c.attacker)) && c.mv.category == MoveCategory::Physical {
        v = apply_fixed_modifier(v as i64, 6144) as i32;
    }
    HR::cont(v)
}

/// `フラワーギフト_modify_def` (`:3876`, ON_CALC_DEF_MODIFIER)。
pub fn フラワーギフト_modify_def(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let def = c.defender.expect("フラワーギフト: defender が無い");
    let mut v = v;
    if is_sunny(b.weather_for(def)) && !b.deals_physical_damage(c.attacker, &c.mv) {
        v = apply_fixed_modifier(v as i64, 6144) as i32;
    }
    HR::cont(v)
}

fn _is_grass_target(b: &Battle, c: &EventCtx) -> bool {
    c.target
        .is_some_and(|t| b.mon(t).types().contains(&Type::Grass))
}

/// `フラワーベール_prevent_ailment` (`:3888`, ON_BEFORE_APPLY_AILMENT)。
pub fn フラワーベール_prevent_ailment(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Ailment,
) -> HR<Ailment> {
    if !_is_grass_target(b, c) {
        return HR::cont(v);
    }
    _prevent_ailment(b, c, v, None)
}

/// `フラワーベール_prevent_stat_drop` (`:3896`, ON_BEFORE_MODIFY_STAT)。
pub fn フラワーベール_prevent_stat_drop(
    b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    if !_is_grass_target(b, c) {
        return HR::cont(v);
    }
    let filtered = _block_stat_drop_by_foe(v.clone(), c, None);
    if filtered != v {
        _announce_ability_triggered(b, c.target.expect("フラワーベール: target が無い"));
    }
    HR::cont(filtered)
}

/// `フラワーベール_prevent_volatile` (`:3911`, ON_BEFORE_APPLY_VOLATILE)。
pub fn フラワーベール_prevent_volatile(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    if !_is_grass_target(b, c) {
        return HR::cont(v);
    }
    _prevent_volatile(b, c, v, Some(&[Volatile::YawnState]))
}

/// `フリーズスキン_modify_move_type` (`:3919`)。
pub fn フリーズスキン_modify_move_type(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Type,
) -> HR<Type> {
    _skin_modify_move_type(b, c, v, Type::Normal, Type::Ice)
}

/// `フリーズスキン_modify_power` (`:3923`)。
pub fn フリーズスキン_modify_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _skin_boost_power(b, c, v, Type::Normal)
}

/// `ぶきよう_disable_item` (`:3927`, ON_SWITCH_IN / ON_ABILITY_ENABLED)。
pub fn ぶきよう_disable_item(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    b.add_item_disabled_reason(
        c.source.expect("ぶきよう: source が無い"),
        DisableReason::Klutz,
    );
    HR::cont(v)
}

/// `ぶきよう_enable_item` (`:3932`, ON_ABILITY_DISABLED)。
pub fn ぶきよう_enable_item(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    b.remove_item_disabled_reason(
        c.source.expect("ぶきよう: source が無い"),
        DisableReason::Klutz,
    );
    HR::cont(v)
}

/// `ブレインフォース_boost_effective` (`:3937`, ON_CALC_DAMAGE_MODIFIER)。
pub fn ブレインフォース_boost_effective(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    let mut v = v;
    if b.is_super_effective(c) {
        v = apply_fixed_modifier(v as i64, 5120) as i32;
    }
    HR::cont(v)
}

/// `プレッシャー_announce` (`:3944`, ON_SWITCH_IN)。
pub fn プレッシャー_announce(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _announce_ability_triggered(b, c.source.expect("プレッシャー: source が無い"));
    HR::cont(v)
}

/// `プレッシャー_extra_pp` (`:3950`, ON_MODIFY_PP_CONSUMED)。
pub fn プレッシャー_extra_pp(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let name = c.mv.id;
    if name == Move::StickyWeb {
        return HR::cont(v);
    }
    if name == Move::Curse && !b.mon(c.attacker).has_type(Type::Ghost) {
        return HR::cont(v);
    }
    if !matches!(
        c.mv.id.data().target,
        MoveTarget::Foe | MoveTarget::FoeSide | MoveTarget::Field
    ) && name != Move::Imprison
    {
        return HR::cont(v);
    }
    HR::cont(v + 1)
}

/// `ヘドロえき_reverse_drain` (`:3972`, ON_MODIFY_HEAL)。
pub fn ヘドロえき_reverse_drain(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    if c.hp_reason != HpReason::Drain {
        return HR::cont(v);
    }
    let hedoro = b.foe(c.target.expect("ヘドロえき: target が無い"));
    _announce_ability_triggered(b, hedoro);
    HR::cont(-v)
}

/// `へんげんじざい_change_type_on_charge` (ON_MOVE_CHARGE)。ためるターンは ON_TRY_MOVE_1 に進まないため、
/// 溜め技に限ってここでも判定する (jpoke `_PROTEAN_CHARGE_MOVES`)。
pub fn へんげんじざい_change_type_on_charge(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    if !matches!(
        c.mv.id,
        Move::Dig
            | Move::ElectroShot
            | Move::IceBurn
            | Move::SkyAttack
            | Move::PhantomForce
            | Move::ShadowForce
            | Move::Fly
            | Move::SolarBeam
            | Move::SolarBlade
            | Move::Dive
            | Move::Bounce
            | Move::FreezeShock
            | Move::MeteorBeam
    ) {
        return HR::cont(v);
    }
    へんげんじざい_change_type(b, c, v)
}

/// `へんげんじざい_change_type` (`:3981`, ON_TRY_MOVE_1 の 60)。リベロと共用。
/// 他の技を出す技 (jpoke `_PROTEAN_CALLER_MOVES`) では発動せず、出た技のタイプに変わる。
pub fn へんげんじざい_change_type(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let ty = c.mv.ty;
    let att = c.attacker;
    let m = b.mon(att);
    if ty != Type::None
        && !matches!(c.mv.id, Move::SleepTalk | Move::Copycat | Move::Metronome)
        && !m.ability.activated_since_switch_in
        && !m.is_terastallized
        && m.types().as_slice() != [ty]
    {
        // ゴースト以外が使うのろいは、対象が自分に決まった後でゴーストに変わる = 自分を呪う。
        if c.mv.id == Move::Curse && !b.has_type(att, Type::Ghost) {
            c.defender = Some(att);
        }
        let m = b.mon_mut(att);
        m.mem_switch.clear_type_changes();
        m.mem_switch.ability_override_type = Some(ty);
        m.ability.activated_since_switch_in = true;
        _announce_ability_triggered(b, att);
    }
    HR::cont(v)
}

/// `へんしょく_copy_move_type` (`:4004`, ON_DAMAGE_HIT)。
pub fn へんしょく_copy_move_type(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.defender.expect("へんしょく: defender が無い");
    let ty = c.mv.ty;
    let m = b.mon(mon);
    if m.fainted()
        || c.hit_index != c.hit_count
        || ty == Type::None
        || m.types().contains(&ty)
        || is_sheer_force_blocked(b, c)
    {
        return HR::cont(v);
    }
    let ms = &mut b.mon_mut(mon).mem_switch;
    ms.clear_type_changes();
    ms.ability_override_type = Some(ty);
    _announce_ability_triggered(b, mon);
    HR::cont(v)
}

/// `ほうし_maybe_inflict_ailment_on_contact` (`:4029`, ON_DAMAGE_HIT)。[R] 条件を満たせば random() 1 回。
pub fn ほうし_maybe_inflict_ailment_on_contact(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let att = c.attacker;
    if !b.is_contact_reaction(c)
        || b.mon(att).has_type(Type::Grass)
        || b.mon(att).ability.name() == Ability::Overcoat
        || b.mon(att).has_item(Some(Item::SafetyGoggles), false)
    {
        return HR::cont(v);
    }
    if b.opt.likely_events {
        return HR::cont(v); // 何も起きない方が起こりやすい
    }
    let def = c.defender.expect("ほうし: defender が無い");
    let r = b.event_unit(crate::state::Event::AbilityTrigger, def);
    let Some(a) = _EFFECT_SPORE_AILMENTS
        .iter()
        .find(|(t, _)| r < *t)
        .map(|x| x.1)
    else {
        return HR::cont(v);
    };
    let opts = AilmentOpts {
        source: c.defender,
        ..Default::default()
    };
    b.apply_ailment(att, a, opts);
    HR::cont(v)
}

/// `ほおぶくろ_heal_on_berry_consumed` (`:4051`, ON_BERRY_CONSUMED)。
pub fn ほおぶくろ_heal_on_berry_consumed(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    if c.is_self_fling {
        return HR::cont(v);
    }
    let mon = c.source.expect("ほおぶくろ: source が無い");
    if b.modify_hp(mon, HpDelta::Ratio(1.0 / 3.0), None, HpReason::None) != 0 {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `ほのおのからだ_maybe_burn_attacker` (`:4072`, ON_HIT)。
pub fn ほのおのからだ_maybe_burn_attacker(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if c.substitute_damage != 0 {
        return HR::cont(v);
    }
    _apply_contact_counter_ailment(b, c, v, Ailment::Burn, 0.3)
}

/// `ほのおのたてがみ_modify_atk` (`:4083`, ON_CALC_ATK_MODIFIER)。
pub fn ほのおのたてがみ_modify_atk(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _modify_by_move_condition(&c.mv, v, 6144, Some(Type::Fire), None)
}

/// `ほろびのボディ_apply_perish_song_on_contact` (`:4088`, ON_DAMAGE_HIT)。
pub fn ほろびのボディ_apply_perish_song_on_contact(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let attacker = c.attacker;
    if !b.is_contact_reaction(c) || b.mon(attacker).fainted() {
        return HR::cont(v);
    }
    let defender = c.defender.expect("ほろびのボディ: defender が無い");
    let mut triggered = false;
    for mon in [defender, attacker] {
        let init = VolatileInit {
            count: Some(4),
            source: Some(defender),
            ..Default::default()
        };
        if b.apply_volatile(mon, Volatile::PerishSong, init) {
            triggered = true;
        }
    }
    if triggered {
        _announce_ability_triggered(b, defender);
    }
    HR::cont(v)
}

/// `ぼうおん_block_sound` (`:4115`, ON_BEFORE_APPLY_MOVE)。ほろびのうたは除外。
pub fn ぼうおん_block_sound(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if !c.mv.has_flag(MoveFlag::Sound)
        || c.mv.id.data().target != MoveTarget::Foe
        || c.mv.id == Move::PerishSong
    {
        return HR::cont(v);
    }
    _immune_by_ability(b, c, "ぼうおん")
}

/// `ぼうじん_block_powder` (`:4140`, ON_BEFORE_APPLY_MOVE)。
pub fn ぼうじん_block_powder(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if !c.mv.has_flag(MoveFlag::Powder) {
        return HR::cont(v);
    }
    _immune_by_ability(b, c, "ぼうじん")
}

/// `ぼうじん_block_sandstorm_damage` (`:4154`, ON_MODIFY_NON_MOVE_DAMAGE) = `_ignore_sandstorm_damage` (`:319`)。
pub fn ぼうじん_block_sandstorm_damage(_b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    if c.hp_reason == HpReason::Sandstorm {
        return HR::stop(0);
    }
    HR::cont(v)
}

/// `ぼうだん_block_bullet` (`:4159`, ON_BEFORE_APPLY_MOVE)。
pub fn ぼうだん_block_bullet(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if !c.mv.has_flag(MoveFlag::Bullet) {
        return HR::cont(v);
    }
    _immune_by_ability(b, c, "ぼうだん")
}

/// `ポイズンヒール_modify_poison_damage` (`:4173`, ON_MODIFY_POISON_DAMAGE)。
pub fn ポイズンヒール_modify_poison_damage(
    b: &mut Battle,
    c: &mut EventCtx,
    v: i32,
) -> HR<i32> {
    if v < 0 {
        let max = b
            .mon(c.target.expect("ポイズンヒール: target が無い"))
            .max_hp() as i32;
        return HR::cont((max / 8).max(1));
    }
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;

    fn with_ability(sp: Species, a: Ability, mv: Move) -> crate::state::PokemonBuild {
        let mut p = mon(sp, mv);
        p.ability = a;
        p
    }

    #[test]
    fn quick_feet_paralysis_triples() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let m = active(&b, 0);
        let mut c = EventCtx::source(m);
        assert_eq!(はやあし_modify_speed(&mut b, &mut c, 100).value, 100);
        b.mon_mut(m).ailment = crate::state::AilmentState::new(Ailment::Paralysis, None);
        assert_eq!(はやあし_modify_speed(&mut b, &mut c, 100).value, 300);
        b.mon_mut(m).ailment = crate::state::AilmentState::new(Ailment::Burn, None);
        assert_eq!(はやあし_modify_speed(&mut b, &mut c, 100).value, 150);
    }

    /// jpoke: ばけのかわ はダメージ 0、1/8 自傷、以後無効。
    #[test]
    fn disguise_blocks_once() {
        let mut b = battle_with(
            mon(Species::Pikachu, Move::Tackle),
            with_ability(Species::Mimikyu, Ability::Disguise, Move::Tackle),
        );
        let d = foe_of(&b, 0);
        let max = b.mon(d).max_hp();
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(ばけのかわ_block_damage(&mut b, &mut c, 50).value, 0);
        assert_eq!(b.mon(d).hp, max - max / 8);
        assert!(!b.mon(d).ability.enabled());
        assert_eq!(b.mon(d).mem_turn.hits_taken, 1);
    }

    #[test]
    fn stance_change_forms() {
        let mut b = battle_with(
            with_ability(Species::Aegislash, Ability::StanceChange, Move::Tackle),
            mon(Species::Magikarp, Move::Tackle),
        );
        let a = active(&b, 0);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        バトルスイッチ_change_form(&mut b, &mut c, true);
        assert_eq!(b.mon(a).species, Species::AegislashBlade);
        let mut c = attack_ctx(&b, 0, Move::KingsShield);
        バトルスイッチ_change_form(&mut b, &mut c, true);
        assert_eq!(b.mon(a).species, Species::Aegislash);
    }

    /// jpoke: ばんけん はいかくでこうげき +1。
    #[test]
    fn guard_dog_intimidate_raises() {
        let b = battle_with(
            with_ability(Species::Pikachu, Ability::Intimidate, Move::Tackle),
            with_ability(Species::Pikachu, Ability::GuardDog, Move::Tackle),
        );
        assert_eq!(b.mon(foe_of(&b, 0)).boosts[Stat::Atk.idx()], 1);
        assert!(!b.unsupported);
    }

    #[test]
    fn opportunist_copies_rise() {
        let mut b = battle_with(
            mon(Species::Pikachu, Move::SwordsDance),
            with_ability(Species::Pikachu, Ability::Opportunist, Move::Tackle),
        );
        let a = active(&b, 0);
        b.modify_stats(
            a,
            &[(Stat::Atk, 2), (Stat::Def, -1)],
            Some(a),
            StatReason::None,
        );
        let f = b.mon(foe_of(&b, 0));
        assert_eq!(f.boosts[Stat::Atk.idx()], 2);
        assert_eq!(f.boosts[Stat::Def.idx()], 0);
    }

    #[test]
    fn beast_boost_picks_first_max() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let a = active(&b, 0);
        b.mon_mut(a).stats = [100, 50, 80, 80, 40, 30];
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        ビーストブースト_boost_best_stat_on_ko(&mut b, &mut c, PyVal::Int(1));
        assert_eq!(b.mon(a).boosts[Stat::Def.idx()], 1);
    }

    #[test]
    fn wonder_guard_blocks_non_super_effective() {
        let mut b = battle_with(
            mon(Species::Pikachu, Move::Tackle),
            with_ability(Species::Shedinja, Ability::WonderGuard, Move::Tackle),
        );
        let mut c = attack_ctx(&b, 0, Move::Thunderbolt);
        assert_eq!(
            ふしぎなまもり_block_non_effective(&mut b, &mut c, true),
            HR::stop(false)
        );
        let mut c = attack_ctx(&b, 0, Move::Flamethrower);
        assert_eq!(
            ふしぎなまもり_block_non_effective(&mut b, &mut c, true),
            HR::cont(true)
        );
    }

    #[test]
    fn levitate_floats() {
        let mut b = battle_with(
            mon(Species::Pikachu, Move::Tackle),
            with_ability(Species::Pikachu, Ability::Levitate, Move::Tackle),
        );
        assert!(b.is_floating(foe_of(&b, 0)));
        assert!(!b.is_floating(active(&b, 0)));
    }

    #[test]
    fn flower_veil_grass_only() {
        let mut b = battle_with(
            mon(Species::Pikachu, Move::Tackle),
            with_ability(Species::Bulbasaur, Ability::FlowerVeil, Move::Tackle),
        );
        let src = active(&b, 0);
        let t = foe_of(&b, 0);
        let mut c = EventCtx {
            source: Some(src),
            target: Some(t),
            ..Default::default()
        };
        let r = フラワーベール_prevent_stat_drop(&mut b, &mut c, stats(&[(Stat::Atk, -1)]));
        assert!(r.value.is_empty());
        assert_eq!(
            フラワーベール_prevent_ailment(&mut b, &mut c, Ailment::Burn),
            HR::stop(Ailment::None)
        );
    }

    #[test]
    fn pressure_extra_pp() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(プレッシャー_extra_pp(&mut b, &mut c, 1).value, 2);
        let mut c = attack_ctx(&b, 0, Move::SwordsDance);
        assert_eq!(プレッシャー_extra_pp(&mut b, &mut c, 1).value, 1);
        let mut c = attack_ctx(&b, 0, Move::StickyWeb);
        assert_eq!(プレッシャー_extra_pp(&mut b, &mut c, 1).value, 1);
    }

    #[test]
    fn pressure_in_battle_consumes_two_pp() {
        let mut b = battle_with(
            mon(Species::Pikachu, Move::Tackle),
            with_ability(Species::Pikachu, Ability::Pressure, Move::Tackle),
        );
        let a = active(&b, 0);
        let pp = b.mon(a).moves[0].pp;
        b.step([Command::Move(0), Command::Move(0)]);
        assert_eq!(b.mon(a).moves[0].pp, pp - 2);
        assert!(!b.unsupported);
    }

    #[test]
    fn liquid_ooze_reverses_drain() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = EventCtx {
            target: Some(active(&b, 0)),
            hp_reason: HpReason::Drain,
            ..Default::default()
        };
        assert_eq!(ヘドロえき_reverse_drain(&mut b, &mut c, 10).value, -10);
        c.hp_reason = HpReason::None;
        assert_eq!(ヘドロえき_reverse_drain(&mut b, &mut c, 10).value, 10);
    }

    #[test]
    fn protean_changes_type_once() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let a = active(&b, 0);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        へんげんじざい_change_type(&mut b, &mut c, true);
        assert_eq!(b.mon(a).types().as_slice(), &[Type::Normal]);
        let mut c = attack_ctx(&b, 0, Move::Flamethrower);
        へんげんじざい_change_type(&mut b, &mut c, true);
        assert_eq!(b.mon(a).types().as_slice(), &[Type::Normal]);
    }

    #[test]
    fn effect_spore_one_random_on_contact() {
        let mut b = battle1(Species::Magikarp, Species::Pikachu);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        let mut r = b.clone();
        let x = r.rng().random();
        ほうし_maybe_inflict_ailment_on_contact(&mut b, &mut c, PyVal::Int(1));
        let got = b.mon(active(&b, 0)).ailment.id;
        let expect = _EFFECT_SPORE_AILMENTS
            .iter()
            .find(|(t, _)| x < *t)
            .map_or(Ailment::None, |a| a.1);
        assert_eq!(got, expect);
    }

    #[test]
    fn soundproof_blocks_sound() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::HyperVoice);
        assert_eq!(ぼうおん_block_sound(&mut b, &mut c, true), HR::stop(false));
        let mut c = attack_ctx(&b, 0, Move::PerishSong);
        assert_eq!(ぼうおん_block_sound(&mut b, &mut c, true), HR::cont(true));
    }

    #[test]
    fn poison_heal_value() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let t = active(&b, 0);
        let mut c = EventCtx::target(t);
        let max = b.mon(t).max_hp() as i32;
        assert_eq!(
            ポイズンヒール_modify_poison_damage(&mut b, &mut c, -5).value,
            (max / 8).max(1)
        );
    }

    #[test]
    fn drought_sets_sun() {
        let b = battle_with(
            with_ability(Species::Pikachu, Ability::Drought, Move::Tackle),
            mon(Species::Magikarp, Move::Tackle),
        );
        assert_eq!(b.raw_weather(), Weather::Sun);
        assert!(!b.unsupported);
    }

    #[test]
    fn screen_cleaner_removes_screens() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        b.activate_side(1, SideField::Reflect, 5);
        let mut c = EventCtx::source(active(&b, 0));
        バリアフリー_remove_screens(&mut b, &mut c, ());
        assert!(!b.sides[1].slots[SideField::Reflect as usize].is_active());
        assert!(log_codes(&b).contains(&LogCode::AbilityTriggered));
    }
}
