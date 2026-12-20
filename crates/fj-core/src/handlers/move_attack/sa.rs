//! `handlers/move_attack.py`: 先頭が「sa」行の関数。

#[allow(unused_imports)]
use super::common::{_drain_hp, _recoil};
#[allow(unused_imports)]
use crate::handlers::prelude::*;

use super::a::{
    break_screens, charge_volatile, crash_damage, fail_move, hp_low_to_power, is_sunny, pyval_i32,
    ranked_stat, sucker_punch_can_apply, thaw_attacker,
};

/// `Gのちから_gravity_boost` (`handlers/move_attack.py:225`, ON_CALC_POWER_MODIFIER): じゅうりょく中 1.5 倍。
pub fn Gのちから_gravity_boost(b: &mut Battle, _c: &mut AttackCtx, v: i32) -> HR<i32> {
    if b.global.slots[GlobalField::Gravity as usize].is_active() {
        return HR::cont(apply_fixed_modifier(v as i64, 6144) as i32);
    }
    HR::cont(v)
}

/// `サイコファング_break_screens` (`:1271`, ON_BEFORE_APPLY_MOVE)。
pub fn サイコファング_break_screens(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    break_screens(b, c);
    HR::cont(v)
}

/// `サイコブレイド_calc_power` (`:1284`, ON_CALC_POWER_MODIFIER): エレキフィールド中 1.5 倍。
pub fn サイコブレイド_calc_power(b: &mut Battle, _c: &mut AttackCtx, v: i32) -> HR<i32> {
    if b.terrain() == Terrain::ElectricTerrain {
        return HR::cont(apply_fixed_modifier(v as i64, 6144) as i32);
    }
    HR::cont(v)
}

/// `さばきのつぶて_modify_move_type` (`:1298`, ON_MODIFY_MOVE_TYPE): プレートのタイプ (`PLATE_TO_TYPE`)。
pub fn さばきのつぶて_modify_move_type(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Type,
) -> HR<Type> {
    let m = b.mon(c.attacker);
    let plate = if m.has_item(None, false) {
        m.item.name()
    } else {
        Item::None
    };
    let t = match plate {
        Item::FlamePlate => Type::Fire,
        Item::MeadowPlate => Type::Grass,
        Item::SplashPlate => Type::Water,
        Item::ZapPlate => Type::Electric,
        Item::IciclePlate => Type::Ice,
        Item::FistPlate => Type::Fighting,
        Item::ToxicPlate => Type::Poison,
        Item::EarthPlate => Type::Ground,
        Item::SkyPlate => Type::Flying,
        Item::MindPlate => Type::Psychic,
        Item::InsectPlate => Type::Bug,
        Item::StonePlate => Type::Rock,
        Item::SpookyPlate => Type::Ghost,
        Item::DracoPlate => Type::Dragon,
        Item::DreadPlate => Type::Dark,
        Item::IronPlate => Type::Steel,
        Item::PixiePlate => Type::Fairy,
        _ => v,
    };
    HR::cont(t)
}

/// `さわぐ_apply` (`:1311`, ON_HIT): 初回のみ さわぐ (count=3)。
pub fn さわぐ_apply(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let att = c.attacker;
    if b.mon(att).has_volatile(Volatile::Uproar) {
        return HR::cont(v);
    }
    let init = VolatileInit {
        count: Some(3),
        source: Some(att),
        move_name: Some(c.mv.id),
        ..Default::default()
    };
    b.apply_volatile(att, Volatile::Uproar, init);
    HR::cont(v)
}

/// `サンダーダイブ_crash` (`:1327`, ON_MISS): 最大 HP の 1/2 (fixed_recoil)。
pub fn サンダーダイブ_crash(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    crash_damage(b, c, HpReason::FixedRecoil);
    HR::cont(v)
}

/// `シェルアームズ_check_contact` (`:1341`, ON_CHECK_CONTACT): 物理のときのみ接触。
pub fn シェルアームズ_check_contact(
    _b: &mut Battle,
    c: &mut AttackCtx,
    _v: bool,
) -> HR<bool> {
    HR::cont(c.mv.category == MoveCategory::Physical)
}

