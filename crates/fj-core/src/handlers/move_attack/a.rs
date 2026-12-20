//! `handlers/move_attack.py`: 先頭が「a」行の関数。

#[allow(unused_imports)]
use super::common::{_drain_hp, _recoil};
#[allow(unused_imports)]
use crate::handlers::prelude::*;
use crate::state::Interrupt;

/// `アイアンテール_lower_defender_def` (`handlers/move_attack.py:67`, ON_DAMAGE_HIT): 30% で相手のぼうぎょ -1。
pub fn アイアンテール_lower_defender_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Def, -1)], 0.3)
}

// ---------------------------------------------------------------------------
// H-ma1 内で共有する非公開ヘルパ (共通化候補: docs/PROGRESS.md H-ma1 節)。`pub fn` にしない (gen_core が移植済み判定に使う)。
// ---------------------------------------------------------------------------

/// ON_HIT / ON_DAMAGE_HIT の値 (実ダメージ) を int として読む (Python の `value or ...` 用。bool は 0/1)。
pub(super) fn pyval_i32(v: &PyVal) -> i32 {
    v.as_int().unwrap_or(0) as i32
}

/// `battle.add_event_log(attacker, LogCode.<code>, FailureLogPayload(move, display_reason))` →
/// `HandlerReturn(False, stop_event=True)`。
pub(super) fn fail_move(
    b: &mut Battle,
    c: &AttackCtx,
    code: LogCode,
    reason: &'static str,
) -> HR<bool> {
    let payload = Payload::Failure {
        mv: Some(c.mv.id),
        reason: ReasonStr::Static(reason),
    };
    b.log(LogSrc::Mon(c.attacker), code, payload);
    HR::stop(false)
}

/// `*_thaw_attacker` (self_thaw 技共通, ON_TRY_ACTION): こおりなら治す。
pub(super) fn thaw_attacker(b: &mut Battle, c: &AttackCtx, v: bool) -> HR<bool> {
    let mon = c.attacker;
    if b.mon(mon).ailment.name() == Ailment::Freeze {
        b.remove_ailment(mon);
    }
    HR::cont(v)
}

/// `_hp_low_to_power` (`handlers/move_attack.py:878`)。
pub(super) fn hp_low_to_power(current_hp: i32, max_hp: i32) -> i32 {
    let x = floordiv(current_hp as i64 * 48, max_hp as i64);
    if x >= 33 {
        20
    } else if x >= 17 {
        40
    } else if x >= 10 {
        80
    } else if x >= 5 {
        100
    } else if x >= 2 {
        150
    } else {
        200
    }
}

/// `_weight_to_power` (`handlers/move_attack.py:991`)。
pub(super) fn weight_to_power(weight: f64) -> i32 {
    if weight < 10.0 {
        20
    } else if weight < 25.0 {
        40
    } else if weight < 50.0 {
        60
    } else if weight < 100.0 {
        80
    } else if weight < 200.0 {
        100
    } else {
        120
    }
}

/// `ranked_stats[stat]` (`model/pokemon.py:916`): `int(stat * rank_modifier)`。
pub(super) fn ranked_stat(b: &Battle, mon: MonRef, s: Stat) -> i64 {
    let m = b.mon(mon);
    (m.stats[s.idx()] as f64 * m.rank_modifier(s)) as i64
}

/// `battle.terrain.is_active` (= current の count > 0。無効化は見ない)。
pub(super) fn terrain_is_active(b: &Battle) -> bool {
    b.field_count(b.terrain.current.field(), None) > 0
}

/// 壁解除 (かわらわり・サイコファング・レイジングブル): 相手側の リフレクター/ひかりのかべ/オーロラベール。
pub(super) fn break_screens(b: &mut Battle, c: &AttackCtx) {
    let seat = b.seat_of(c.defender.expect("break_screens: defender"));
    for wall in [
        SideField::Reflect,
        SideField::LightScreen,
        SideField::AuroraVeil,
    ] {
        b.deactivate_side(seat, wall);
    }
}

/// `_clear_spin_effects` (`handlers/move_attack.py:933`)。
pub(super) fn clear_spin_effects(b: &mut Battle, c: &AttackCtx) {
    if is_sheer_force_blocked(b, c) {
        return;
    }
    let att = c.attacker;
    b.remove_volatile(att, Volatile::PartiallyTrapped, ReasonStr::Empty);
    b.remove_volatile(att, Volatile::LeechSeed, ReasonStr::Empty);
    let seat = b.seat_of(att);
    for h in [
        SideField::Spikes,
        SideField::ToxicSpikes,
        SideField::StealthRock,
        SideField::StickyWeb,
    ] {
        b.deactivate_side(seat, h);
    }
}

