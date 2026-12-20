//! `handlers/move_attack.py`: 先頭が「ta」行の関数。

#[allow(unused_imports)]
use super::common::{_drain_hp, _recoil};
#[allow(unused_imports)]
use crate::handlers::prelude::*;

use super::a::{
    crash_damage, fail_move, force_switch_random, positive_rank_sum, pyval_i32, ranked_stat,
};

/// `DDラリアット_ignore_def_rank` (`handlers/move_attack.py:1606`, ON_CALC_DEF_RANK_MODIFIER)。
pub fn DDラリアット_ignore_def_rank(_b: &mut Battle, _c: &mut AttackCtx, _v: f64) -> HR<f64> {
    HR::cont(1.0)
}

/// `たたりめ_double_power_when_ailment` (`:1745`, ON_MODIFY_BASE_POWER)。
pub fn たたりめ_double_power_when_ailment(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if b.mon(c.defender.expect("たたりめ: defender"))
        .ailment
        .is_active()
    {
        return HR::cont(v.map(|x| x * 2));
    }
    HR::cont(v)
}

/// だいちのはどう: フィールド → タイプ。
fn terrain_pulse_type(t: Terrain) -> Option<Type> {
    match t {
        Terrain::ElectricTerrain => Some(Type::Electric),
        Terrain::GrassyTerrain => Some(Type::Grass),
        Terrain::MistyTerrain => Some(Type::Fairy),
        Terrain::PsychicTerrain => Some(Type::Psychic),
        Terrain::None => None,
    }
}

/// `だいちのはどう_modify_move_type` (`:1760`, ON_MODIFY_MOVE_TYPE)。
pub fn だいちのはどう_modify_move_type(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Type,
) -> HR<Type> {
    if b.is_floating(c.attacker) {
        return HR::cont(v);
    }
    HR::cont(terrain_pulse_type(b.terrain()).unwrap_or(v))
}

/// `だいちのはどう_power_modifier` (`:1777`, ON_MODIFY_BASE_POWER)。
pub fn だいちのはどう_power_modifier(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if b.is_floating(c.attacker) {
        return HR::cont(v);
    }
    if terrain_pulse_type(b.terrain()).is_some() {
        return HR::cont(v.map(|x| x * 2));
    }
    HR::cont(v)
}

/// `だいばくはつ_pay_hp` (`:1787`, ON_PAY_HP)。
pub fn だいばくはつ_pay_hp(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    let att = c.attacker;
    let hp = b.mon(att).hp as i32;
    b.modify_hp(att, HpDelta::Value(-hp), Some(att), HpReason::SelfCost);
    HR::cont(v)
}

/// `ダメおし_double_power_when_hit` (`:1809`, ON_MODIFY_BASE_POWER)。
pub fn ダメおし_double_power_when_hit(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if b.mon(c.defender.expect("ダメおし: defender"))
        .mem_turn
        .hits_taken
        > 0
    {
        return HR::cont(v.map(|x| x * 2));
    }
    HR::cont(v)
}

/// `つけあがる_calc_power` (`:1822`, ON_MODIFY_BASE_POWER)。
pub fn つけあがる_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    let s = positive_rank_sum(b, c.attacker);
    HR::cont(v.map(|x| x + 20 * s))
}

/// `ツタこんぼう_modify_move_type` (`:1834`, ON_MODIFY_MOVE_TYPE): オーガポンならフォルムの基本タイプ末尾。
pub fn ツタこんぼう_modify_move_type(b: &mut Battle, c: &mut AttackCtx, v: Type) -> HR<Type> {
    let m = b.mon(c.attacker);
    if !m.name().name().starts_with("オーガポン") {
        return HR::cont(v);
    }
    HR::cont(*m.base_types().last().expect("ツタこんぼう: base_types"))
}

/// `てっていこうせん_pay_hp` (`:1851`, ON_PAY_HP): 最大 HP の 1/2 切り上げ (fixed_recoil)。
pub fn てっていこうせん_pay_hp(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    let att = c.attacker;
    let cost = ((b.mon(att).max_hp() as i32 + 1) / 2).max(1);
    b.modify_hp(att, HpDelta::Value(-cost), Some(att), HpReason::FixedRecoil);
    HR::cont(v)
}

fn is_stellar(b: &Battle, mon: MonRef) -> bool {
    b.mon(mon).active_tera_type() == Some(Type::Stellar)
}

/// `テラクラスター_modify_move_category` (`:1861`, ON_MODIFY_MOVE_CATEGORY)。
pub fn テラクラスター_modify_move_category(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: MoveCategory,
) -> HR<MoveCategory> {
    let mon = c.attacker;
    if is_stellar(b, mon) && ranked_stat(b, mon, Stat::Atk) > ranked_stat(b, mon, Stat::Spa) {
        return HR::cont(MoveCategory::Physical);
    }
    HR::cont(v)
}

