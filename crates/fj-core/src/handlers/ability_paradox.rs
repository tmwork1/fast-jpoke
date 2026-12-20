//! jpoke `handlers/ability_paradox.py` のハンドラ (DESIGN §6)。こだいかっせい / クォークチャージ。

#[allow(unused_imports)]
use crate::handlers::prelude::*;
use crate::state::BoostSource;

use crate::handlers::ability::common::{
    _announce_ability_effect_ended, _announce_ability_triggered,
};

/// `_select_paradox_boost_stat` (`handlers/ability_paradox.py:16`)。同値は A>B>C>D>S の先勝ち。
fn _select_paradox_boost_stat(b: &Battle, mon: MonRef) -> Stat {
    let wonder_room = b.global.slots[GlobalField::WonderRoom as usize].is_active();
    let m = b.mon(mon);
    let value_of = |stat: Stat| -> i64 {
        let raw = match stat {
            Stat::Def if wonder_room => Stat::Spd,
            Stat::Spd if wonder_room => Stat::Def,
            s => s,
        };
        (m.stats[raw.idx()] as f64 * m.rank_modifier(stat)) as i64
    };
    let order = [Stat::Atk, Stat::Def, Stat::Spa, Stat::Spd, Stat::Spe];
    let mut best = order[0];
    let mut best_v = value_of(best);
    for &s in &order[1..] {
        let x = value_of(s);
        if x > best_v {
            best = s;
            best_v = x;
        }
    }
    best
}

/// `_deactivate_paradox_boost` (`:46`)。
fn _deactivate_paradox_boost(b: &mut Battle, mon: MonRef) {
    let m = b.mon_mut(mon);
    m.mem_switch.paradox_boost_stat = None;
    m.mem_switch.paradox_boost_source = BoostSource::None;
}

/// `_announce_paradox_boost_ended` (`:52`): `f"{base_name}の効果が切れた"`。
fn _announce_paradox_boost_ended(b: &mut Battle, mon: MonRef) {
    let msg = match b.mon(mon).ability.id {
        Ability::Protosynthesis => "こだいかっせいの効果が切れた",
        Ability::QuarkDrive => "クォークチャージの効果が切れた",
        // refresh は両特性のときしか解除経路に来ない。
        a => unreachable!("paradox: 想定外の特性 {a:?}"),
    };
    _announce_ability_effect_ended(b, mon, msg);
}

/// `_activate_paradox_boost` (`:62`)。
fn _activate_paradox_boost(b: &mut Battle, mon: MonRef, source: BoostSource) {
    let stat = _select_paradox_boost_stat(b, mon);
    let m = b.mon_mut(mon);
    m.mem_switch.paradox_boost_stat = Some(stat);
    m.mem_switch.paradox_boost_source = source;
    _announce_ability_triggered(b, mon);
    if source == BoostSource::Item && b.mon(mon).has_item(Some(Item::BoosterEnergy), true) {
        b.consume_item(mon, true);
    }
}

/// `refresh_paradox_charge_state` (`:75`, ON_ABILITY_ENABLED / ON_FIELD_CHANGE / ON_SWITCH_IN、道具側からも)。
pub fn refresh_paradox_charge_state(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let Some(mon) = c.source else {
        return HR::cont(v);
    };
    let ability = b.mon(mon).ability.name();
    if !matches!(ability, Ability::Protosynthesis | Ability::QuarkDrive) {
        return HR::cont(v);
    }
    let field_active = if ability == Ability::Protosynthesis {
        matches!(b.weather(), Weather::Sun | Weather::DesolateLand)
    } else {
        b.terrain() == Terrain::ElectricTerrain
    };
    let can_consume_item = b.mon(mon).item.name() == Item::BoosterEnergy;

    if b.mon(mon).mem_switch.paradox_boost_stat.is_some() {
        let src = b.mon(mon).mem_switch.paradox_boost_source;
        if src == BoostSource::Item {
            return HR::cont(v);
        }
        if src == BoostSource::Field && field_active {
            return HR::cont(v);
        }
        _deactivate_paradox_boost(b, mon);
        _announce_paradox_boost_ended(b, mon);
        if can_consume_item {
            _activate_paradox_boost(b, mon, BoostSource::Item);
        }
        return HR::cont(v);
    }

    if field_active {
        _activate_paradox_boost(b, mon, BoostSource::Field);
    } else if can_consume_item {
        _activate_paradox_boost(b, mon, BoostSource::Item);
    }
    HR::cont(v)
}

/// `modify_speed` (`:123`)。
pub fn modify_speed(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    let mon = c.source.expect("source が無い");
    let mut v = v;
    if b.mon(mon).mem_switch.paradox_boost_stat == Some(Stat::Spe) {
        v = apply_fixed_modifier(v as i64, 6144) as i32;
    }
    HR::cont(v)
}

/// `apply_atk_modifier` (`:131`)。
pub fn apply_atk_modifier(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if c.mv.id == Move::ConfusionSelfHit {
        return HR::cont(v);
    }
    let stat = if c.mv.category == MoveCategory::Physical {
        Stat::Atk
    } else {
        Stat::Spa
    };
    let mut v = v;
    if b.mon(c.attacker).mem_switch.paradox_boost_stat == Some(stat) {
        v = apply_fixed_modifier(v as i64, 5325) as i32;
    }
    HR::cont(v)
}

/// `apply_def_modifier` (`:154`)。
pub fn apply_def_modifier(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let Some(def) = c.defender else {
        return HR::cont(v);
    };
    if c.mv.id == Move::ConfusionSelfHit {
        return HR::cont(v);
    }
    let mut stat = if b.deals_physical_damage(c.attacker, &c.mv) {
        Stat::Def
    } else {
        Stat::Spd
    };
    if b.global.slots[GlobalField::WonderRoom as usize].is_active() {
        stat = if stat == Stat::Def {
            Stat::Spd
        } else {
            Stat::Def
        };
    }
    let mut v = v;
    if b.mon(def).mem_switch.paradox_boost_stat == Some(stat) {
        v = apply_fixed_modifier(v as i64, 5325) as i32;
    }
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    /// こだいかっせい: はれで最も高い能力 (同値は A>B>C>D>S) を強化、天候終了で解除 + 終了ログ。
    #[test]
    fn protosynthesis_field_boost() {
        let mut p = mon(Species::GreatTusk, Move::Tackle);
        p.ability = Ability::Protosynthesis;
        let mut b = battle_with(p, mon(Species::Magikarp, Move::Tackle));
        let me = active(&b, 0);
        assert_eq!(b.mon(me).mem_switch.paradox_boost_stat, None);
        b.set_weather(Weather::Sun, 5);
        assert_eq!(b.mon(me).mem_switch.paradox_boost_stat, Some(Stat::Atk));
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(super::apply_atk_modifier(&mut b, &mut c, 4096).value, 5325);
        b.remove_weather();
        assert_eq!(b.mon(me).mem_switch.paradox_boost_stat, None);
        assert!(log_codes(&b).contains(&LogCode::AbilityEffectEnded));
    }
}