/// 外れ時の反動 (かかとおとし/サンダーダイブ/とびひざげり/とびげり): `max(1, max_hp // 2)`。
pub(super) fn crash_damage(b: &mut Battle, c: &AttackCtx, reason: HpReason) {
    let att = c.attacker;
    let d = (b.mon(att).max_hp() as i32 / 2).max(1);
    b.modify_hp(att, HpDelta::Value(-d), Some(att), reason);
}

/// `_force_switch_random` (`handlers/move_attack.py:2050`): ON_TRY_BLOW → [R] `choice` → 交代。
pub(super) fn force_switch_random(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let result = b.emit::<ev::OnTryBlow>(c, true);
    if !result {
        let payload = Payload::Failure {
            mv: Some(c.mv.id),
            reason: ReasonStr::Empty,
        };
        b.log(LogSrc::Mon(c.attacker), LogCode::MoveImmuned, payload);
        return HR::cont(v);
    }
    let seat = b.seat_of(c.defender.expect("force_switch: defender"));
    let commands = get_forced_switch_commands_at(b, seat);
    if !commands.is_empty() {
        let i = b.rng().choice_index(commands.len());
        b.run_switch_at(seat, commands[i], true);
    }
    HR::cont(v)
}

/// `_ふいうち系_can_apply` (`handlers/move_attack.py:2950`, ふいうち (H-ma2) と共用)。
pub(super) fn sucker_punch_can_apply(b: &mut Battle, c: &AttackCtx) -> bool {
    let def_seat = b.seat_of(c.defender.expect("ふいうち系: defender"));
    let Some(cmd) = b.state(def_seat).next_command() else {
        return false;
    };
    b.resolve_move_at(def_seat, cmd).is_attack()
}

/// `あばれる_tick` (`handlers/volatile.py:182`, H-vf 所有) の複製: count-1 → 解除されたら こんらん。
pub(super) fn thrash_tick(b: &mut Battle, c: &AttackCtx, v: PyVal) -> HR<PyVal> {
    let mon = c.attacker;
    b.tick_volatile(mon, Volatile::Thrash);
    if !b.mon(mon).has_volatile(Volatile::Thrash) {
        b.apply_confusion(Some(mon), None);
    }
    HR::cont(v)
}

/// ソーラービーム系 / エレクトロビーム / メテオビーム の溜め (`ソーラービーム系_charge` `:1688`)。
pub(super) fn charge_volatile(b: &mut Battle, c: &AttackCtx, v: bool, name: Volatile) -> HR<bool> {
    let att = c.attacker;
    if !b.mon(att).has_volatile(name) {
        let init = VolatileInit {
            count: Some(1),
            source: Some(att),
            move_name: Some(c.mv.id),
            ..Default::default()
        };
        b.apply_volatile(att, name, init);
        return HR::stop(false);
    }
    HR::cont(v)
}

/// まもる系 (`_FAINT_REMOVE_VOLATILES` `:3007`)。jpoke の "みきり" は揮発状態データに無く常に偽なので省く。
const _FAINT_REMOVE_VOLATILES: [Volatile; 8] = [
    Volatile::Protect,
    Volatile::BanefulBunker,
    Volatile::KingsShield,
    Volatile::SpikyShield,
    Volatile::SilkTrap,
    Volatile::BurningBulwark,
    Volatile::QuickGuard,
    Volatile::WideGuard,
];

/// いじげんホール/いじげんラッシュ: まもる系を解除し、追加で VOLATILE_REMOVED を記録 (remove 自身のログと二重。jpoke どおり)。
fn remove_protect(b: &mut Battle, c: &AttackCtx, reason: &'static str) {
    let def = c.defender.expect("remove_protect: defender");
    for vol in _FAINT_REMOVE_VOLATILES {
        if b.mon(def).has_volatile(vol) {
            b.remove_volatile(def, vol, ReasonStr::Empty);
            let payload = Payload::Volatile {
                volatile: vol,
                source: None,
                reason: ReasonStr::Static(reason),
            };
            b.log(LogSrc::Mon(def), LogCode::VolatileRemoved, payload);
        }
    }
}

/// ウェザーボール: 天候 → タイプ (`WEATHERBALL_TYPE_MAP` `:330`)。
fn weatherball_type(w: Weather) -> Option<Type> {
    match w {
        Weather::Sun | Weather::DesolateLand => Some(Type::Fire),
        Weather::Rain | Weather::PrimordialSea => Some(Type::Water),
        Weather::Sandstorm => Some(Type::Rock),
        Weather::Snow => Some(Type::Ice),
        _ => None,
    }
}

