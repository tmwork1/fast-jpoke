//! `handlers/item.py`: 先頭が「ta」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

use super::common::*;
use crate::state::Interrupt;

/// `たべのこし_heal` (`handlers/item.py:1234`, ON_TURN_END priority 60): 最大 HP の 1/16 回復、回復したら道具表示。
pub fn たべのこし_heal(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("たべのこし: source が無い");
    if b.modify_hp(mon, HpDelta::Ratio(1.0 / 16.0), None, HpReason::None) != 0 {
        _announce_item_triggered(b, mon);
    }
    HR::cont(v)
}

/// `たつじんのおび_boost_super_effective` (`:1228`, ON_CALC_DAMAGE_MODIFIER)。
pub fn たつじんのおび_boost_super_effective(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if b.is_super_effective(c) {
        return HR::cont(apply_fixed_modifier(v as i64, 4915) as i32);
    }
    HR::cont(v)
}

/// `たまむしのプレート_modify_power_by_type` (`:1242`)。
pub fn たまむしのプレート_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Bug, 4915)
}

/// `タラプのみ_boost_spdef` (`:1246`)。
pub fn タラプのみ_boost_spdef(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    _boost_on_attack_category(b, c, v, MoveCategory::Special, Stat::Spd, 1)
}

/// `タンガのみ_modify_super_effective_damage` (`:1251`)。
pub fn タンガのみ_modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_super_effective_damage(b, c, v, Type::Bug, 0.5, true)
}

/// `だいこんごうだま_form_change` (`:1255`)。
pub fn だいこんごうだま_form_change(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _dedicated_item_form_change(b, c, Species::Dialga, Species::DialgaOrigin);
    HR::cont(v)
}

/// `だいこんごうだま_modify_power` (`:1260`)。
pub fn だいこんごうだま_modify_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _dedicated_item_modify_power(
        b,
        c,
        v,
        &[Species::DialgaOrigin],
        &[Type::Dragon, Type::Steel],
    )
}

/// `だいこんごうだま_prevent_item_change` (`:1265`)。
pub fn だいこんごうだま_prevent_item_change(
    b: &mut Battle,
    c: &mut EventCtx,
    v: bool,
) -> HR<bool> {
    _dedicated_item_prevent_item_change(b, c, v, "ディアルガ")
}

/// `だいこんごうだま_prevent_transfer_to_base_form` (`:1273`)。
pub fn だいこんごうだま_prevent_transfer_to_base_form(
    b: &mut Battle,
    c: &mut EventCtx,
    v: bool,
) -> HR<bool> {
    _dedicated_item_prevent_transfer_to_base_form(b, c, v, Species::Dialga)
}

/// `だいしらたま_form_change` (`:1278`)。
pub fn だいしらたま_form_change(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _dedicated_item_form_change(b, c, Species::Palkia, Species::PalkiaOrigin);
    HR::cont(v)
}

/// `だいしらたま_modify_power` (`:1283`)。
pub fn だいしらたま_modify_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _dedicated_item_modify_power(
        b,
        c,
        v,
        &[Species::PalkiaOrigin],
        &[Type::Dragon, Type::Water],
    )
}

/// `だいしらたま_prevent_item_change` (`:1288`)。
pub fn だいしらたま_prevent_item_change(
    b: &mut Battle,
    c: &mut EventCtx,
    v: bool,
) -> HR<bool> {
    _dedicated_item_prevent_item_change(b, c, v, "パルキア")
}

/// `だいしらたま_prevent_transfer_to_base_form` (`:1296`)。
pub fn だいしらたま_prevent_transfer_to_base_form(
    b: &mut Battle,
    c: &mut EventCtx,
    v: bool,
) -> HR<bool> {
    _dedicated_item_prevent_transfer_to_base_form(b, c, v, Species::Palkia)
}

/// `だいちのプレート_modify_power_by_type` (`:1301`)。
pub fn だいちのプレート_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Ground, 4915)
}

/// `だいはっきんだま_form_change` (`:1305`)。
pub fn だいはっきんだま_form_change(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _dedicated_item_form_change(b, c, Species::Giratina, Species::GiratinaOrigin);
    HR::cont(v)
}

/// `だいはっきんだま_modify_power` (`:1310`)。
pub fn だいはっきんだま_modify_power(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _dedicated_item_modify_power(
        b,
        c,
        v,
        &[Species::GiratinaOrigin],
        &[Type::Dragon, Type::Ghost],
    )
}

/// `だいはっきんだま_prevent_item_change` (`:1315`)。
pub fn だいはっきんだま_prevent_item_change(
    b: &mut Battle,
    c: &mut EventCtx,
    v: bool,
) -> HR<bool> {
    _dedicated_item_prevent_item_change(b, c, v, "ギラティナ")
}

/// `だいはっきんだま_prevent_transfer_to_base_form` (`:1323`)。
pub fn だいはっきんだま_prevent_transfer_to_base_form(
    b: &mut Battle,
    c: &mut EventCtx,
    v: bool,
) -> HR<bool> {
    _dedicated_item_prevent_transfer_to_base_form(b, c, v, Species::Giratina)
}

/// `だっしゅつパック_reserve_switch` (`:1328`, ON_MODIFY_STAT): 能力が下がり控えがいれば割り込み予約。
pub fn だっしゅつパック_reserve_switch(
    b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    let seat = c.target.expect("だっしゅつパック: target が無い").seat();
    if v.iter().any(|&(_, x)| x < 0) && b.has_available_bench(seat) {
        b.state_mut(seat).interrupt = Interrupt::EjectpackRequested;
    }
    HR::cont(v)
}