/// `テラクラスター_modify_move_type` (`:1872`, ON_MODIFY_MOVE_TYPE)。
pub fn テラクラスター_modify_move_type(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Type,
) -> HR<Type> {
    if is_stellar(b, c.attacker) {
        return HR::cont(Type::Stellar);
    }
    HR::cont(v)
}

/// `テラクラスター_reduce_damage` (`:1879`, ON_CALC_DAMAGE_MODIFIER)。
pub fn テラクラスター_reduce_damage(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if b.opt.double_battle && is_stellar(b, c.attacker) {
        return HR::cont(apply_fixed_modifier(v as i64, 3072) as i32);
    }
    HR::cont(v)
}

/// `テラバースト_modify_move_category` (`:1889`, ON_MODIFY_MOVE_CATEGORY)。
pub fn テラバースト_modify_move_category(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: MoveCategory,
) -> HR<MoveCategory> {
    let mon = c.attacker;
    if b.mon(mon).is_terastallized {
        let phys = ranked_stat(b, mon, Stat::Atk) > ranked_stat(b, mon, Stat::Spa);
        return HR::cont(if phys {
            MoveCategory::Physical
        } else {
            MoveCategory::Special
        });
    }
    HR::cont(v)
}

/// `テラバースト_modify_move_type` (`:1899`, ON_MODIFY_MOVE_TYPE)。
pub fn テラバースト_modify_move_type(b: &mut Battle, c: &mut AttackCtx, v: Type) -> HR<Type> {
    let m = b.mon(c.attacker);
    if m.is_terastallized {
        return HR::cont(m.active_tera_type().expect("テラバースト: tera type"));
    }
    HR::cont(v)
}

/// `テラバースト_stellar_power` (`:1907`, ON_MODIFY_BASE_POWER)。
pub fn テラバースト_stellar_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if is_stellar(b, c.attacker) {
        return HR::cont(Some(100));
    }
    HR::cont(v)
}

/// `テラバースト_stellar_stat_drop` (`:1920`, ON_HIT)。
pub fn テラバースト_stellar_stat_drop(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let mon = c.attacker;
    if is_stellar(b, mon) {
        b.modify_stats(
            mon,
            &[(Stat::Atk, -1), (Stat::Spa, -1)],
            Some(mon),
            StatReason::None,
        );
    }
    HR::cont(v)
}

/// `であいがしら_check_first_turn` (`:1928`, ON_TRY_MOVE_1)。
pub fn であいがしら_check_first_turn(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if b.mon(c.attacker).mem_switch.acted {
        return fail_move(b, c, LogCode::MoveFailed, "であいがしら");
    }
    HR::cont(v)
}

/// `でんこうそうげき_fail_if_no_electric_type` (`:1962`, ON_TRY_ACTION)。
pub fn でんこうそうげき_fail_if_no_electric_type(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    if !b.has_type(c.attacker, Type::Electric) {
        return fail_move(
            b,
            c,
            LogCode::MoveFailed,
            "でんこうそうげき_でんきタイプなし",
        );
    }
    HR::cont(v)
}

/// `でんこうそうげき_remove_electric_type` (`:1973`, ON_DAMAGE_HIT)。
pub fn でんこうそうげき_remove_electric_type(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let rt = &mut b.mon_mut(c.attacker).mem_switch.removed_types;
    if !rt.contains(&Type::Electric) {
        rt.push(Type::Electric);
    }
    HR::cont(v)
}

/// `とっておき_check_used_all_moves` (`:1992`, ON_TRY_MOVE_1)。
pub fn とっておき_check_used_all_moves(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    if !b.can_use_last_resort(c.attacker) {
        return fail_move(b, c, LogCode::MoveFailed, "とっておき");
    }
    HR::cont(v)
}

/// `とどめばり_boost_attacker_atk` (`:2009`, ON_MOVE_KO): こうげき+3。
pub fn とどめばり_boost_attacker_atk(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let att = c.attacker;
    b.modify_stats(att, &[(Stat::Atk, 3)], Some(att), StatReason::None);
    HR::cont(v)
}

/// `とびげり_crash` (`:2022`, ON_MISS)。
pub fn とびげり_crash(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    crash_damage(b, c, HpReason::FixedRecoil);
    HR::cont(v)
}

/// `とびひざげり_crash` (`:2040`, ON_MISS)。
pub fn とびひざげり_crash(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    crash_damage(b, c, HpReason::FixedRecoil);
    HR::cont(v)
}