/// 正のランク合計 (hp 以外)。アシストパワー・つけあがる。
pub(super) fn positive_rank_sum(b: &Battle, mon: MonRef) -> i32 {
    b.mon(mon).boosts[1..]
        .iter()
        .map(|&x| (x as i32).max(0))
        .sum()
}

pub(super) fn is_rainy(w: Weather) -> bool {
    matches!(w, Weather::Rain | Weather::PrimordialSea)
}

pub(super) fn is_sunny(w: Weather) -> bool {
    matches!(w, Weather::Sun | Weather::DesolateLand)
}

// ---------------------------------------------------------------------------
// ハンドラ (手書き)
// ---------------------------------------------------------------------------

/// `pivot` (`handlers/move_attack.py:34`, ON_HIT): 交代可能なら PIVOT 割り込み。
pub fn pivot(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let seat = b.seat_of(c.attacker);
    if !b.available_switch_commands(seat, false).is_empty() {
        b.state_mut(seat).interrupt = Interrupt::Pivot;
    }
    HR::cont(v)
}

/// `apply_bind_to_defender` (`handlers/move_attack.py:2709`, ON_DAMAGE_HIT): [R] randint(4,5) → 持続/倍率 emit → バインド。
pub fn apply_bind_to_defender(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let r = b.rng().randint(4, 5) as i32;
    let count = b.get_volatile_duration(c, Volatile::PartiallyTrapped, r);
    let ratio = b.emit::<ev::OnModifyBindDamage>(c, 1.0 / 8.0);
    let init = VolatileInit {
        count: Some(count as i16),
        source: Some(c.attacker),
        bind_damage_ratio: ratio,
        ..Default::default()
    };
    b.apply_volatile(
        c.defender.expect("bind: defender"),
        Volatile::PartiallyTrapped,
        init,
    );
    HR::cont(v)
}

/// `アイアンローラー_check_terrain` (`:82`, ON_TRY_MOVE_1): フィールドが無ければ失敗。
pub fn アイアンローラー_check_terrain(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    if !terrain_is_active(b) {
        return fail_move(b, c, LogCode::MoveFailed, "アイアンローラー_フィールドなし");
    }
    HR::cont(v)
}

/// `アイアンローラー_clear_terrain` (`:93`, ON_DAMAGE_HIT)。
pub fn アイアンローラー_clear_terrain(
    b: &mut Battle,
    _c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    b.remove_terrain();
    HR::cont(v)
}

/// `アイアンローラー_clear_terrain_on_zero_damage` (`:99`, ON_HIT): `value <= 0` のとき解除。
pub fn アイアンローラー_clear_terrain_on_zero_damage(
    b: &mut Battle,
    _c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if pyval_i32(&v) <= 0 {
        b.remove_terrain();
    }
    HR::cont(v)
}

/// `アイススピナー_clear_terrain` (`:112`, ON_DAMAGE_HIT)。
pub fn アイススピナー_clear_terrain(
    b: &mut Battle,
    _c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    b.remove_terrain();
    HR::cont(v)
}

/// `アイススピナー_clear_terrain_on_zero_damage_hit` (`:124`, ON_HIT): `value == 0` かつ使用者生存で解除。
pub fn アイススピナー_clear_terrain_on_zero_damage_hit(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if (v == PyVal::Int(0) || v == PyVal::Bool(false)) && !b.mon(c.attacker).fainted() {
        b.remove_terrain();
    }
    HR::cont(v)
}

/// `アクロバット_double_power_when_no_item` (`:161`, ON_MODIFY_BASE_POWER)。
pub fn アクロバット_double_power_when_no_item(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if !b.mon(c.attacker).has_item(None, false) {
        return HR::cont(v.map(|x| x * 2));
    }
    HR::cont(v)
}

/// `アシストパワー_boost_power_by_rank` (`:175`, ON_MODIFY_BASE_POWER): `value + 20 * 正ランク合計`。
pub fn アシストパワー_boost_power_by_rank(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    let s = positive_rank_sum(b, c.attacker);
    HR::cont(v.map(|x| x + 20 * s))
}

