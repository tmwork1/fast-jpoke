//! `handlers/move_attack.py`: 先頭が「na」行の関数。

#[allow(unused_imports)]
use super::common::{_drain_hp, _is_sheer_force_blocked, _recoil};
#[allow(unused_imports)]
use crate::handlers::prelude::*;
use arrayvec::ArrayVec;
use fj_data::Nature;

/// `ナイトバースト_lower_defender_accuracy` (`handlers/move_attack.py:2172`, ON_DAMAGE_HIT): 0.4 で defender の accuracy-1。
pub fn ナイトバースト_lower_defender_accuracy(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_defender_stats(b, c, v, &[(Stat::Accuracy, -1)], 0.4)
}

/// `ニトロチャージ_boost_attacker_spe` (`handlers/move_attack.py:2512`, ON_HIT): 1.0 で attacker の spe+1。
pub fn ニトロチャージ_boost_attacker_spe(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    modify_attacker_stats(b, c, v, &[(Stat::Spe, 1)], 1.0)
}

/// `ねこだまし_apply_flinch` (`handlers/move_attack.py:2516`, ON_DAMAGE_HIT): 1.0 で defender に ひるみ。
pub fn ねこだまし_apply_flinch(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    apply_volatile_to_defender(b, c, v, Volatile::Flinch, VolatileInit::default(), 1.0)
}

/// `ねっさのだいち_apply_burn_to_defender` (`handlers/move_attack.py:2548`, ON_DAMAGE_HIT): 0.3 で やけど。
pub fn ねっさのだいち_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.3)
}

/// `ねっさのだいち_thaw_attacker` (`handlers/move_attack.py:2552`, ON_TRY_ACTION): こおりなら解凍。
pub fn ねっさのだいち_thaw_attacker(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    super::na::ma2_thaw(b, c, v)
}

/// `ねっとう_apply_burn_to_defender` (`handlers/move_attack.py:2566`, ON_DAMAGE_HIT): 0.3 で やけど。
pub fn ねっとう_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.3)
}

/// `ねっとう_thaw_attacker` (`handlers/move_attack.py:2570`, ON_TRY_ACTION): こおりなら解凍。
pub fn ねっとう_thaw_attacker(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    super::na::ma2_thaw(b, c, v)
}

/// `ねっぷう_apply_burn_to_defender` (`handlers/move_attack.py:2584`, ON_DAMAGE_HIT): 0.1 で やけど。
pub fn ねっぷう_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.1)
}

/// `のしかかり_apply_paralysis_to_defender` (`handlers/move_attack.py:2593`, ON_DAMAGE_HIT): 0.3 で まひ。
pub fn のしかかり_apply_paralysis_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Paralysis, None, 0.3)
}

/// `ねっさのあらし_apply_burn_to_defender` (`handlers/move_attack.py:2544`, ON_DAMAGE_HIT): 0.2 で やけど。
pub fn ねっさのあらし_apply_burn_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_ailment_to_defender(b, c, v, Ailment::Burn, None, 0.2)
}

/// `ねんりき_apply_confusion_to_defender` (`handlers/move_attack.py:2588`, ON_DAMAGE_HIT): 0.1 でこんらん。
pub fn ねんりき_apply_confusion_to_defender(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    apply_confusion_to_defender(b, c, v, 0.1)
}

// ---------------------------------------------------------------------------
// H-ma2 内の共通ヘルパ (共通化候補: move_attack/common.rs)
// ---------------------------------------------------------------------------

/// ON_HIT の値 (実ダメージ) を int として読む。`value or ctx.substitute_damage` の `value` 部。
pub(super) fn ma2_damage_of(v: &PyVal) -> i32 {
    if v.truthy() {
        v.as_int().expect("ON_HIT の値が int/bool でない") as i32
    } else {
        0
    }
}

/// `_recoil(battle, ctx, value, ratio)` (`handlers/move_attack.py:964`) の PyVal 版。値は素通し。
pub(super) fn ma2_recoil(b: &mut Battle, c: &mut AttackCtx, v: PyVal, ratio: f64) -> HR<PyVal> {
    _recoil(b, c, ma2_damage_of(&v), ratio);
    HR::cont(v)
}