/// `シェルアームズ_modify_move_category` (`:1346`, ON_MODIFY_MOVE_CATEGORY): A/B と C/D の比較 (同値は既定)。
pub fn シェルアームズ_modify_move_category(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: MoveCategory,
) -> HR<MoveCategory> {
    let att = c.attacker;
    let def = c.defender.expect("シェルアームズ: defender");
    let atk = ranked_stat(b, att, Stat::Atk);
    let spa = ranked_stat(b, att, Stat::Spa);
    let de = ranked_stat(b, def, Stat::Def);
    let spd = ranked_stat(b, def, Stat::Spd);
    if atk * spd > spa * de {
        return HR::cont(MoveCategory::Physical);
    }
    HR::cont(v)
}

/// `しおふき_calc_power` (`:1376`, ON_MODIFY_BASE_POWER): `max(1, 150 * hp // max_hp)`。
pub fn しおふき_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    _v: Option<i32>,
) -> HR<Option<i32>> {
    let m = b.mon(c.attacker);
    HR::cont(Some((150 * m.hp as i32 / m.max_hp() as i32).max(1)))
}

/// `しおみず_double_power_if_defender_hp_half_or_less` (`:1382`, ON_CALC_POWER_MODIFIER)。
pub fn しおみず_double_power_if_defender_hp_half_or_less(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    let d = b.mon(c.defender.expect("しおみず: defender"));
    if d.hp as i32 * 2 <= d.max_hp() as i32 {
        return HR::cont(apply_fixed_modifier(v as i64, 8192) as i32);
    }
    HR::cont(v)
}

/// `しっとのほのお_apply_burn_to_defender` (`:1393`, ON_DAMAGE_HIT): そのターンにランクが上がった相手をやけど。
pub fn しっとのほのお_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let def = c.defender.expect("しっとのほのお: defender");
    if !b.mon(def).mem_turn.stat_raised {
        return HR::cont(v);
    }
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 1.0)
}

/// `しっぺがえし_double_power_when_second` (`:1400`, ON_MODIFY_BASE_POWER)。
pub fn しっぺがえし_double_power_when_second(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    let def_seat = b.seat_of(c.defender.expect("しっぺがえし: defender"));
    if b.state(def_seat).has_switched {
        return HR::cont(v);
    }
    let seat = b.seat_of(c.attacker);
    if b.is_second_actor(seat) == Some(true) {
        return HR::cont(v.map(|x| x * 2));
    }
    HR::cont(v)
}

/// `シャカシャカほう_thaw_attacker` (`:1431`, ON_TRY_ACTION)。
pub fn シャカシャカほう_thaw_attacker(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    thaw_attacker(b, c, v)
}

/// `シャドーレイ_disable_defender_ability` (`:1449`, ON_SETUP_MOVE)。
pub fn シャドーレイ_disable_defender_ability(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: (),
) -> HR<()> {
    let mon = c.defender.expect("シャドーレイ: defender");
    if b.mon(mon)
        .ability
        .has_flag(AbilityFlag::MoldBreakerIgnorable)
    {
        b.add_ability_disabled_reason(mon, DisableReason::MoongeistBeam);
    }
    HR::cont(v)
}

/// `シャドーレイ_restore_defender_ability` (`:1457`, ON_TEARDOWN_MOVE)。
pub fn シャドーレイ_restore_defender_ability(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: (),
) -> HR<()> {
    let mon = c.defender.expect("シャドーレイ: defender");
    b.remove_ability_disabled_reason(mon, DisableReason::MoongeistBeam);
    HR::cont(v)
}

/// `じたばた_calc_power` (`:1480`, ON_MODIFY_BASE_POWER)。
pub fn じたばた_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    _v: Option<i32>,
) -> HR<Option<i32>> {
    let m = b.mon(c.attacker);
    HR::cont(Some(hp_low_to_power(m.hp as i32, m.max_hp() as i32)))
}

/// `じだんだ_calc_power` (`:1485`, ON_MODIFY_BASE_POWER)。
pub fn じだんだ_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if b.mon(c.attacker).mem_switch.failed_or_immobile {
        return HR::cont(v.map(|x| x * 2));
    }
    HR::cont(v)
}

/// `じばく_pay_hp` (`:1498`, ON_PAY_HP): 現在 HP を全消費。
pub fn じばく_pay_hp(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    let att = c.attacker;
    let hp = b.mon(att).hp as i32;
    b.modify_hp(att, HpDelta::Value(-hp), Some(att), HpReason::SelfCost);
    HR::cont(v)
}