/// `あばれる_apply` (`:189`, ON_HIT): 初回のみ [R] randint(2,3) で あばれる を付与し、その場で tick。
pub fn あばれる_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let att = c.attacker;
    if b.mon(att).has_volatile(Volatile::Thrash) {
        return HR::cont(v);
    }
    let count = b.rng().randint(2, 3) as i16;
    let init = VolatileInit {
        count: Some(count),
        source: Some(att),
        move_name: Some(c.mv.id),
        ..Default::default()
    };
    if b.apply_volatile(att, Volatile::Thrash, init) {
        return thrash_tick(b, c, v);
    }
    HR::cont(v)
}

/// `いじげんホール_remove_protect` (`:247`, ON_HIT)。
pub fn いじげんホール_remove_protect(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    remove_protect(b, c, "いじげんホール");
    HR::cont(v)
}

/// `いじげんラッシュ_remove_protect` (`:265`, ON_HIT)。
pub fn いじげんラッシュ_remove_protect(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    remove_protect(b, c, "いじげんラッシュ");
    HR::cont(v)
}

/// `いのちがけ_modify_damage` (`:289`, ON_MODIFY_MOVE_DAMAGE): 現在 HP を固定ダメージにし、自分の HP を 0 に。
pub fn いのちがけ_modify_damage(b: &mut Battle, c: &mut AttackCtx, _v: i32) -> HR<i32> {
    let att = c.attacker;
    let hp_cost = b.mon(att).hp as i32;
    b.modify_hp(att, HpDelta::Value(-hp_cost), Some(att), HpReason::SelfCost);
    HR::cont(hp_cost)
}

/// `いびき_check_sleep` (`:304`, ON_TRY_MOVE_1): ねむり (ゆめうつつ含む) でなければ失敗。
pub fn いびき_check_sleep(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if !matches!(
        b.mon(c.attacker).ailment.name(),
        Ailment::Sleep | Ailment::Drowsy
    ) {
        return fail_move(b, c, LogCode::MoveFailed, "いびき_ねむり状態でない");
    }
    HR::cont(v)
}

/// `ウェザーボール_modify_move_type` (`:346`, ON_MODIFY_MOVE_TYPE)。
pub fn ウェザーボール_modify_move_type(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Type,
) -> HR<Type> {
    let w = b.weather_for(c.attacker);
    HR::cont(weatherball_type(w).unwrap_or(v))
}

/// `ウェザーボール_power_modifier` (`:359`, ON_MODIFY_BASE_POWER)。
pub fn ウェザーボール_power_modifier(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    let w = b.weather_for(c.attacker);
    if weatherball_type(w).is_some() {
        return HR::cont(v.map(|x| x * 2));
    }
    HR::cont(v)
}

/// `うたかたのアリア_cure_defender_burn` (`:374`, ON_DAMAGE_HIT): 追加効果としてやけどを治す。
pub fn うたかたのアリア_cure_defender_burn(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    if !roll_secondary(b, c, 1.0, AtkRole::Defender) {
        return HR::cont(v);
    }
    let mon = c.defender.expect("うたかたのアリア: defender");
    if b.mon(mon).ailment.name() == Ailment::Burn {
        b.remove_ailment(mon);
    }
    HR::cont(v)
}

/// `うちおとす_apply_grounded` (`:389`, ON_HIT): 浮いていれば うちおとす を付与 (追加効果ではない)。
pub fn うちおとす_apply_grounded(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let def = c.defender.expect("うちおとす: defender");
    if !b.is_floating(def) {
        return HR::cont(v);
    }
    let init = VolatileInit {
        source: Some(c.attacker),
        ..Default::default()
    };
    b.apply_volatile(def, Volatile::SmackDown, init);
    HR::cont(v)
}

/// `うっぷんばらし_double_power_when_rank_dropped` (`:413`, ON_CALC_POWER_MODIFIER)。
pub fn うっぷんばらし_double_power_when_rank_dropped(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if b.mon(c.attacker).mem_turn.stat_lowered {
        return HR::cont(apply_fixed_modifier(v as i64, 8192) as i32);
    }
    HR::cont(v)
}

/// `_エコーボイス_next_power` (`:428`)。
fn echoed_voice_next_power(b: &Battle) -> i32 {
    if b.echoed_voice_last_turn == Some(b.turn - 1) {
        return (b.echoed_voice_power as i32 + 40).min(200);
    }
    if b.echoed_voice_last_turn != Some(b.turn) {
        return 40;
    }
    b.echoed_voice_power as i32
}

/// `エコーボイス_calc_power` (`:437`, ON_MODIFY_BASE_POWER)。
pub fn エコーボイス_calc_power(
    b: &mut Battle,
    _c: &mut AttackCtx,
    _v: Option<i32>,
) -> HR<Option<i32>> {
    HR::cont(Some(echoed_voice_next_power(b)))
}

