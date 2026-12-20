//! `handlers/ability.py`: 先頭が「ra」行の関数。

#[allow(unused_imports)]
use crate::handlers::prelude::*;
use crate::state::HpPolicy;

use super::a::ab1_shared::*;
use super::common::{
    _announce_ability_triggered, _modify_by_move_condition, _prevent_ailment, _prevent_volatile,
};

/// `リミットシールド_enter_meteor_form` (`handlers/ability.py:4779`)。
pub fn リミットシールド_enter_meteor_form(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    let m = b.mon(mon);
    if m.name() != Species::Minior {
        return HR::cont(v);
    }
    if m.hp as i32 * 2 > m.max_hp() as i32 {
        b.mon_mut(mon)
            .set_form(Species::MiniorMeteor, HpPolicy::KeepAbsolute);
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `リミットシールド_prevent_ailment` (`:4790`)。
pub fn リミットシールド_prevent_ailment(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Ailment,
) -> HR<Ailment> {
    if b.mon(c.target.expect("target が無い")).name() != Species::MiniorMeteor {
        return HR::cont(v);
    }
    _prevent_ailment(b, c, v, None)
}

/// `リミットシールド_prevent_drowsy` (`:4797`)。
pub fn リミットシールド_prevent_drowsy(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    if b.mon(c.target.expect("target が無い")).name() != Species::MiniorMeteor {
        return HR::cont(v);
    }
    _prevent_volatile(b, c, v, Some(&[Volatile::YawnState]))
}

/// `リミットシールド_revert_form` (`:4804`)。
pub fn リミットシールド_revert_form(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    if b.mon(mon).name() == Species::MiniorMeteor {
        b.mon_mut(mon)
            .set_form(Species::Minior, HpPolicy::KeepAbsolute);
    }
    HR::cont(v)
}

/// `リミットシールド_update_form` (`:4812`)。
pub fn リミットシールド_update_form(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = c.source.expect("source が無い");
    let m = b.mon(mon);
    if !matches!(m.name(), Species::Minior | Species::MiniorMeteor) {
        return HR::cont(v);
    }
    let next = if m.hp as i32 * 2 > m.max_hp() as i32 {
        Species::MiniorMeteor
    } else {
        Species::Minior
    };
    if b.mon_mut(mon)
        .set_form_ex(next, HpPolicy::KeepAbsolute, false)
    {
        _announce_ability_triggered(b, mon);
    }
    HR::cont(v)
}

/// `りゅうのあぎと_modify_atk` (`:4826`)。
pub fn りゅうのあぎと_modify_atk(_b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    _modify_by_move_condition(&c.mv, v, 6144, Some(Type::Dragon), None)
}

/// `りんぷん_block_secondary_chance` (`:4831`)。
pub fn りんぷん_block_secondary_chance(_b: &mut Battle, c: &mut AttackCtx, v: f64) -> HR<f64> {
    if c.secondary_effect_target != AtkRole::Defender {
        return HR::cont(v);
    }
    if c.mv.category == MoveCategory::Status {
        return HR::cont(v);
    }
    HR::stop(0.0)
}

/// `リーフガード_prevent_ailment` (`:4852`)。
pub fn リーフガード_prevent_ailment(b: &mut Battle, c: &mut EventCtx, v: Ailment) -> HR<Ailment> {
    let t = c.target.expect("target が無い");
    if sunny(b.weather_for(t)) {
        _announce_ability_triggered(b, t);
        return HR::stop(Ailment::None);
    }
    HR::cont(v)
}
