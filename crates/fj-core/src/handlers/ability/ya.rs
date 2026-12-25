//! `handlers/ability.py`: 先頭が「ya」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

use super::common::*;
use super::common::{_activate_weather, _announce_ability_triggered, _prevent_volatile};

/// `やるき_cure_sleep_on_enable` (`handlers/ability.py:4597`, ON_ABILITY_ENABLED / ON_SWITCH_IN)。
pub fn やるき_cure_sleep_on_enable(b: &mut Battle, c: &mut EventCtx, _v: ()) -> HR<()> {
    _cure_ailment_on_enable(b, c, &[Ailment::Sleep])
}

/// `やるき_prevent_volatile` (`:4613`)。
pub fn やるき_prevent_volatile(b: &mut Battle, c: &mut EventCtx, v: Volatile) -> HR<Volatile> {
    _prevent_volatile(b, c, v, Some(&[Volatile::YawnState]))
}

/// `ゆうばく_damage_attacker_on_ko` (`:4617`, ON_MOVE_KO)。
pub fn ゆうばく_damage_attacker_on_ko(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
) -> HR<PyVal> {
    let att = c.attacker;
    if !b.is_contact_reaction(c) || b.mon(att).fainted() {
        return HR::cont(v);
    }
    if b.mon(att).ability.name() == Ability::Damp {
        return HR::cont(v);
    }
    let damage = (b.mon(att).max_hp() as i32 / 4).max(1);
    b.modify_hp(att, HpDelta::Value(-damage), None, HpReason::Ability);
    let def = c.defender.expect("defender が無い");
    _announce_ability_triggered(b, def);
    HR::cont(v)
}

/// `ゆきかき_boost_speed` (`:4639`)。
pub fn ゆきかき_boost_speed(b: &mut Battle, _c: &mut EventCtx, v: i32) -> HR<i32> {
    HR::cont(if b.weather() == Weather::Snow {
        v * 2
    } else {
        v
    })
}

/// `ゆきがくれ_reduce_accuracy` (`:4646`)。
pub fn ゆきがくれ_reduce_accuracy(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    if let Some(x) = v {
        if b.weather() == Weather::Snow && !c.mv.has_flag(MoveFlag::Ohko) {
            return HR::cont(Some(apply_fixed_modifier(x as i64, 3277) as i32));
        }
    }
    HR::cont(v)
}

/// `ゆきふらし_activate_weather` (`:4660`)。
pub fn ゆきふらし_activate_weather(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _activate_weather(b, c.source, v, Weather::Snow, 5)
}

/// `ようりょくそ_boost_speed` (`:4664`)。
pub fn ようりょくそ_boost_speed(b: &mut Battle, c: &mut EventCtx, v: i32) -> HR<i32> {
    let mon = c.source.expect("source が無い");
    HR::cont(if is_sunny(b.weather_for(mon)) {
        v * 2
    } else {
        v
    })
}

/// よちむの見なし威力表 (`_よちむ_威力欄が変動する技の見なし威力` `:4676`, MOVES 未収録は除外)。
const _よちむ_見なし威力: [(Move, u16); 28] = [
    (Move::Fissure, 150),
    (Move::SheerCold, 150),
    (Move::HornDrill, 150),
    (Move::Guillotine, 150),
    (Move::Counter, 120),
    (Move::MirrorCoat, 120),
    (Move::MetalBurst, 120),
    (Move::Comeuppance, 120),
    (Move::SuperFang, 80),
    (Move::FinalGambit, 80),
    (Move::ElectroBall, 80),
    (Move::Ruination, 80),
    (Move::Endeavor, 80),
    (Move::Reversal, 80),
    (Move::GrassKnot, 80),
    (Move::LowKick, 80),
    (Move::Flail, 80),
    (Move::GyroBall, 80),
    (Move::SeismicToss, 80),
    (Move::NightShade, 80),
    (Move::Fling, 80),
    (Move::CrushGrip, 80),
    (Move::HardPress, 80),
    (Move::SpitUp, 80),
    (Move::HeatCrash, 80),
    (Move::BeatUp, 80),
    (Move::Present, 80),
    (Move::HeavySlam, 80),
];

/// `_move_power` (`:4722`)。
fn _move_power(m: Move) -> u16 {
    if let Some(&(_, p)) = _よちむ_見なし威力.iter().find(|(x, _)| *x == m) {
        return p;
    }
    m.data().power.unwrap_or(0)
}