/// `エコーボイス_record_use` (`:446`, ON_TRY_MOVE_1)。
pub fn エコーボイス_record_use(b: &mut Battle, _c: &mut AttackCtx, v: bool) -> HR<bool> {
    b.echoed_voice_power = echoed_voice_next_power(b) as u8;
    b.echoed_voice_last_turn = Some(b.turn);
    HR::cont(v)
}

/// `エレキボール_calc_power` (`:465`, ON_MODIFY_BASE_POWER): 実効素早さ比。
pub fn エレキボール_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    _v: Option<i32>,
) -> HR<Option<i32>> {
    let atk_speed = b.calc_effective_speed(c.attacker);
    let def_speed = b.calc_effective_speed(c.defender.expect("エレキボール: defender"));
    let ratio = if def_speed <= 0 {
        0
    } else {
        floordiv(atk_speed as i64, def_speed as i64)
    };
    let power = match ratio {
        r if r >= 4 => 150,
        3 => 120,
        2 => 80,
        1 => 60,
        _ => 40,
    };
    HR::cont(Some(power))
}

/// `エレクトロビーム_boost_spa` (`:493`, ON_MOVE_CHARGE): 1 ターン目のみ とくこう+1 (追加効果ではない)。
pub fn エレクトロビーム_boost_spa(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let att = c.attacker;
    if !b.mon(att).has_volatile(Volatile::ElectroShot) {
        b.modify_stats(att, &[(Stat::Spa, 1)], Some(att), StatReason::None);
    }
    HR::cont(v)
}

/// `エレクトロビーム_charge` (`:510`, ON_MOVE_CHARGE)。
pub fn エレクトロビーム_charge(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    charge_volatile(b, c, v, Volatile::ElectroShot)
}

/// `エレクトロビーム_weather_skip` (`:533`, ON_MOVE_CHARGE): あめ なら溜めずに攻撃 (stop)。
pub fn エレクトロビーム_weather_skip(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    let att = c.attacker;
    if !b.mon(att).has_volatile(Volatile::ElectroShot) && is_rainy(b.weather_for(att)) {
        return HR::stop(v);
    }
    HR::cont(v)
}

/// `おはかまいり_calc_power` (`:559`, ON_MODIFY_BASE_POWER): `value * (1 + 控えのひんし数)`。
pub fn おはかまいり_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    let st = b.state(b.seat_of(c.attacker));
    let fainted = st
        .bench()
        .iter()
        .filter(|&&i| st.team[i as usize].fainted())
        .count() as i32;
    HR::cont(v.map(|x| x * (1 + fainted)))
}

/// `オーラぐるま_check_move_type` (`:584`, ON_MODIFY_MOVE_TYPE): はらぺこなら あく。
pub fn オーラぐるま_check_move_type(b: &mut Battle, c: &mut AttackCtx, v: Type) -> HR<Type> {
    if b.mon(c.attacker).ability.is_hangry {
        return HR::cont(Type::Dark);
    }
    HR::cont(v)
}

/// `効果抜群時威力ブースト` (`:1175`, ON_CALC_POWER_MODIFIER): 効果抜群なら 5461/4096。
pub fn 効果抜群時威力ブースト(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if b.calc_def_type_modifier(c) > 4096 {
        return HR::cont(apply_fixed_modifier(v as i64, 5461) as i32);
    }
    HR::cont(v)
}

// ---------------------------------------------------------------------------
// 単純ラッパ (modify_*_stats / apply_* / _recoil / _drain_hp)
// ---------------------------------------------------------------------------

/// `アイアンヘッド_apply_flinch` (`handlers/move_attack.py:78`, ON_DAMAGE_HIT)
pub fn アイアンヘッド_apply_flinch(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.2)
}

/// `アイスハンマー_lower_attacker_spe` (`handlers/move_attack.py:141`, ON_HIT)
pub fn アイスハンマー_lower_attacker_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spe, -1)], 1.0)
}

/// `アクアステップ_boost_attacker_spe` (`handlers/move_attack.py:149`, ON_HIT)
pub fn アクアステップ_boost_attacker_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spe, 1)], 1.0)
}

/// `アクアブレイク_lower_defender_def` (`handlers/move_attack.py:153`, ON_DAMAGE_HIT)
pub fn アクアブレイク_lower_defender_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Def, -1)], 0.2)
}

/// `あくのはどう_apply_flinch` (`handlers/move_attack.py:157`, ON_DAMAGE_HIT)
pub fn あくのはどう_apply_flinch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.2)
}