/// `だっしゅつボタン_reserve_switch` (`:1342`, ON_HIT)。
pub fn だっしゅつボタン_reserve_switch(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let mon = c.defender.expect("だっしゅつボタン: defender が無い");
    if b.mon(mon).fainted() || c.substitute_damage != 0 || is_sheer_force_blocked(b, c) {
        return HR::cont(v);
    }
    let seat = mon.seat();
    if !b.has_available_bench(seat) {
        return HR::cont(v);
    }
    b.state_mut(seat).interrupt = Interrupt::EjectButton;
    HR::cont(v)
}

/// `チイラのみ_boost_attack` (`:1369`)。
pub fn チイラのみ_boost_attack(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    _boost_on_quarter_hp(b, c, v, Stat::Atk, 1)
}

/// `ちからのハチマキ_boost_physical` (`:1374`, ON_CALC_POWER_MODIFIER)。
pub fn ちからのハチマキ_boost_physical(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if c.mv.category == MoveCategory::Physical {
        return HR::cont(apply_fixed_modifier(v as i64, 4505) as i32);
    }
    HR::cont(v)
}

/// `チーゴのみ_cure_burn` (`:1381`)。
pub fn チーゴのみ_cure_burn(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _cure_ailment_berry(b, c, &[Ailment::Burn]);
    HR::cont(v)
}

/// `チーゴのみ_cure_burn_on_apply` (`:1385`)。
pub fn チーゴのみ_cure_burn_on_apply(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Ailment,
) -> HR<Ailment> {
    _cure_ailment_berry_on_apply(b, c, v, &[Ailment::Burn]);
    HR::cont(v)
}

/// `つめたいいわ_resolve_field_count` (`:1390`)。
pub fn つめたいいわ_resolve_field_count(
    _b: &mut Battle,
    _c: &mut EventCtx,
    v: (Field, i32),
) -> HR<(Field, i32)> {
    _resolve_field_count(v, &[Field::Snow], 3)
}

/// `つららのプレート_modify_power_by_type` (`:1394`)。
pub fn つららのプレート_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Ice, 4915)
}

/// `でんきだま_boost_atk` (`:1398`): ピカチュウ ×2 (こんらん自傷は対象外)。
pub fn でんきだま_boost_atk(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if matches!(
        b.mon(c.attacker).name(),
        Species::Pikachu | Species::PikachuGmax
    ) && c.mv.id != Move::ConfusionSelfHit
    {
        return HR::cont(apply_fixed_modifier(v as i64, 8192) as i32);
    }
    HR::cont(v)
}

/// `とくせいガード_check_ability_disable` (`:1412`, ON_CHECK_ABILITY_DISABLE)。
pub fn とくせいガード_check_ability_disable(
    b: &mut Battle,
    c: &mut EventCtx,
    _v: bool,
) -> HR<bool> {
    _announce_item_triggered(b, c.source.expect("とくせいガード: source が無い"));
    HR::stop(true)
}

/// `とけないこおり_modify_power_by_type` (`:1418`)。
pub fn とけないこおり_modify_power_by_type(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Ice, 4915)
}

/// `とつげきチョッキ_boost_spdef` (`:1422`)。
pub fn とつげきチョッキ_boost_spdef(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if c.mv.category == MoveCategory::Special {
        return HR::cont(apply_fixed_modifier(v as i64, 6144) as i32);
    }
    HR::cont(v)
}

/// `とつげきチョッキ_modify_command_options` (`:1429`): 変化技のコマンドを除外。
pub fn とつげきチョッキ_modify_command_options(
    b: &mut Battle,
    c: &mut EventCtx,
    v: CmdList,
) -> HR<CmdList> {
    let m = b.mon(c.source.expect("とつげきチョッキ: source が無い"));
    let out = v
        .iter()
        .copied()
        .filter(|cmd| {
            !(cmd.is_move() && m.moves[cmd.index() as usize].category == MoveCategory::Status)
        })
        .collect();
    HR::cont(out)
}

/// `どくどくだま_apply_poison` (`:1438`)。
pub fn どくどくだま_apply_poison(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _apply_ailment_from_item(b, c, Ailment::Toxic);
    HR::cont(v)
}

/// `どくバリ_modify_power_by_type` (`:1443`)。
pub fn どくバリ_modify_power_by_type(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _modify_power_by_type(c, v, Type::Poison, 4915)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    #[test]
    fn leftovers_heals_sixteenth_and_reveals() {
        let mut p = mon(Species::Pikachu, Move::Tackle);
        p.item = Item::Leftovers;
        let mut b = battle_with(p, mon(Species::Magikarp, Move::Splash));
        let me = active(&b, 0);
        let max = b.mon(me).max_hp() as i32;
        b.mon_mut(me).hp = 1;
        super::たべのこし_heal(&mut b, &mut EventCtx::source(me), ());
        assert_eq!(b.mon(me).hp as i32, 1 + max / 16);
        assert!(b.mon(me).item.revealed);
        // 満タンなら表示しない
        let n = log_codes(&b).len();
        b.mon_mut(me).hp = max as u16;
        super::たべのこし_heal(&mut b, &mut EventCtx::source(me), ());
        assert_eq!(log_codes(&b).len(), n);
    }
}