/// `ジャイロボール_calc_power` (`:1504`, ON_MODIFY_BASE_POWER)。
pub fn ジャイロボール_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    _v: Option<i32>,
) -> HR<Option<i32>> {
    let atk_speed = b.calc_effective_speed(c.attacker);
    let def_speed = b.calc_effective_speed(c.defender.expect("ジャイロボール: defender"));
    let power = if atk_speed <= 0 {
        1
    } else {
        (floordiv(25 * def_speed as i64, atk_speed as i64) + 1).min(150) as i32
    };
    HR::cont(Some(power))
}

/// `じんらい_try_move` (`:1532`, ON_TRY_MOVE_1): ふいうちと同条件。
pub fn じんらい_try_move(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if !sucker_punch_can_apply(b, c) {
        return fail_move(b, c, LogCode::MoveFailed, "じんらい");
    }
    HR::cont(v)
}

/// `スケイルショット_apply_stat_change` (`:1554`, ON_DAMAGE_HIT): 最終ヒット (or 相手ひんし) で B-1 S+1。
pub fn スケイルショット_apply_stat_change(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let def = c.defender.expect("スケイルショット: defender");
    if c.hit_index != c.hit_count && !b.mon(def).fainted() {
        return HR::cont(v);
    }
    let att = c.attacker;
    b.modify_stats(
        att,
        &[(Stat::Def, -1), (Stat::Spe, 1)],
        Some(att),
        StatReason::None,
    );
    HR::cont(v)
}

/// `スチームバースト_thaw_attacker` (`:1576`, ON_TRY_ACTION)。
pub fn スチームバースト_thaw_attacker(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    thaw_attacker(b, c, v)
}

/// `せいなるつるぎ_ignore_def_rank` (`:1611`, ON_CALC_DEF_RANK_MODIFIER)。
pub fn せいなるつるぎ_ignore_def_rank(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    _v: f64,
) -> HR<f64> {
    HR::cont(1.0)
}

/// `せいなるつるぎ_ignore_evasion` (`:1616`, ON_GET_STAT_RANK): 回避ランクを 0 に。
pub fn せいなるつるぎ_ignore_evasion(
    _b: &mut Battle,
    _c: &mut AttackCtx,
    v: (i8, i8),
) -> HR<(i8, i8)> {
    HR::cont((v.0, 0))
}

/// `せいなるほのお_thaw_attacker` (`:1626`, ON_TRY_ACTION)。
pub fn せいなるほのお_thaw_attacker(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    thaw_attacker(b, c, v)
}

/// `ぜったいれいど_check_ice_immunity` (`:1640`, ON_TRY_MOVE_2)。
pub fn ぜったいれいど_check_ice_immunity(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    if b.has_type(c.defender.expect("ぜったいれいど: defender"), Type::Ice) {
        return fail_move(b, c, LogCode::MoveImmuned, "ぜったいれいど_こおりタイプ");
    }
    HR::cont(v)
}

/// `ぜったいれいど_modify_accuracy` (`:1655`, ON_MODIFY_ACCURACY)。
pub fn ぜったいれいど_modify_accuracy(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if !b.has_type(c.attacker, Type::Ice) {
        return HR::cont(Some(20));
    }
    HR::cont(v)
}

/// `ソーラービーム_charge` (`:1666`, ON_MOVE_CHARGE)。
pub fn ソーラービーム_charge(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    charge_volatile(b, c, v, Volatile::SolarBeam)
}

/// `ソーラービーム_halve_power` (`:1671`, ON_CALC_POWER_MODIFIER): あめ/おおあめ/すなあらし/ゆき で半減。
pub fn ソーラービーム_halve_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let w = b.weather_for(c.attacker);
    if matches!(
        w,
        Weather::Rain | Weather::PrimordialSea | Weather::Sandstorm | Weather::Snow
    ) {
        return HR::cont(apply_fixed_modifier(v as i64, 2048) as i32);
    }
    HR::cont(v)
}

/// `ソーラービーム系_weather_skip` (`:1710`)。
fn solar_weather_skip(b: &mut Battle, c: &AttackCtx, v: bool, name: Volatile) -> HR<bool> {
    let att = c.attacker;
    if !b.mon(att).has_volatile(name) && is_sunny(b.weather_for(att)) {
        return HR::stop(v);
    }
    HR::cont(v)
}