/// `アシッドボム_sharply_lower_defender_spd` (`handlers/move_attack.py:185`, ON_DAMAGE_HIT)
pub fn アシッドボム_sharply_lower_defender_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spd, -2)], 1.0)
}

/// `アーマーキャノン_lower_attacker_def_spd` (`handlers/move_attack.py:239`, ON_HIT)
pub fn アーマーキャノン_lower_attacker_def_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Def, -1), (Stat::Spd, -1)], 1.0)
}

/// `アームハンマー_lower_attacker_spe` (`handlers/move_attack.py:243`, ON_HIT)
pub fn アームハンマー_lower_attacker_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spe, -1)], 1.0)
}

/// `いびき_apply_flinch` (`handlers/move_attack.py:300`, ON_DAMAGE_HIT)
pub fn いびき_apply_flinch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.3)
}

/// `いわなだれ_apply_flinch` (`handlers/move_attack.py:319`, ON_DAMAGE_HIT): いわなだれ: 命中時に20%でひるませる（チャンピオンズで30%から変更）。
pub fn いわなだれ_apply_flinch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.2)
}

/// `インファイト_lower_attacker_def_spd` (`handlers/move_attack.py:324`, ON_HIT): インファイト: 命中時に確定で自分の『ぼうぎょ』『とくぼう』ランクが1段階ずつ下がる。
pub fn インファイト_lower_attacker_def_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Def, -1), (Stat::Spd, -1)], 1.0)
}

/// `ウェーブタックル_recoil` (`handlers/move_attack.py:370`, ON_HIT)
pub fn ウェーブタックル_recoil(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = pyval_i32(&v);
    _recoil(b, c, d, 1.0 / 3.0);
    HR::cont(v)
}

/// `ウッドハンマー_recoil` (`handlers/move_attack.py:403`, ON_HIT)
pub fn ウッドハンマー_recoil(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = pyval_i32(&v);
    _recoil(b, c, d, 1.0 / 3.0);
    HR::cont(v)
}

/// `ウッドホーン_drain` (`handlers/move_attack.py:407`, ON_HIT): ウッドホーンの回復量を計算する。
pub fn ウッドホーン_drain(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = pyval_i32(&v);
    _drain_hp(b, c, d, 0.5);
    HR::cont(v)
}

/// `うらみつらみ_lower_defender_atk` (`handlers/move_attack.py:420`, ON_DAMAGE_HIT)
pub fn うらみつらみ_lower_defender_atk(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Atk, -1)], 1.0)
}

/// `エアスラッシュ_apply_flinch` (`handlers/move_attack.py:424`, ON_DAMAGE_HIT)
pub fn エアスラッシュ_apply_flinch(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.3)
}

/// `エナジーボール_lower_defender_spd` (`handlers/move_attack.py:457`, ON_DAMAGE_HIT)
pub fn エナジーボール_lower_defender_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spd, -1)], 0.1)
}

/// `エレキネット_lower_defender_spe` (`handlers/move_attack.py:461`, ON_DAMAGE_HIT)
pub fn エレキネット_lower_defender_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spe, -1)], 1.0)
}

/// `オーバーヒート_lower_attacker_spa` (`handlers/move_attack.py:572`, ON_HIT)
pub fn オーバーヒート_lower_attacker_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spa, -2)], 1.0)
}

/// `オーラぐるま_boost_attacker_spe` (`handlers/move_attack.py:580`, ON_HIT)
pub fn オーラぐるま_boost_attacker_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spe, 1)], 1.0)
}

/// `あおいほのお_apply_burn_to_defender` (`handlers/move_attack.py:145`, ON_DAMAGE_HIT)
pub fn あおいほのお_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.2)
}

/// `アフロブレイク_recoil` (`handlers/move_attack.py:217`, ON_HIT)
pub fn アフロブレイク_recoil(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = pyval_i32(&v);
    _recoil(b, c, d, 0.25);
    HR::cont(v)
}

/// `あやしいかぜ_boost_all_stats` (`handlers/move_attack.py:221`, ON_HIT)
pub fn あやしいかぜ_boost_all_stats(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(
        b,
        c,
        v,
        &[
            (Stat::Atk, 1),
            (Stat::Def, 1),
            (Stat::Spa, 1),
            (Stat::Spd, 1),
            (Stat::Spe, 1),
        ],
        0.1,
    )
}

/// `あわ_lower_defender_spe` (`handlers/move_attack.py:235`, ON_DAMAGE_HIT)
pub fn あわ_lower_defender_spe(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spe, -1)], 0.1)
}