/// `よちむ_reveal_strongest_move` (`:4733`): [R] 候補から `choice` 1 回。
pub fn よちむ_reveal_strongest_move(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    let foe = b.foe(mon);
    let moves: Vec<Move> = b.mon(foe).moves.iter().map(|s| s.id).collect();
    if moves.is_empty() {
        return HR::cont(v);
    }
    let max_power = moves.iter().map(|&m| _move_power(m)).max().unwrap_or(0);
    let candidates: Vec<usize> = (0..moves.len())
        .filter(|&i| _move_power(moves[i]) == max_power)
        .collect();
    let k = b.event_pick(crate::state::Event::Pick, mon, candidates.len());
    let slot = candidates[k];
    b.mon_mut(foe).moves[slot].revealed = true;
    _announce_ability_triggered(b, mon);
    let payload = Payload::MoveReveal {
        target: b.mon(foe).name(),
        mv: moves[slot],
        reason: ReasonStr::Empty,
    };
    b.log(LogSrc::Mon(mon), LogCode::MoveRevealed, payload);
    HR::cont(v)
}

/// `よびみず_absorb_water` (`:4761`)。
pub fn よびみず_absorb_water(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    _apply_type_absorb(b, c, v, Type::Water, 0.0, Some(&[(Stat::Spa, 1)]))
}

/// `よわき_modify_atk` (`:4766`)。
pub fn よわき_modify_atk(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let a = b.mon(c.attacker);
    let mut v = v;
    if c.mv.id != Move::ConfusionSelfHit && a.hp as i32 * 2 <= a.max_hp() as i32 {
        v = apply_fixed_modifier(v as i64, 2048) as i32;
    }
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    /// ゆうばく: 接触技で倒されると攻撃側に最大 HP の 1/4。しめりけ持ちの攻撃側には発動しない。
    #[test]
    fn aftermath_damages_contact_attacker() {
        let mut d = mon(Species::Magikarp, Move::Tackle);
        d.ability = Ability::Aftermath;
        let mut b = battle_with(mon(Species::Pikachu, Move::Tackle), d.clone());
        let att = active(&b, 0);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        let max = b.mon(att).max_hp();
        super::ゆうばく_damage_attacker_on_ko(&mut b, &mut c, PyVal::None);
        assert_eq!(b.mon(att).hp, max - max / 4);
        let mut a = mon(Species::Pikachu, Move::Tackle);
        a.ability = Ability::Damp;
        let mut b = battle_with(a, d);
        let att = active(&b, 0);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        super::ゆうばく_damage_attacker_on_ko(&mut b, &mut c, PyVal::None);
        assert_eq!(b.mon(att).hp, b.mon(att).max_hp());
    }

    /// よちむ: 最高威力の技を公開。候補 1 つでも choice で乱数を消費する。
    #[test]
    fn forewarn_reveals_strongest() {
        let mut foe = mon(Species::Magikarp, Move::Tackle);
        foe.moves = [Move::Tackle, Move::Counter, Move::Growl]
            .into_iter()
            .collect();
        let mut b = battle_with(mon(Species::Pikachu, Move::Tackle), foe);
        let me = active(&b, 0);
        let f = foe_of(&b, 0);
        for s in b.mon_mut(f).moves.iter_mut() {
            s.revealed = false;
        }
        let mut r = b.clone();
        r.rng().choice_index(1);
        super::よちむ_reveal_strongest_move(&mut b, &mut EventCtx::source(me), ());
        assert!(b.mon(f).moves[1].revealed && !b.mon(f).moves[0].revealed);
        assert_eq!(b.rng().random(), r.rng().random());
        assert_eq!(*log_codes(&b).last().unwrap(), LogCode::MoveRevealed);
    }

    #[test]
    fn storm_drain_absorbs_water() {
        let mut b = battle1(Species::Pikachu, Species::Lumineon);
        let def = foe_of(&b, 0);
        let mut c = attack_ctx(&b, 0, Move::WaterGun);
        assert_eq!(
            super::よびみず_absorb_water(&mut b, &mut c, true),
            HR::stop(false)
        );
        assert_eq!(b.mon(def).boosts[Stat::Spa.idx()], 1);
    }
}