/// `ソーラービーム_weather_skip` (`:1684`, ON_MOVE_CHARGE)。
pub fn ソーラービーム_weather_skip(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    solar_weather_skip(b, c, v, Volatile::SolarBeam)
}

/// `ソーラーブレード_charge` (`:1731`, ON_MOVE_CHARGE)。
pub fn ソーラーブレード_charge(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    charge_volatile(b, c, v, Volatile::SolarBlade)
}

/// `ソーラーブレード_weather_skip` (`:1736`, ON_MOVE_CHARGE)。
pub fn ソーラーブレード_weather_skip(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    solar_weather_skip(b, c, v, Volatile::SolarBlade)
}

// ---------------------------------------------------------------------------
// 単純ラッパ (modify_*_stats / apply_* / _recoil / _drain_hp)
// ---------------------------------------------------------------------------

/// `_3ぼんのや_apply_flinch` (`handlers/move_attack.py:71`, ON_DAMAGE_HIT)
pub fn _3ぼんのや_apply_flinch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.3)
}

/// `_3ぼんのや_lower_defender_def` (`handlers/move_attack.py:74`, ON_DAMAGE_HIT)
pub fn _3ぼんのや_lower_defender_def(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Def, -1)], 0.5)
}

/// `Gのちから_lower_defender_def` (`handlers/move_attack.py:231`, ON_DAMAGE_HIT)
pub fn Gのちから_lower_defender_def(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Def, -1)], 1.0)
}

/// `_10まんボルト_apply_paralysis_to_defender` (`handlers/move_attack.py:718`, ON_DAMAGE_HIT)
pub fn _10まんボルト_apply_paralysis_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 0.1)
}

/// `サイコキネシス_lower_defender_spd` (`handlers/move_attack.py:1262`, ON_DAMAGE_HIT)
pub fn サイコキネシス_lower_defender_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spd, -1)], 0.1)
}

/// `サイコノイズ_apply_volatile_to_defender` (`handlers/move_attack.py:1266`, ON_DAMAGE_HIT): サイコノイズの追加効果: 100%の確率で、相手を2ターンの間『かいふくふうじ』状態にする。
pub fn サイコノイズ_apply_volatile_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_volatile_to_defender(
        b,
        c,
        v,
        Volatile::HealBlock,
        VolatileInit {
            count: Some(2),
            ..Default::default()
        },
        1.0,
    )
}

/// `シェルアームズ_apply_poison_to_defender` (`handlers/move_attack.py:1337`, ON_DAMAGE_HIT)
pub fn シェルアームズ_apply_poison_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Poison, None, 0.2)
}

/// `シェルブレード_lower_defender_def` (`handlers/move_attack.py:1367`, ON_DAMAGE_HIT)
pub fn シェルブレード_lower_defender_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Def, -1)], 0.5)
}

/// `しおづけ_apply_volatile_to_defender` (`handlers/move_attack.py:1371`, ON_DAMAGE_HIT): しおづけの追加効果: 100%の確率で相手をしおづけ揮発状態にする。
pub fn しおづけ_apply_volatile_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::SaltCure, VolatileInit::default(), 1.0)
}

/// `しねんのずつき_apply_flinch` (`handlers/move_attack.py:1417`, ON_DAMAGE_HIT)
pub fn しねんのずつき_apply_flinch(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.2)
}

/// `シャカシャカほう_apply_burn_to_defender` (`handlers/move_attack.py:1421`, ON_DAMAGE_HIT)
pub fn シャカシャカほう_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.2)
}

/// `シャカシャカほう_drain` (`handlers/move_attack.py:1425`, ON_HIT): シャカシャカほうの回復量を計算する。
pub fn シャカシャカほう_drain(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = pyval_i32(&v);
    _drain_hp(b, c, d, 0.5);
    HR::cont(v)
}

/// `シャドーボール_lower_defender_spd` (`handlers/move_attack.py:1445`, ON_DAMAGE_HIT)
pub fn シャドーボール_lower_defender_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spd, -1)], 0.2)
}

/// `じごくづき_apply_volatile_to_defender` (`handlers/move_attack.py:1475`, ON_DAMAGE_HIT): じごくづきの追加効果: 2ターンの間、相手が音技を使えなくなる。
pub fn じごくづき_apply_volatile_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_volatile_to_defender(
        b,
        c,
        v,
        Volatile::ThroatChop,
        VolatileInit {
            count: Some(2),
            ..Default::default()
        },
        1.0,
    )
}