/// `_drain_hp(battle, ctx, value, heal_ratio)` + `HandlerReturn(value=value)` の PyVal 版。
pub(super) fn ma2_drain(b: &mut Battle, c: &mut AttackCtx, v: PyVal, ratio: f64) -> HR<PyVal> {
    _drain_hp(b, c, ma2_damage_of(&v), ratio);
    HR::cont(v)
}

/// `<技>_thaw_attacker` (ON_TRY_ACTION, self_thaw 技共通): こおりなら解凍。
pub(super) fn ma2_thaw(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let mon = c.attacker;
    if b.mon(mon).ailment.name() == Ailment::Freeze {
        b.remove_ailment(mon);
    }
    HR::cont(v)
}

// ---------------------------------------------------------------------------
// なげつける
// ---------------------------------------------------------------------------

/// `_NAGETSUKERU_BERRY_EFFECT_ITEMS` (`handlers/move_attack.py:2178`)。
const _NAGETSUKERU_BERRY_EFFECT_ITEMS: [Item; 25] = [
    Item::LumBerry,
    Item::CheriBerry,
    Item::ChestoBerry,
    Item::PechaBerry,
    Item::RawstBerry,
    Item::AspearBerry,
    Item::PersimBerry,
    Item::LeppaBerry,
    Item::OranBerry,
    Item::SitrusBerry,
    Item::FigyBerry,
    Item::WikiBerry,
    Item::MagoBerry,
    Item::AguavBerry,
    Item::IapapaBerry,
    Item::LiechiBerry,
    Item::GanlonBerry,
    Item::KeeBerry,
    Item::SalacBerry,
    Item::PetayaBerry,
    Item::ApicotBerry,
    Item::MarangaBerry,
    Item::LansatBerry,
    Item::StarfBerry,
    Item::MicleBerry,
];

/// `is_ripen` (`handlers/item.py:202`)。
fn ma2_is_ripen(b: &Battle, mon: MonRef) -> bool {
    b.mon(mon).ability.name() == Ability::Ripen
}

/// `berry_heal_amount(mon, r=..)` / `(mon, v=..)` (`handlers/item.py:206`)。
fn ma2_berry_heal_amount(b: &Battle, mon: MonRef, r: Option<f64>, v: i32) -> i32 {
    let mut amount = match r {
        Some(r) => ((b.mon(mon).max_hp() as f64 * r) as i32).max(1),
        None => v,
    };
    if ma2_is_ripen(b, mon) {
        amount *= 2;
    }
    amount
}

/// `himeri_select_move_to_restore` (`handlers/item.py:1655`): スロット添字。
fn ma2_himeri_select_move(b: &Battle, mon: MonRef) -> Option<usize> {
    let m = b.mon(mon);
    if let Some(i) = m.pp_consumed_move.and_then(|mv| m.find_move(mv)) {
        if m.moves[i as usize].pp == 0 {
            return Some(i as usize);
        }
    }
    m.moves.iter().position(|s| s.pp == 0)
}

/// フィラ/ウイ/マゴ/バンジ/イアのみ: HP 1/3 回復 + 苦手な性格ならこんらん。
fn ma2_fling_confuse_berry(b: &mut Battle, c: &AttackCtx, natures: [Nature; 4]) -> bool {
    let def = c.defender.unwrap();
    let mut healed = 0;
    let mut confused = false;
    if !b.mon(def).fainted() {
        let amt = ma2_berry_heal_amount(b, def, Some(1.0 / 3.0), 0);
        healed = b.modify_hp(def, HpDelta::Value(amt), None, HpReason::None);
        if natures.contains(&b.mon(def).nature) {
            confused = b.apply_confusion(Some(def), Some(c.attacker));
        }
    }
    healed != 0 || confused
}

/// 能力ランク +1 (じゅくせい +2) のきのみ。
fn ma2_fling_stat_berry(b: &mut Battle, c: &AttackCtx, stat: Stat) -> bool {
    let def = c.defender.unwrap();
    if b.mon(def).fainted() {
        return false;
    }
    let n = if ma2_is_ripen(b, def) { 2 } else { 1 };
    !b.modify_stats(def, &[(stat, n)], Some(c.attacker), StatReason::None)
        .is_empty()
}

/// 指定の状態異常なら治す。
fn ma2_fling_cure_berry(b: &mut Battle, c: &AttackCtx, ailments: &[Ailment]) -> bool {
    let def = c.defender.unwrap();
    if ailments.contains(&b.mon(def).ailment.name()) {
        return b.remove_ailment(def);
    }
    false
}