/// `ともえなげ_force_switch` (`:2075`, ON_DAMAGE_HIT)。
pub fn ともえなげ_force_switch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    force_switch_random(b, c, v)
}

/// `トライアタック_apply_ailment_to_defender` (`:2080`, ON_DAMAGE_HIT): [R] 常に random() 1 回で まひ/やけど/こおり。
pub fn トライアタック_apply_ailment_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let base = b.resolve_secondary_chance(c, 0.2, AtkRole::Defender);
    let r = b.rng().random();
    let ailment = if r < base / 3.0 {
        Ailment::Paralysis
    } else if r < base * 2.0 / 3.0 {
        Ailment::Burn
    } else if r < base {
        Ailment::Freeze
    } else {
        return HR::cont(v);
    };
    let opts = AilmentOpts {
        source: Some(c.attacker),
        ..Default::default()
    };
    let def = c.defender.expect("トライアタック: defender");
    HR::cont(PyVal::Bool(b.apply_ailment(def, ailment, opts)))
}

/// `どくばりセンボン_double_power_when_poisoned` (`:2120`, ON_CALC_POWER_MODIFIER)。
pub fn どくばりセンボン_double_power_when_poisoned(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    let def = c.defender.expect("どくばりセンボン: defender");
    if matches!(b.mon(def).ailment.name(), Ailment::Poison | Ailment::Toxic) {
        return HR::cont(apply_fixed_modifier(v as i64, 8192) as i32);
    }
    HR::cont(v)
}

/// `ドラゴンエナジー_calc_power` (`:2127`, ON_MODIFY_BASE_POWER)。
pub fn ドラゴンエナジー_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    _v: Option<i32>,
) -> HR<Option<i32>> {
    let m = b.mon(c.attacker);
    HR::cont(Some((150 * m.hp as i32 / m.max_hp() as i32).max(1)))
}

/// `ドラゴンテール_force_switch` (`:2137`, ON_DAMAGE_HIT)。
pub fn ドラゴンテール_force_switch(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    force_switch_random(b, c, v)
}

/// `どろぼう_steal_item` (`:2166`, ON_DAMAGE_HIT)。
pub fn どろぼう_steal_item(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    b.take_item(c.defender.expect("どろぼう: defender"), false);
    HR::cont(v)
}

// ---------------------------------------------------------------------------
// 単純ラッパ (modify_*_stats / apply_* / _recoil / _drain_hp)
// ---------------------------------------------------------------------------

/// `たきのぼり_apply_flinch` (`handlers/move_attack.py:1741`, ON_DAMAGE_HIT)
pub fn たきのぼり_apply_flinch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.2)
}

/// `だいちのちから_lower_defender_spd` (`handlers/move_attack.py:1756`, ON_DAMAGE_HIT)
pub fn だいちのちから_lower_defender_spd(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spd, -1)], 0.1)
}

/// `だいもんじ_apply_burn_to_defender` (`handlers/move_attack.py:1793`, ON_DAMAGE_HIT)
pub fn だいもんじ_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.1)
}

/// `だくりゅう_lower_defender_accuracy` (`handlers/move_attack.py:1801`, ON_DAMAGE_HIT)
pub fn だくりゅう_lower_defender_accuracy(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Accuracy, -1)], 0.3)
}

/// `ダストシュート_apply_poison_to_defender` (`handlers/move_attack.py:1805`, ON_DAMAGE_HIT)
pub fn ダストシュート_apply_poison_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Poison, None, 0.3)
}

/// `チャージビーム_boost_attacker_spa` (`handlers/move_attack.py:1818`, ON_HIT)
pub fn チャージビーム_boost_attacker_spa(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spa, 1)], 0.7)
}

/// `つららおとし_apply_flinch` (`handlers/move_attack.py:1847`, ON_DAMAGE_HIT)
pub fn つららおとし_apply_flinch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.3)
}

/// `デカハンマー_apply_reuse_block` (`handlers/move_attack.py:1942`, ON_TRY_MOVE_1): PP 消費確定後に
/// デカハンマー (count=2) を自分に付与。値は付与結果 (付与失敗なら技も失敗。jpoke どおり)。
pub fn デカハンマー_apply_reuse_block(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    let init = VolatileInit {
        count: Some(2),
        ..Default::default()
    };
    let r = apply_volatile_to_attacker(b, c, PyVal::Bool(v), Volatile::GigatonHammer, init, 1.0);
    HR {
        value: r.value.truthy(),
        stop: r.stop,
    }
}