/// `じならし_lower_defender_spe` (`handlers/move_attack.py:1494`, ON_DAMAGE_HIT)
pub fn じならし_lower_defender_spe(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spe, -1)], 1.0)
}

/// `じゃれつく_lower_defender_atk` (`handlers/move_attack.py:1524`, ON_DAMAGE_HIT)
pub fn じゃれつく_lower_defender_atk(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Atk, -1)], 0.1)
}

/// `じんつうりき_apply_flinch` (`handlers/move_attack.py:1528`, ON_DAMAGE_HIT)
pub fn じんつうりき_apply_flinch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.1)
}

/// `スケイルノイズ_lower_attacker_def` (`handlers/move_attack.py:1567`, ON_HIT): スケイルノイズ: 命中後、攻撃側のぼうぎょを1段階下げる。
pub fn スケイルノイズ_lower_attacker_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Def, -1)], 1.0)
}

/// `すてみタックル_recoil` (`handlers/move_attack.py:1590`, ON_HIT)
pub fn すてみタックル_recoil(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = pyval_i32(&v);
    _recoil(b, c, d, 1.0 / 3.0);
    HR::cont(v)
}

/// `ソウルクラッシュ_lower_defender_spa` (`handlers/move_attack.py:1662`, ON_DAMAGE_HIT)
pub fn ソウルクラッシュ_lower_defender_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spa, -1)], 1.0)
}

/// `サイケこうせん_apply_confusion_to_defender` (`handlers/move_attack.py:1257`, ON_DAMAGE_HIT): サイケこうせんの追加効果: 10%の確率で相手をこんらん状態にする。
pub fn サイケこうせん_apply_confusion_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_confusion_to_defender(b, c, v, 0.1)
}

/// `サイコブースト_sharply_lower_attacker_spa` (`handlers/move_attack.py:1294`, ON_HIT)
pub fn サイコブースト_sharply_lower_attacker_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spa, -2)], 1.0)
}

/// `したでなめる_apply_paralysis_to_defender` (`handlers/move_attack.py:1389`, ON_DAMAGE_HIT)
pub fn したでなめる_apply_paralysis_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 0.3)
}

/// `しんぴのちから_boost_attacker_spa` (`handlers/move_attack.py:1463`, ON_HIT)
pub fn しんぴのちから_boost_attacker_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spa, 1)], 1.0)
}

/// `シードフレア_sharply_lower_defender_spd` (`handlers/move_attack.py:1467`, ON_DAMAGE_HIT)
pub fn シードフレア_sharply_lower_defender_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spd, -2)], 0.4)
}

/// `じごくぐるま_recoil` (`handlers/move_attack.py:1471`, ON_HIT)
pub fn じごくぐるま_recoil(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = pyval_i32(&v);
    _recoil(b, c, d, 0.25);
    HR::cont(v)
}

/// `じゃどくのくさり_apply_toxic_to_defender` (`handlers/move_attack.py:1520`, ON_DAMAGE_HIT)
pub fn じゃどくのくさり_apply_toxic_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Toxic, None, 0.5)
}

/// `すいとる_drain` (`handlers/move_attack.py:1548`, ON_HIT): すいとるの回復量を計算する。
pub fn すいとる_drain(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = pyval_i32(&v);
    _drain_hp(b, c, d, 0.5);
    HR::cont(v)
}

/// `スチームバースト_apply_burn_to_defender` (`handlers/move_attack.py:1572`, ON_DAMAGE_HIT)
pub fn スチームバースト_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.3)
}

/// `スパーク_apply_paralysis_to_defender` (`handlers/move_attack.py:1594`, ON_DAMAGE_HIT)
pub fn スパーク_apply_paralysis_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 0.3)
}

/// `スモッグ_apply_poison_to_defender` (`handlers/move_attack.py:1598`, ON_DAMAGE_HIT)
pub fn スモッグ_apply_poison_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Poison, None, 0.4)
}

/// `ずつき_apply_flinch` (`handlers/move_attack.py:1602`, ON_DAMAGE_HIT)
pub fn ずつき_apply_flinch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.3)
}

/// `せいなるほのお_apply_burn_to_defender` (`handlers/move_attack.py:1622`, ON_DAMAGE_HIT)
pub fn せいなるほのお_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.5)
}