/// `なげつける_apply_item_effect` (`handlers/move_attack.py:2187`, ON_HIT): 投げたアイテムの追加効果。
pub fn なげつける_apply_item_effect(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    if b.resolve_secondary_chance(c, 1.0, AtkRole::Defender) < 1.0 {
        return HR::cont(v);
    }
    let att = c.attacker;
    let def = c.defender.expect("なげつける: defender が無い");
    let item_name = b.mon(att).item.id;
    let src = Some(att);
    let mut effect_applied = false;
    match item_name {
        Item::LightBall => {
            b.apply_ailment(def, Ailment::Paralysis, ma2_ailment_opts(src));
        }
        Item::FlameOrb => {
            b.apply_ailment(def, Ailment::Burn, ma2_ailment_opts(src));
        }
        Item::PoisonBarb => {
            b.apply_ailment(def, Ailment::Poison, ma2_ailment_opts(src));
        }
        Item::ToxicOrb => {
            b.apply_ailment(def, Ailment::Toxic, ma2_ailment_opts(src));
        }
        Item::KingsRock | Item::RazorFang => {
            let init = VolatileInit {
                source: src,
                ..Default::default()
            };
            b.apply_volatile(def, Volatile::Flinch, init);
        }
        Item::WhiteHerb => {
            let mut changed = StatDelta::new();
            for s in Stat::ALL {
                let x = b.mon(def).boosts[s as usize];
                if x < 0 {
                    changed.push((s, -x));
                }
            }
            if !changed.is_empty() {
                for (s, _) in changed.iter() {
                    b.mon_mut(def).boosts[*s as usize] = 0;
                }
                let p = Payload::StatChange {
                    stats: changed,
                    source: None,
                    reason: ReasonStr::Static("しろいハーブ"),
                };
                b.log(LogSrc::Mon(def), LogCode::StatChanged, p);
            }
        }
        Item::MentalHerb => {
            for vol in [
                Volatile::Attract,
                Volatile::Encore,
                Volatile::Torment,
                Volatile::Disable,
                Volatile::Taunt,
                Volatile::HealBlock,
            ] {
                b.remove_volatile(def, vol, ReasonStr::Empty);
            }
        }
        Item::LumBerry => {
            let cured_ailment = b.remove_ailment(def);
            let cured_confusion = b.remove_volatile(def, Volatile::Confusion, ReasonStr::Empty);
            effect_applied = cured_ailment || cured_confusion;
        }
        Item::CheriBerry => effect_applied = ma2_fling_cure_berry(b, c, &[Ailment::Paralysis]),
        Item::ChestoBerry => effect_applied = ma2_fling_cure_berry(b, c, &[Ailment::Sleep]),
        Item::PechaBerry => {
            effect_applied = ma2_fling_cure_berry(b, c, &[Ailment::Poison, Ailment::Toxic])
        }
        Item::RawstBerry => effect_applied = ma2_fling_cure_berry(b, c, &[Ailment::Burn]),
        Item::AspearBerry => effect_applied = ma2_fling_cure_berry(b, c, &[Ailment::Freeze]),
        Item::PersimBerry => {
            effect_applied = b.remove_volatile(def, Volatile::Confusion, ReasonStr::Empty)
        }
        Item::LeppaBerry => {
            if let Some(i) = ma2_himeri_select_move(b, def) {
                let cap = if ma2_is_ripen(b, def) { 20 } else { 10 };
                let slot = &mut b.mon_mut(def).moves[i];
                slot.pp = (cap as u32).min(slot.id.data().pp) as u8;
                effect_applied = true;
            }
        }
        Item::OranBerry => {
            if !b.mon(def).fainted() {
                let amt = ma2_berry_heal_amount(b, def, None, 10);
                effect_applied = b.modify_hp(def, HpDelta::Value(amt), None, HpReason::None) != 0;
            }
        }
        Item::SitrusBerry => {
            if !b.mon(def).fainted() {
                let amt = ma2_berry_heal_amount(b, def, Some(1.0 / 4.0), 0);
                effect_applied = b.modify_hp(def, HpDelta::Value(amt), None, HpReason::None) != 0;
            }
        }
        Item::FigyBerry => {
            let n = [Nature::Bold, Nature::Modest, Nature::Calm, Nature::Timid];
            effect_applied = ma2_fling_confuse_berry(b, c, n);
        }
        Item::WikiBerry => {
            let n = [
                Nature::Adamant,
                Nature::Impish,
                Nature::Jolly,
                Nature::Careful,
            ];
            effect_applied = ma2_fling_confuse_berry(b, c, n);
        }
        Item::MagoBerry => {
            let n = [Nature::Brave, Nature::Relaxed, Nature::Quiet, Nature::Sassy];
            effect_applied = ma2_fling_confuse_berry(b, c, n);
        }
        Item::AguavBerry => {
            let n = [Nature::Naughty, Nature::Lax, Nature::Rash, Nature::Naive];
            effect_applied = ma2_fling_confuse_berry(b, c, n);
        }
        Item::IapapaBerry => {
            let n = [Nature::Lonely, Nature::Mild, Nature::Gentle, Nature::Hasty];
            effect_applied = ma2_fling_confuse_berry(b, c, n);
        }
        Item::LiechiBerry => effect_applied = ma2_fling_stat_berry(b, c, Stat::Atk),
        Item::GanlonBerry | Item::KeeBerry => {
            effect_applied = ma2_fling_stat_berry(b, c, Stat::Def)
        }
        Item::SalacBerry => effect_applied = ma2_fling_stat_berry(b, c, Stat::Spe),
        Item::PetayaBerry => effect_applied = ma2_fling_stat_berry(b, c, Stat::Spa),
        Item::ApicotBerry | Item::MarangaBerry => {
            effect_applied = ma2_fling_stat_berry(b, c, Stat::Spd)
        }
        Item::LansatBerry => {
            let init = VolatileInit {
                count: Some(2),
                source: src,
                ..Default::default()
            };
            effect_applied = b.apply_volatile(def, Volatile::CritUp, init);
        }
        Item::StarfBerry => {
            if !b.mon(def).fainted() {
                let cands: ArrayVec<Stat, 5> =
                    [Stat::Atk, Stat::Def, Stat::Spa, Stat::Spd, Stat::Spe]
                        .into_iter()
                        .filter(|s| b.mon(def).boosts[*s as usize] < 6)
                        .collect();
                if !cands.is_empty() {
                    let stat = cands[b.rng().choice_index(cands.len())];
                    let boost = if ma2_is_ripen(b, def) { 4 } else { 2 };
                    effect_applied = !b
                        .modify_stats(def, &[(stat, boost)], src, StatReason::None)
                        .is_empty();
                }
            }
        }
        Item::MicleBerry => {
            let init = VolatileInit {
                source: src,
                ..Default::default()
            };
            effect_applied = b.apply_volatile(def, Volatile::AccuracyUp, init);
        }
        _ => {}
    }
    if effect_applied && _NAGETSUKERU_BERRY_EFFECT_ITEMS.contains(&item_name) {
        let mut ctx = EventCtx {
            source: Some(def),
            item_name,
            ..Default::default()
        };
        b.emit::<ev::OnBerryConsumed>(&mut ctx, ());
    }
    HR::cont(v)
}

