//! `handlers/item.py`: 先頭が「ma」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;
use fj_data::Nature;

use super::a::set_quarter_hp_flag;
use super::common::*;

/// `まがったスプーン_modify_power_by_type` (`handlers/item.py:1864`)。
pub fn まがったスプーン_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Psychic, 4915)
}

/// `マゴのみ_heal_on_quarter_hp` (`:1868`)。
pub fn マゴのみ_heal_on_quarter_hp(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    use Nature::*;
    _heal_berry(
        b,
        c,
        v,
        4,
        BerryHeal::Ratio(1.0 / 3.0),
        &[Brave, Quiet, Relaxed, Sassy],
    )
}

/// `ミクルのみ_boost_accuracy` (`:1879`, ON_MODIFY_ACCURACY): フラグが立っていれば消費して ×1.2。
pub fn ミクルのみ_boost_accuracy(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    let mon = c.attacker;
    if b.mon(mon).item.count == 1 {
        b.consume_item(mon, true);
        if let Some(a) = v {
            if !c.mv.has_flag(MoveFlag::Ohko) {
                return HR::cont(Some(apply_fixed_modifier(a as i64, 4915) as i32));
            }
        }
    }
    HR::cont(v)
}

/// 技を試みていない (行動不能・溜めターン) か (`executor.action_success is False` / 全 None)。
fn move_not_attempted(b: &Battle) -> bool {
    let mx = &b.mx;
    mx.action_success == Some(false)
        || (mx.move_success.is_none() && mx.move_applied.is_none() && !mx.move_missed)
}

/// `ミクルのみ_clear_flag_after_move` (`:1894`, ON_END_MOVE)。
pub fn ミクルのみ_clear_flag_after_move(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    let mon = c.attacker;
    if b.mon(mon).item.count != 1 {
        return HR::cont(v);
    }
    if move_not_attempted(b) {
        return HR::cont(v);
    }
    b.consume_item(mon, true);
    HR::cont(v)
}

/// `ミクルのみ_set_accuracy_flag` (`:1916`, ON_HP_CHANGED)。
pub fn ミクルのみ_set_accuracy_flag(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    set_quarter_hp_flag(b, c, v);
    HR::cont(v)
}

/// `ミストシード_boost_spdef` (`:1935`)。
pub fn ミストシード_boost_spdef(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _terrain_seed_boost(b, c, Terrain::MistyTerrain, Stat::Spd, Item::MistySeed);
    HR::cont(v)
}

/// `メタルコート_modify_power_by_type` (`:1939`)。
pub fn メタルコート_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Steel, 4915)
}

/// `メトロノーム_boost_power` (`:1943`)。
pub fn メトロノーム_boost_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let it = &b.mon(c.attacker).item;
    if it.count > 0 && it.move_name == Some(c.mv.id) {
        let m = 4096 + it.count as i64 * 819;
        return HR::cont(apply_fixed_modifier(v as i64, m) as i32);
    }
    HR::cont(v)
}

/// `メトロノーム_update_count` (`:1951`, ON_END_MOVE)。
pub fn メトロノーム_update_count(b: &mut Battle, c: &mut AttackCtx, v: ()) -> HR<()> {
    if move_not_attempted(b) {
        return HR::cont(v);
    }
    let failed =
        b.mx.move_success == Some(false) || b.mx.move_applied == Some(false) || b.mx.move_missed;
    let id = c.mv.id;
    let it = &mut b.mon_mut(c.attacker).item;
    if failed {
        it.count = 0;
        return HR::cont(v);
    }
    if it.move_name == Some(id) {
        it.count = (it.count + 1).min(5);
    } else {
        it.move_name = Some(id);
        it.count = 1;
    }
    HR::cont(v)
}