/// `いじげんラッシュ_lower_attacker_def` (`handlers/move_attack.py:261`, ON_HIT)
pub fn いじげんラッシュ_lower_attacker_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Def, -1)], 1.0)
}

/// `いてつくしせん_apply_freeze_to_defender` (`handlers/move_attack.py:279`, ON_DAMAGE_HIT): いてつくしせんの追加効果: 10%の確率で相手をこおり状態にする。
pub fn いてつくしせん_apply_freeze_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Freeze, None, 0.1)
}

/// `いにしえのうた_apply_sleep_to_defender` (`handlers/move_attack.py:284`, ON_DAMAGE_HIT): いにしえのうたの追加効果: 10%の確率で相手をねむり状態にする。
pub fn いにしえのうた_apply_sleep_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Sleep, None, 0.1)
}

/// `いわくだき_lower_defender_def` (`handlers/move_attack.py:315`, ON_DAMAGE_HIT)
pub fn いわくだき_lower_defender_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Def, -1)], 0.5)
}

/// `おしゃべり_apply_confusion` (`handlers/move_attack.py:550`, ON_DAMAGE_HIT): おしゃべりの追加効果: 相手をこんらん状態にする（確率100%）。
pub fn おしゃべり_apply_confusion(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_confusion_to_defender(b, c, v, 1.0)
}

/// `おどろかす_apply_flinch` (`handlers/move_attack.py:555`, ON_DAMAGE_HIT)
pub fn おどろかす_apply_flinch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.3)
}

/// `オーラウイング_boost_attacker_spe` (`handlers/move_attack.py:576`, ON_HIT)
pub fn オーラウイング_boost_attacker_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spe, 1)], 1.0)
}