/// `でんじほう_apply_paralysis_to_defender` (`handlers/move_attack.py:1984`, ON_DAMAGE_HIT)
pub fn でんじほう_apply_paralysis_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 1.0)
}

/// `とびかかる_lower_defender_atk` (`handlers/move_attack.py:2018`, ON_DAMAGE_HIT)
pub fn とびかかる_lower_defender_atk(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Atk, -1)], 1.0)
}

/// `とびつく_lower_defender_spe` (`handlers/move_attack.py:2032`, ON_DAMAGE_HIT)
pub fn とびつく_lower_defender_spe(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spe, -1)], 1.0)
}

/// `とびはねる_apply_paralysis_to_defender` (`handlers/move_attack.py:2036`, ON_DAMAGE_HIT)
pub fn とびはねる_apply_paralysis_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 0.3)
}

/// `トロピカルキック_lower_defender_atk` (`handlers/move_attack.py:2100`, ON_DAMAGE_HIT)
pub fn トロピカルキック_lower_defender_atk(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Atk, -1)], 1.0)
}

/// `どくづき_apply_poison_to_defender` (`handlers/move_attack.py:2104`, ON_DAMAGE_HIT)
pub fn どくづき_apply_poison_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Poison, None, 0.3)
}

/// `どくどくのキバ_apply_toxic_to_defender` (`handlers/move_attack.py:2108`, ON_DAMAGE_HIT)
pub fn どくどくのキバ_apply_toxic_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Toxic, None, 0.5)
}

/// `どくばりセンボン_apply_poison_to_defender` (`handlers/move_attack.py:2116`, ON_DAMAGE_HIT)
pub fn どくばりセンボン_apply_poison_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Poison, None, 0.5)
}

/// `ドラゴンダイブ_apply_flinch` (`handlers/move_attack.py:2133`, ON_DAMAGE_HIT)
pub fn ドラゴンダイブ_apply_flinch(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.2)
}

/// `ドラムアタック_lower_defender_spe` (`handlers/move_attack.py:2142`, ON_DAMAGE_HIT)
pub fn ドラムアタック_lower_defender_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Spe, -1)], 1.0)
}

/// `ドレインキッス_drain` (`handlers/move_attack.py:2146`, ON_HIT): ドレインキッスの回復量を計算する。
pub fn ドレインキッス_drain(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = pyval_i32(&v);
    _drain_hp(b, c, d, 0.75);
    HR::cont(v)
}

/// `ドレインパンチ_drain` (`handlers/move_attack.py:2152`, ON_HIT): ドレインパンチの回復量を計算する。
pub fn ドレインパンチ_drain(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = pyval_i32(&v);
    _drain_hp(b, c, d, 0.5);
    HR::cont(v)
}

/// `どろかけ_lower_defender_accuracy` (`handlers/move_attack.py:2158`, ON_DAMAGE_HIT)
pub fn どろかけ_lower_defender_accuracy(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Accuracy, -1)], 1.0)
}

/// `たつまき_apply_flinch` (`handlers/move_attack.py:1752`, ON_DAMAGE_HIT)
pub fn たつまき_apply_flinch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 0.2)
}

/// `ダイヤストーム_sharply_boost_attacker_def` (`handlers/move_attack.py:1797`, ON_HIT)
pub fn ダイヤストーム_sharply_boost_attacker_def(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Def, 2)], 0.5)
}

/// `デスウイング_drain` (`handlers/move_attack.py:1952`, ON_HIT): デスウイングの回復量を計算する。
pub fn デスウイング_drain(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = pyval_i32(&v);
    _drain_hp(b, c, d, 0.75);
    HR::cont(v)
}

/// `でんきショック_apply_paralysis_to_defender` (`handlers/move_attack.py:1958`, ON_DAMAGE_HIT)
pub fn でんきショック_apply_paralysis_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 0.1)
}

/// `とっしん_recoil` (`handlers/move_attack.py:1988`, ON_HIT)
pub fn とっしん_recoil(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let d = pyval_i32(&v);
    _recoil(b, c, d, 0.25);
    HR::cont(v)
}

/// `どくばり_apply_poison_to_defender` (`handlers/move_attack.py:2112`, ON_DAMAGE_HIT)
pub fn どくばり_apply_poison_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Poison, None, 0.3)
}