/// `メンタルハーブ_cure_mental_volatile` (`:1986`, ON_VOLATILE_START)。
pub fn メンタルハーブ_cure_mental_volatile(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    let mon = c.source.expect("メンタルハーブ: source が無い");
    if matches!(
        v,
        Volatile::Attract
            | Volatile::Encore
            | Volatile::Torment
            | Volatile::Disable
            | Volatile::Taunt
            | Volatile::HealBlock
    ) {
        b.remove_volatile(mon, v, ReasonStr::Empty);
        _announce_and_consume_item(b, mon, true);
    }
    HR::cont(v)
}

/// `もうどくプレート_modify_power_by_type` (`:1996`)。
pub fn もうどくプレート_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Poison, 4915)
}

/// `もくたん_modify_power_by_type` (`:2000`)。
pub fn もくたん_modify_power_by_type(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Fire, 4915)
}

/// `ものしりメガネ_boost_special` (`:2004`)。
pub fn ものしりメガネ_boost_special(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if c.mv.category == MoveCategory::Special {
        return HR::cont(apply_fixed_modifier(v as i64, 4505) as i32);
    }
    HR::cont(v)
}

/// `もののけプレート_modify_power_by_type` (`:2011`)。
pub fn もののけプレート_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Ghost, 4915)
}

/// `ものまねハーブ_copy_stat_boost` (`:2015`, ON_MODIFY_STAT): 相手のランク上昇をコピー (1 度きり)。
pub fn ものまねハーブ_copy_stat_boost(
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
    let t = c.target.expect("ものまねハーブ: target が無い");
    let mon = b.foe(t);
    let boosts: StatDelta = v.iter().copied().filter(|&(_, x)| x > 0).collect();
    if boosts.is_empty() {
        return HR::cont(v);
    }
    let changed = b.modify_stats(mon, &boosts, Some(t), StatReason::MirrorHerb);
    if !changed.is_empty() {
        _announce_and_consume_item(b, mon, true);
    }
    HR::cont(v)
}

/// `モモンのみ_cure_poison` (`:2034`)。
pub fn モモンのみ_cure_poison(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _cure_ailment_berry(b, c, &[Ailment::Poison, Ailment::Toxic]);
    HR::cont(v)
}

/// `モモンのみ_cure_poison_on_apply` (`:2038`)。
pub fn モモンのみ_cure_poison_on_apply(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Ailment,
) -> HR<Ailment> {
    _cure_ailment_berry_on_apply(b, c, v, &[Ailment::Poison, Ailment::Toxic]);
    HR::cont(v)
}

/// `もりのプレート_modify_power_by_type` (`:2043`)。
pub fn もりのプレート_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Grass, 4915)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    #[test]
    fn metronome_counts_consecutive_use() {
        let mut p = mon(Species::Pikachu, Move::Tackle);
        p.item = Item::Metronome;
        let mut b = battle_with(p, mon(Species::Magikarp, Move::Tackle));
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        b.mx.move_success = Some(true);
        super::メトロノーム_update_count(&mut b, &mut c, ());
        super::メトロノーム_update_count(&mut b, &mut c, ());
        assert_eq!(b.mon(c.attacker).item.count, 2);
        assert_eq!(
            super::メトロノーム_boost_power(&mut b, &mut c, 4096).value,
            apply_fixed_modifier(4096, 4096 + 2 * 819) as i32
        );
        b.mx.move_missed = true;
        super::メトロノーム_update_count(&mut b, &mut c, ());
        assert_eq!(b.mon(c.attacker).item.count, 0);
    }

    #[test]
    fn mental_herb_cures_taunt() {
        let mut p = mon(Species::Pikachu, Move::Tackle);
        p.item = Item::MentalHerb;
        let mut b = battle_with(p, mon(Species::Magikarp, Move::Tackle));
        let me = active(&b, 0);
        b.set_volatile(me, Volatile::Taunt, Some(3), None);
        assert!(!b.mon(me).has_volatile(Volatile::Taunt));
        assert_eq!(b.mon(me).item.name(), Item::None);
    }
}