/// `オーロラビーム_lower_defender_atk` (`handlers/move_attack.py:591`, ON_DAMAGE_HIT)
pub fn オーロラビーム_lower_defender_atk(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Atk, -1)], 0.1)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    #[test]
    fn iron_tail_lowers_def_and_keeps_damage_value() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        b.test.secondary_chance = Some(1.0);
        let mut c = attack_ctx(&b, 0, Move::IronTail);
        let r = super::アイアンテール_lower_defender_def(&mut b, &mut c, PyVal::Int(40));
        assert_eq!(r.value, PyVal::Int(40));
        assert_eq!(b.mon(foe_of(&b, 0)).boosts[Stat::Def as usize], -1);
    }
    use super::*;
    use crate::state::Interrupt;

    #[test]
    fn recoil_and_drain_wrappers_keep_value() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::WoodHammer);
        let att = c.attacker;
        let max = b.mon(att).max_hp() as i32;
        let r = ウッドハンマー_recoil(&mut b, &mut c, PyVal::Int(30));
        assert_eq!(r.value, PyVal::Int(30));
        assert_eq!(b.mon(att).hp as i32, max - 10);
        let r = ウッドホーン_drain(&mut b, &mut c, PyVal::Int(9));
        assert_eq!(r.value, PyVal::Int(9));
        assert_eq!(b.mon(att).hp as i32, max - 5); // round_half_up(4.5) = 5
    }

    #[test]
    fn pivot_requires_switchable_bench() {
        let mut b = battle3(&[Species::Pikachu, Species::Eevee], &[Species::Magikarp]);
        let mut c = attack_ctx(&b, 0, Move::UTurn);
        pivot(&mut b, &mut c, PyVal::Int(10));
        assert_eq!(b.state(0).interrupt, Interrupt::Pivot);
        let mut c = attack_ctx(&b, 1, Move::UTurn);
        pivot(&mut b, &mut c, PyVal::Int(10));
        assert_eq!(b.state(1).interrupt, Interrupt::None);
    }

    #[test]
    fn steel_roller_needs_terrain_and_clears_it() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::SteelRoller);
        assert_eq!(
            アイアンローラー_check_terrain(&mut b, &mut c, true),
            HR::stop(false)
        );
        assert_eq!(*log_codes(&b).last().unwrap(), LogCode::MoveFailed);
        b.set_terrain(Terrain::ElectricTerrain, 5);
        assert_eq!(
            アイアンローラー_check_terrain(&mut b, &mut c, true),
            HR::cont(true)
        );
        アイアンローラー_clear_terrain_on_zero_damage(&mut b, &mut c, PyVal::Int(5));
        assert_eq!(b.terrain(), Terrain::ElectricTerrain);
        アイアンローラー_clear_terrain_on_zero_damage(&mut b, &mut c, PyVal::Int(0));
        assert_eq!(b.terrain(), Terrain::None);
    }

    #[test]
    fn stored_power_counts_positive_ranks() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::StoredPower);
        let att = c.attacker;
        b.mon_mut(att).boosts[Stat::Atk.idx()] = 2;
        b.mon_mut(att).boosts[Stat::Evasion.idx()] = 1;
        b.mon_mut(att).boosts[Stat::Def.idx()] = -3;
        let r = アシストパワー_boost_power_by_rank(&mut b, &mut c, Some(20));
        assert_eq!(r.value, Some(80));
    }

    #[test]
    fn thrash_applies_and_ticks_once() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Outrage);
        let att = c.attacker;
        let mut rb = b.clone();
        let n = rb.rng().randint(2, 3) as i16;
        あばれる_apply(&mut b, &mut c, PyVal::Int(10));
        let vs = b.mon(att).get_volatile(Volatile::Thrash).unwrap();
        assert_eq!(vs.count, Some(n - 1));
        // 継続中は何もしない
        あばれる_apply(&mut b, &mut c, PyVal::Int(10));
        assert_eq!(
            b.mon(att).get_volatile(Volatile::Thrash).unwrap().count,
            Some(n - 1)
        );
    }

    #[test]
    fn snore_fails_when_awake() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Snore);
        assert_eq!(いびき_check_sleep(&mut b, &mut c, true), HR::stop(false));
        b.mon_mut(c.attacker).ailment = crate::state::AilmentState::new(Ailment::Sleep, Some(2));
        assert_eq!(いびき_check_sleep(&mut b, &mut c, true), HR::cont(true));
    }

    #[test]
    fn weather_ball_in_rain() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::WeatherBall);
        assert_eq!(
            ウェザーボール_modify_move_type(&mut b, &mut c, Type::Normal).value,
            Type::Normal
        );
        assert_eq!(
            ウェザーボール_power_modifier(&mut b, &mut c, Some(50)).value,
            Some(50)
        );
        b.set_weather(Weather::Rain, 5);
        assert_eq!(
            ウェザーボール_modify_move_type(&mut b, &mut c, Type::Normal).value,
            Type::Water
        );
        assert_eq!(
            ウェザーボール_power_modifier(&mut b, &mut c, Some(50)).value,
            Some(100)
        );
    }

    #[test]
    fn electro_ball_speed_ratio() {
        let mut b = battle1(Species::Pikachu, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::ElectroBall);
        let (att, def) = (c.attacker, c.defender.unwrap());
        for (a, d, p) in [
            (300, 100, 120),
            (400, 100, 150),
            (199, 100, 60),
            (99, 100, 40),
        ] {
            b.mon_mut(att).stats[Stat::Spe.idx()] = a;
            b.mon_mut(def).stats[Stat::Spe.idx()] = d;
            assert_eq!(
                エレキボール_calc_power(&mut b, &mut c, Some(1)).value,
                Some(p)
            );
        }
    }

    #[test]
    fn echoed_voice_power_progression() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::EchoedVoice);
        assert_eq!(
            エコーボイス_calc_power(&mut b, &mut c, Some(40)).value,
            Some(40)
        );
        エコーボイス_record_use(&mut b, &mut c, true);
        b.turn += 1;
        assert_eq!(
            エコーボイス_calc_power(&mut b, &mut c, Some(40)).value,
            Some(80)
        );
        エコーボイス_record_use(&mut b, &mut c, true);
        b.turn += 2;
        assert_eq!(
            エコーボイス_calc_power(&mut b, &mut c, Some(40)).value,
            Some(40)
        );
    }

    #[test]
    fn bind_uses_rng_and_ratio() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Bind);
        let mut rb = b.clone();
        let n = rb.rng().randint(4, 5) as i16;
        apply_bind_to_defender(&mut b, &mut c, PyVal::Int(5));
        let vs = b
            .mon(c.defender.unwrap())
            .get_volatile(Volatile::PartiallyTrapped)
            .unwrap();
        assert_eq!(vs.count, Some(n));
        assert_eq!(vs.bind_damage_ratio, 1.0 / 8.0);
    }

    #[test]
    fn hp_and_weight_power_tables() {
        assert_eq!(hp_low_to_power(1, 100), 200);
        assert_eq!(hp_low_to_power(100, 100), 20);
        assert_eq!(hp_low_to_power(20, 100), 100);
        assert_eq!(weight_to_power(9.9), 20);
        assert_eq!(weight_to_power(200.0), 120);
    }
}