fn ma2_ailment_opts(source: Option<MonRef>) -> AilmentOpts {
    AilmentOpts {
        source,
        ..Default::default()
    }
}

/// `_なげつける_is_item_throwable` (`handlers/move_attack.py:2393`)。
fn ma2_is_item_throwable(b: &Battle, att: MonRef) -> bool {
    let m = b.mon(att);
    if !m.has_item(None, true) {
        return false;
    }
    let id = m.item.id;
    let d = id.data();
    let name = m.name().name();
    !(d.fling_power == 0
        || d.no_fling
        || (id == Item::GriseousOrb && name.starts_with("ギラティナ"))
        || (id == Item::BoosterEnergy
            && matches!(
                m.ability.name(),
                Ability::Protosynthesis | Ability::QuarkDrive
            ))
        || (matches!(
            id,
            Item::CornerstoneMask | Item::WellspringMask | Item::HearthflameMask
        ) && name.starts_with("オーガポン")))
}

/// `なげつける_calc_power` (`handlers/move_attack.py:2426`, ON_MODIFY_BASE_POWER): fling_power を威力に。
pub fn なげつける_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    _v: Option<i32>,
) -> HR<Option<i32>> {
    let att = c.attacker;
    if !b.mon(att).has_item(None, true) || !ma2_is_item_throwable(b, att) {
        return HR::cont(Some(0));
    }
    HR::cont(Some(b.mon(att).item.id.data().fling_power as i32))
}