/// `どろばくだん_lower_defender_accuracy` (`handlers/move_attack.py:2162`, ON_DAMAGE_HIT)
pub fn どろばくだん_lower_defender_accuracy(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Accuracy, -1)], 0.3)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;

    #[test]
    fn hex_doubles_on_ailment() {
        let mut b = battle1(Species::Gengar, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::Hex);
        assert_eq!(
            たたりめ_double_power_when_ailment(&mut b, &mut c, Some(65)).value,
            Some(65)
        );
        b.mon_mut(c.defender.unwrap()).ailment =
            crate::state::AilmentState::new(Ailment::Paralysis, None);
        assert_eq!(
            たたりめ_double_power_when_ailment(&mut b, &mut c, Some(65)).value,
            Some(130)
        );
    }

    #[test]
    fn terrain_pulse_type_and_power() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::TerrainPulse);
        b.set_terrain(Terrain::PsychicTerrain, 5);
        assert_eq!(
            だいちのはどう_modify_move_type(&mut b, &mut c, Type::Normal).value,
            Type::Psychic
        );
        assert_eq!(
            だいちのはどう_power_modifier(&mut b, &mut c, Some(50)).value,
            Some(100)
        );
    }

    #[test]
    fn tera_blast_after_terastal() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::TeraBlast);
        assert_eq!(
            テラバースト_modify_move_type(&mut b, &mut c, Type::Normal).value,
            Type::Normal
        );
        b.mon_mut(c.attacker).terastallize();
        let tt = b.mon(c.attacker).tera_type;
        assert_eq!(
            テラバースト_modify_move_type(&mut b, &mut c, Type::Normal).value,
            tt
        );
        let cat = テラバースト_modify_move_category(&mut b, &mut c, MoveCategory::Special).value;
        assert_eq!(cat, MoveCategory::Physical); // カビゴンは A > C
    }

    #[test]
    fn first_impression_only_first_action() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::FirstImpression);
        assert_eq!(
            であいがしら_check_first_turn(&mut b, &mut c, true),
            HR::cont(true)
        );
        b.mon_mut(c.attacker).mem_switch.acted = true;
        assert_eq!(
            であいがしら_check_first_turn(&mut b, &mut c, true),
            HR::stop(false)
        );
    }

    #[test]
    fn double_shock_removes_electric() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::DoubleShock);
        assert_eq!(
            でんこうそうげき_fail_if_no_electric_type(&mut b, &mut c, true),
            HR::cont(true)
        );
        でんこうそうげき_remove_electric_type(&mut b, &mut c, PyVal::Int(5));
        assert!(!b.has_type(c.attacker, Type::Electric));
        assert_eq!(
            でんこうそうげき_fail_if_no_electric_type(&mut b, &mut c, true),
            HR::stop(false)
        );
    }

    #[test]
    fn tri_attack_always_draws_one_random() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::TriAttack);
        let mut rb = b.clone();
        let r = rb.rng().random();
        let out = トライアタック_apply_ailment_to_defender(&mut b, &mut c, PyVal::Int(5));
        let expect = if r < 0.2 / 3.0 {
            Ailment::Paralysis
        } else if r < 0.2 * 2.0 / 3.0 {
            Ailment::Burn
        } else if r < 0.2 {
            Ailment::Freeze
        } else {
            Ailment::None
        };
        assert_eq!(b.mon(c.defender.unwrap()).ailment.id, expect);
        if expect == Ailment::None {
            assert_eq!(out.value, PyVal::Int(5));
        }
        assert_eq!(b.rng().random(), rb.rng().random());
    }

    #[test]
    fn dragon_tail_switches_foe_randomly() {
        let mut b = battle3(
            &[Species::Snorlax],
            &[Species::Magikarp, Species::Pikachu, Species::Eevee],
        );
        let mut c = attack_ctx(&b, 0, Move::DragonTail);
        let mut rb = b.clone();
        let i = rb.rng().choice_index(2);
        ドラゴンテール_force_switch(&mut b, &mut c, PyVal::Int(5));
        assert_eq!(b.state(1).active, Some([1u8, 2][i]));
    }

    #[test]
    fn fell_stinger_boosts_on_ko() {
        let mut b = battle1(Species::Snorlax, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::FellStinger);
        とどめばり_boost_attacker_atk(&mut b, &mut c, PyVal::Int(5));
        assert_eq!(b.mon(c.attacker).boosts[Stat::Atk.idx()], 3);
    }

    #[test]
    fn thief_steals_when_empty_handed() {
        let mut p1 = mon(Species::Magikarp, Move::Splash);
        p1.item = Item::Leftovers;
        let mut b = battle_with(mon(Species::Snorlax, Move::Thief), p1);
        let mut c = attack_ctx(&b, 0, Move::Thief);
        どろぼう_steal_item(&mut b, &mut c, PyVal::Int(5));
        assert_eq!(b.mon(c.attacker).item.id, Item::Leftovers);
        assert_eq!(b.mon(c.defender.unwrap()).item.id, Item::None);
    }
}