/// `なげつける_check_item` (`handlers/move_attack.py:2440`, ON_TRY_MOVE_1)。
pub fn なげつける_check_item(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    let att = c.attacker;
    if !b.mon(att).has_item(None, true) {
        return ma2_fail(b, c, "なげつける_アイテムなし");
    }
    if !ma2_is_item_throwable(b, att) {
        return ma2_fail(b, c, "なげつける_対象外アイテム");
    }
    HR::cont(v)
}

/// `なげつける_consume_item` 本体 (`handlers/move_attack.py:2468`)。
fn ma2_fling_consume(b: &mut Battle, c: &AttackCtx) {
    let att = c.attacker;
    if !ma2_is_item_throwable(b, att) {
        return;
    }
    if b.mon(att).item.is_berry() {
        let mut ctx = EventCtx {
            source: Some(att),
            item_name: b.mon(att).item.id,
            is_self_fling: true,
            ..Default::default()
        };
        b.emit::<ev::OnBerryConsumed>(&mut ctx, ());
    }
    b.remove_item(att, Some(att), true);
}

/// `なげつける_consume_item` (ON_HIT)。
pub fn なげつける_consume_item__ON_HIT(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    ma2_fling_consume(b, c);
    HR::cont(v)
}

/// `なげつける_consume_item` (ON_MOVE_END)。
pub fn なげつける_consume_item__ON_MOVE_END(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: (),
) -> HR<()> {
    ma2_fling_consume(b, c);
    HR::cont(v)
}

/// MOVE_FAILED ログ (`FailureLogPayload(move=ctx.move.name, display_reason=reason)`) + `HR::stop(false)`。
pub(super) fn ma2_fail(b: &mut Battle, c: &AttackCtx, reason: &'static str) -> HR<bool> {
    let p = Payload::Failure {
        mv: Some(c.mv.id),
        reason: ReasonStr::Static(reason),
    };
    b.log(LogSrc::Mon(c.attacker), LogCode::MoveFailed, p);
    HR::stop(false)
}

/// `にぎりつぶす_calc_power` (`handlers/move_attack.py:2502`, ON_MODIFY_BASE_POWER)。
pub fn にぎりつぶす_calc_power(
    b: &mut Battle,
    c: &mut AttackCtx,
    _v: Option<i32>,
) -> HR<Option<i32>> {
    let d = b.mon(c.defender.unwrap());
    let p = round_half_down(120.0 * d.hp as f64 / d.max_hp() as f64).max(1);
    HR::cont(Some(p as i32))
}

/// `ねこだまし_check_first_turn` (`handlers/move_attack.py:2520`, ON_TRY_MOVE_1)。
pub fn ねこだまし_check_first_turn(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if b.mon(c.attacker).mem_switch.acted {
        return ma2_fail(b, c, "ねこだまし");
    }
    HR::cont(v)
}

/// `ねっさのあらし_accuracy` (`handlers/move_attack.py:2534`, ON_MODIFY_ACCURACY): あめなら必中。
pub fn ねっさのあらし_accuracy(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if ma2_rainy(b.weather_for(c.defender.unwrap())) {
        return HR::cont(None);
    }
    HR::cont(v)
}

/// `Weather.rainy` (`model/field.py:63`)。
pub(super) fn ma2_rainy(w: Weather) -> bool {
    matches!(w, Weather::Rain | Weather::PrimordialSea)
}

/// `Weather.sunny` (`model/field.py:58`)。
pub(super) fn ma2_sunny(w: Weather) -> bool {
    matches!(w, Weather::Sun | Weather::DesolateLand)
}

/// テスト用: 席 `seat` の場のポケモンがスロット 0 の技を使う (jpoke `testing.run_move`)。
#[cfg(test)]
pub(super) fn ma2_run(b: &mut Battle, seat: u8) {
    let att = b.active(seat).unwrap();
    let mv = ActiveMove::from_slot(att, 0, &b.mon(att).moves[0]);
    b.run_move(att, mv);
}

#[cfg(test)]
mod tests {
    use super::ma2_run;
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    fn with_item(sp: Species, mv: Move, item: Item) -> crate::state::PokemonBuild {
        let mut p = mon(sp, mv);
        p.item = item;
        p
    }

    #[test]
    fn night_daze_lowers_accuracy() {
        let mut b = battle_with(
            mon(Species::Zoroark, Move::NightDaze),
            mon(Species::Snorlax, Move::Tackle),
        );
        b.test.accuracy = Some(100);
        b.test.secondary_chance = Some(1.0);
        ma2_run(&mut b, 0);
        assert_eq!(b.mon(foe_of(&b, 0)).boosts[Stat::Accuracy as usize], -1);
    }

    #[test]
    fn fling_fails_without_item() {
        let mut b = battle_with(
            mon(Species::Snorlax, Move::Fling),
            mon(Species::Snorlax, Move::Tackle),
        );
        b.test.accuracy = Some(100);
        let hp = b.mon(foe_of(&b, 0)).hp;
        ma2_run(&mut b, 0);
        assert_eq!(b.mon(foe_of(&b, 0)).hp, hp);
        assert!(log_codes(&b).contains(&LogCode::MoveFailed));
    }

    #[test]
    fn fling_kee_berry_raises_def_and_consumes() {
        let mut b = battle_with(
            with_item(Species::Snorlax, Move::Fling, Item::KeeBerry),
            mon(Species::Snorlax, Move::Tackle),
        );
        b.test.accuracy = Some(100);
        ma2_run(&mut b, 0);
        assert_eq!(b.mon(foe_of(&b, 0)).boosts[Stat::Def as usize], 1);
        assert!(!b.mon(active(&b, 0)).has_item(None, false));
    }

    #[test]
    fn fling_power_and_unthrowable_mask() {
        let mut b = battle_with(
            with_item(Species::Snorlax, Move::Fling, Item::OranBerry),
            mon(Species::Snorlax, Move::Tackle),
        );
        let mut c = attack_ctx(&b, 0, Move::Fling);
        let p = super::なげつける_calc_power(&mut b, &mut c, None).value;
        assert_eq!(p, Some(Item::OranBerry.data().fling_power as i32));
        let att = active(&b, 0);
        b.mon_mut(att).item = crate::state::ItemState::new(Item::None);
        assert_eq!(
            super::なげつける_calc_power(&mut b, &mut c, None).value,
            Some(0)
        );
        assert_eq!(
            super::なげつける_check_item(&mut b, &mut c, true),
            HR::stop(false)
        );
    }

    #[test]
    fn fling_oran_heals_10() {
        let mut b = battle_with(
            with_item(Species::Snorlax, Move::Fling, Item::OranBerry),
            mon(Species::Snorlax, Move::Tackle),
        );
        let def = foe_of(&b, 0);
        b.mon_mut(def).hp = 50;
        let mut c = attack_ctx(&b, 0, Move::Fling);
        super::なげつける_apply_item_effect(&mut b, &mut c, PyVal::Int(0));
        assert_eq!(b.mon(def).hp, 60);
    }

    #[test]
    fn crush_grip_power_by_hp() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::CrushGrip);
        assert_eq!(
            super::にぎりつぶす_calc_power(&mut b, &mut c, None).value,
            Some(120)
        );
        let def = foe_of(&b, 0);
        b.mon_mut(def).hp = 1;
        assert_eq!(
            super::にぎりつぶす_calc_power(&mut b, &mut c, None).value,
            Some(1)
        );
    }

    #[test]
    fn fake_out_fails_after_acting() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let mut c = attack_ctx(&b, 0, Move::FakeOut);
        assert_eq!(
            super::ねこだまし_check_first_turn(&mut b, &mut c, true),
            HR::cont(true)
        );
        b.mon_mut(c.attacker).mem_switch.acted = true;
        assert_eq!(
            super::ねこだまし_check_first_turn(&mut b, &mut c, true),
            HR::stop(false)
        );
    }

    #[test]
    fn scald_thaws_attacker() {
        let mut b = battle1(Species::Snorlax, Species::Snorlax);
        let att = active(&b, 0);
        b.set_ailment(att, Ailment::Freeze, None, None, true);
        let mut c = attack_ctx(&b, 0, Move::Scald);
        super::ねっとう_thaw_attacker(&mut b, &mut c, true);
        assert_eq!(b.mon(att).ailment.id, Ailment::None);
    }
}
