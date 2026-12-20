//! jpoke `handlers/field.py` のハンドラ (DESIGN §6)。H-it 所有。
//!
//! `_is_own_field(value, own_field)` (ON_FIELD_DEACTIVATE の巻き込み防止, `:50`) は Rust では値が `Field` id だけなので、
//! 「id が一致し、かつ自分の席のスロットが解除直後 (count==0)」で判定する (`_deactivate_field` は count=0 にしてから
//! emit し、ハンドラは活性中のスロットにだけ登録されているため、同名の他席の場は count>0)。

#[allow(unused_imports)]
use crate::handlers::prelude::*;

use crate::state::FieldSlot;

// ---- 内部ヘルパ (共通化候補: ctx.can_bypass_screen / can_bypass_status_guard) ----

/// `AttackContext.can_bypass_screen` (`core/context.py:169`)。
fn can_bypass_screen(b: &mut Battle, c: &mut AttackCtx) -> bool {
    b.emit::<ev::OnCheckBypassScreen>(c, false)
}

/// `EventContext.can_bypass_status_guard` (`core/context.py:121`)。
fn can_bypass_status_guard(b: &mut Battle, c: &mut EventCtx) -> bool {
    b.emit::<ev::OnCheckBypassStatusGuard>(c, false)
}

fn src(c: &EventCtx) -> MonRef {
    c.source.expect("field handler: source が無い")
}

fn tgt(c: &EventCtx) -> MonRef {
    c.target.expect("field handler: target が無い")
}

fn def(c: &AttackCtx) -> MonRef {
    c.defender.expect("field handler: defender が無い")
}

fn side_slot(b: &Battle, seat: u8, s: SideField) -> &FieldSlot {
    &b.sides[seat as usize].slots[s as usize]
}

/// `_tick_global_field` (`:39`): 1P 側でのみ tick。
fn tick_global(b: &mut Battle, c: &EventCtx, g: GlobalField) {
    if src(c).seat() == 0 {
        b.tick_down_field(g.field(), None);
    }
}

/// `_tick_side_field` (`:45`)。
fn tick_side(b: &mut Battle, c: &EventCtx, s: SideField) {
    let seat = src(c).seat();
    b.tick_down_field(s.field(), Some(seat));
}

/// `_is_own_field` (`:50`) のサイド版 (モジュール doc 参照)。
fn is_own_side_field(b: &Battle, v: Field, seat: u8, s: SideField) -> bool {
    v == s.field() && side_slot(b, seat, s).count == 0
}

/// MOVE_FAILED (FailureLogPayload)。
fn move_failed(b: &mut Battle, c: &AttackCtx, reason: &'static str) {
    b.log(
        LogSrc::Mon(c.attacker),
        LogCode::MoveFailed,
        Payload::Failure {
            mv: Some(c.mv.id),
            reason: ReasonStr::Static(reason),
        },
    );
}

/// AILMENT_PREVENTED (AilmentPayload(ailment, display_reason))。
fn ailment_prevented(b: &mut Battle, target: MonRef, a: Ailment, reason: &'static str) {
    b.log(
        LogSrc::Mon(target),
        LogCode::AilmentPrevented,
        Payload::Ailment {
            ailment: a,
            source: None,
            reason: ReasonStr::Static(reason),
        },
    );
}

#[inline]
fn fixed(v: i32, m: i64) -> i32 {
    apply_fixed_modifier(v as i64, m) as i32
}

// ---- tick ----------------------------------------------------------------

/// `tick_weather` (`handlers/field.py:27`, ON_TURN_END): 1P 側でのみ天候カウントダウン。
pub fn tick_weather(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    if src(c).seat() == 0 {
        b.tick_down_weather();
    }
    HR::cont(v)
}

/// `tick_terrain` (`:33`, ON_TURN_END)。
pub fn tick_terrain(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    if src(c).seat() == 0 {
        b.tick_down_terrain();
    }
    HR::cont(v)
}

/// `おいかぜ_tick` (`handlers/field.py:141`, ON_TURN_END): サイドの場のカウントダウン。
pub fn おいかぜ_tick(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick_side(b, c, SideField::Tailwind);
    HR::cont(v)
}

/// `オーロラベール_tick` (`handlers/field.py:195`, ON_TURN_END): サイドの場のカウントダウン。
pub fn オーロラベール_tick(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick_side(b, c, SideField::AuroraVeil);
    HR::cont(v)
}

/// `しろいきり_tick` (`handlers/field.py:272`, ON_TURN_END): サイドの場のカウントダウン。
pub fn しろいきり_tick(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick_side(b, c, SideField::Mist);
    HR::cont(v)
}

/// `しんぴのまもり_tick` (`handlers/field.py:310`, ON_TURN_END): サイドの場のカウントダウン。
pub fn しんぴのまもり_tick(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick_side(b, c, SideField::Safeguard);
    HR::cont(v)
}

/// `ねがいごと_tick` (`handlers/field.py:433`, ON_TURN_END): サイドの場のカウントダウン。
pub fn ねがいごと_tick(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick_side(b, c, SideField::Wish);
    HR::cont(v)
}

/// `はめつのねがい_tick` (`handlers/field.py:460`, ON_TURN_END): サイドの場のカウントダウン。
pub fn はめつのねがい_tick(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick_side(b, c, SideField::DoomDesire);
    HR::cont(v)
}

/// `ひかりのかべ_tick` (`handlers/field.py:497`, ON_TURN_END): サイドの場のカウントダウン。
pub fn ひかりのかべ_tick(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick_side(b, c, SideField::LightScreen);
    HR::cont(v)
}

/// `みらいよち_tick` (`handlers/field.py:623`, ON_TURN_END): サイドの場のカウントダウン。
pub fn みらいよち_tick(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick_side(b, c, SideField::FutureSight);
    HR::cont(v)
}

/// `リフレクター_tick` (`handlers/field.py:669`, ON_TURN_END): サイドの場のカウントダウン。
pub fn リフレクター_tick(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick_side(b, c, SideField::Reflect);
    HR::cont(v)
}

/// `じゅうりょく_tick` (`handlers/field.py:337`, ON_TURN_END): 1P 側でのみ全体の場のカウントダウン。
pub fn じゅうりょく_tick(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick_global(b, c, GlobalField::Gravity);
    HR::cont(v)
}

/// `トリックルーム_tick` (`handlers/field.py:389`, ON_TURN_END): 1P 側でのみ全体の場のカウントダウン。
pub fn トリックルーム_tick(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick_global(b, c, GlobalField::TrickRoom);
    HR::cont(v)
}

/// `フェアリーロック_tick` (`handlers/field.py:506`, ON_TURN_END): 1P 側でのみ全体の場のカウントダウン。
pub fn フェアリーロック_tick(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick_global(b, c, GlobalField::FairyLock);
    HR::cont(v)
}

/// `マジックルーム_tick` (`handlers/field.py:550`, ON_TURN_END): 1P 側でのみ全体の場のカウントダウン。
pub fn マジックルーム_tick(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick_global(b, c, GlobalField::MagicRoom);
    HR::cont(v)
}

/// `ワンダールーム_tick` (`handlers/field.py:687`, ON_TURN_END): 1P 側でのみ全体の場のカウントダウン。
pub fn ワンダールーム_tick(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    tick_global(b, c, GlobalField::WonderRoom);
    HR::cont(v)
}

// ---- 天候 ----------------------------------------------------------------

/// `あめ_power_modifier` (`:71`, ON_CALC_POWER_MODIFIER): みず ×1.5 / ほのお ×0.5 (防御側基準の天候)。
pub fn あめ_power_modifier(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if b.weather_for(def(c)) == Weather::None {
        return HR::cont(v);
    }
    match c.mv.ty {
        Type::Water => HR::cont(fixed(v, 6144)),
        Type::Fire => HR::cont(fixed(v, 2048)),
        _ => HR::cont(v),
    }
}

/// `はれ_power_modifier` (`:465`, ON_CALC_POWER_MODIFIER): ほのお ×1.5 / みず ×0.5。
pub fn はれ_power_modifier(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if b.weather_for(def(c)) == Weather::None {
        return HR::cont(v);
    }
    match c.mv.ty {
        Type::Fire => HR::cont(fixed(v, 6144)),
        Type::Water => HR::cont(fixed(v, 2048)),
        _ => HR::cont(v),
    }
}

/// `はれ_prevent_freeze` (`:478`, ON_BEFORE_APPLY_AILMENT): 晴れ (ばんのうがさ考慮) ならこおり無効 (停止しない)。
pub fn はれ_prevent_freeze(b: &mut Battle, c: &mut EventCtx, v: Ailment) -> HR<Ailment> {
    if v == Ailment::Freeze && matches!(b.weather_for(tgt(c)), Weather::Sun | Weather::DesolateLand)
    {
        return HR::cont(Ailment::None);
    }
    HR::cont(v)
}

/// `おおあめ_block_fire_move` (`:145`, ON_TRY_MOVE_1)。
pub fn おおあめ_block_fire_move(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if c.mv.ty == Type::Fire {
        move_failed(b, c, "おおあめ");
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `おおひでり_block_water_move` (`:156`, ON_TRY_MOVE_1)。
pub fn おおひでり_block_water_move(b: &mut Battle, c: &mut AttackCtx, v: bool) -> HR<bool> {
    if c.mv.ty == Type::Water {
        move_failed(b, c, "おおひでり");
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `すなあらし_boost_spd` (`:360`, ON_CALC_DEF_MODIFIER): いわタイプの特防 ×1.5 (特殊技)。
pub fn すなあらし_boost_spd(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if b.weather() == Weather::Sandstorm
        && b.mon(def(c)).has_type(Type::Rock)
        && c.mv.category == MoveCategory::Special
    {
        return HR::cont(fixed(v, 6144));
    }
    HR::cont(v)
}

/// `すなあらし_turn_end` (`:371`, ON_TURN_END): いわ・じめん・はがね以外に 1/16 ダメージ。
pub fn すなあらし_turn_end(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    if b.weather() != Weather::Sandstorm {
        return HR::cont(v);
    }
    let mon = src(c);
    let m = b.mon(mon);
    if !(m.has_type(Type::Rock) || m.has_type(Type::Ground) || m.has_type(Type::Steel)) {
        b.modify_hp(mon, HpDelta::Ratio(-1.0 / 16.0), None, HpReason::Sandstorm);
    }
    HR::cont(v)
}

/// `ゆき_boost_def` (`:628`, ON_CALC_DEF_MODIFIER): こおりタイプの防御 ×1.5 (物理技)。
pub fn ゆき_boost_def(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if b.weather() == Weather::Snow
        && b.mon(def(c)).has_type(Type::Ice)
        && c.mv.category == MoveCategory::Physical
    {
        return HR::cont(fixed(v, 6144));
    }
    HR::cont(v)
}

/// `らんきりゅう_type_modifier` (`:639`, ON_CALC_DEF_TYPE_MODIFIER): ひこうの弱点 (でんき/いわ/こおり) を ×0.5。
pub fn らんきりゅう_type_modifier(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let d = def(c);
    if b.weather_for(d) == Weather::None {
        return HR::cont(v);
    }
    if b.mon(d).has_type(Type::Flying) && matches!(c.mv.ty, Type::Electric | Type::Rock | Type::Ice)
    {
        return HR::cont(fixed(v, 2048));
    }
    HR::cont(v)
}

// ---- 地形 ----------------------------------------------------------------

/// `エレキフィールド_power_modifier` (`:101`): 接地した使用者のでんき技 ×1.3。
pub fn エレキフィールド_power_modifier(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if c.mv.ty == Type::Electric && !b.is_floating(c.attacker) {
        return HR::cont(fixed(v, 5325));
    }
    HR::cont(v)
}

/// `エレキフィールド_prevent_nemuke` (`:111`, ON_BEFORE_APPLY_VOLATILE)。
pub fn エレキフィールド_prevent_nemuke(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    if v == Volatile::YawnState && !b.is_floating(tgt(c)) {
        return HR::stop(Volatile::None);
    }
    HR::cont(v)
}

/// `エレキフィールド_prevent_sleep` (`:121`, ON_BEFORE_APPLY_AILMENT)。
pub fn エレキフィールド_prevent_sleep(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Ailment,
) -> HR<Ailment> {
    let t = tgt(c);
    if v == Ailment::Sleep && !b.is_floating(t) {
        ailment_prevented(b, t, v, "エレキフィールド");
        return HR::stop(Ailment::None);
    }
    HR::cont(v)
}

/// `グラスフィールド_boost_move_priority` (`:199`, ON_MODIFY_MOVE_PRIORITY): グラススライダー +1。
pub fn グラスフィールド_boost_move_priority(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if c.mv.id == Move::GrassyGlide && !b.is_floating(c.attacker) {
        return HR::cont(v + 1);
    }
    HR::cont(v)
}

/// `グラスフィールド_heal` (`:209`, ON_TURN_END): 接地なら 1/16 回復。
pub fn グラスフィールド_heal(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = src(c);
    if !b.is_floating(mon) {
        b.modify_hp(mon, HpDelta::Ratio(1.0 / 16.0), None, HpReason::None);
    }
    HR::cont(v)
}

/// `グラスフィールド_power_modifier` (`:216`): くさ ×1.3 (使用者接地) / じしん・じならし・マグニチュード ×0.5 (防御側接地)。
/// マグニチュードは fast-jpoke の Move に無い (jpoke でも未実装技) ため比較から外す。
pub fn グラスフィールド_power_modifier(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    let mut v = v;
    if c.mv.ty == Type::Grass && !b.is_floating(c.attacker) {
        v = fixed(v, 5325);
    }
    if matches!(c.mv.id, Move::Earthquake | Move::Bulldoze) && !b.is_floating(def(c)) {
        v = fixed(v, 2048);
    }
    HR::cont(v)
}

/// `サイコフィールド_block_priority_move` (`:233`, ON_TRY_MOVE_1): 接地した相手への先制技 (対象 foe) を失敗させる。
pub fn サイコフィールド_block_priority_move(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: bool,
) -> HR<bool> {
    let d = c.mv.id.data();
    if d.priority > 0 && d.target == MoveTarget::Foe && !b.is_floating(def(c)) {
        move_failed(b, c, "サイコフィールド");
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `サイコフィールド_power_modifier` (`:252`): エスパー ×1.3。
pub fn サイコフィールド_power_modifier(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if c.mv.ty == Type::Psychic && !b.is_floating(c.attacker) {
        return HR::cont(fixed(v, 5325));
    }
    HR::cont(v)
}

/// `ミストフィールド_power_modifier` (`:573`): 接地した防御側へのドラゴン技 ×0.5。
pub fn ミストフィールド_power_modifier(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
) -> HR<i32> {
    if c.mv.ty == Type::Dragon && !b.is_floating(def(c)) {
        return HR::cont(fixed(v, 2048));
    }
    HR::cont(v)
}

/// `ミストフィールド_prevent_ailment` (`:583`, ON_BEFORE_APPLY_AILMENT): ゆめうつつ以外を無効化。
pub fn ミストフィールド_prevent_ailment(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Ailment,
) -> HR<Ailment> {
    if v == Ailment::Drowsy {
        return HR::cont(v);
    }
    let t = tgt(c);
    if !b.is_floating(t) {
        ailment_prevented(b, t, v, "ミストフィールド");
        return HR::stop(Ailment::None);
    }
    HR::cont(v)
}

/// `ミストフィールド_prevent_confusion` (`:603`, ON_BEFORE_APPLY_VOLATILE)。
pub fn ミストフィールド_prevent_confusion(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    if v == Volatile::Confusion && !b.is_floating(tgt(c)) {
        return HR::stop(Volatile::None);
    }
    HR::cont(v)
}

// ---- 全体の場 ------------------------------------------------------------

/// `じゅうりょく_grounded` (`:314`, ON_CHECK_FLOATING)。
pub fn じゅうりょく_grounded(_b: &mut Battle, _c: &mut EventCtx, _v: bool) -> HR<bool> {
    HR::stop(false)
}

/// `じゅうりょく_modify_accuracy` (`:319`, ON_MODIFY_ACCURACY): 命中 ×6840/4096 (一撃必殺・必中は対象外)。
pub fn じゅうりょく_modify_accuracy(
    _b: &mut Battle,
    c: &mut AttackCtx,
    v: Option<i32>,
) -> HR<Option<i32>> {
    match v {
        Some(a) if !c.mv.has_flag(MoveFlag::Ohko) => HR::cont(Some(fixed(a, 6840))),
        _ => HR::cont(v),
    }
}

/// `じゅうりょく_remove_volatiles` (`:329`, ON_FIELD_ACTIVATE): そらをとぶ・でんじふゆうを解除 (value は見ない)。
pub fn じゅうりょく_remove_volatiles(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Field,
) -> HR<Field> {
    let mon = src(c);
    for x in [Volatile::Fly, Volatile::MagnetRise] {
        b.remove_volatile(mon, x, ReasonStr::Empty);
    }
    HR::cont(v)
}

/// `トリックルーム_reverse_spe` (`:384`, ON_CHECK_SPEED_REVERSE)。
pub fn トリックルーム_reverse_spe(_b: &mut Battle, _c: &mut EventCtx, v: i32) -> HR<i32> {
    HR::cont(-v)
}

/// `フェアリーロック_check_trapped` (`:501`, ON_CHECK_TRAPPED)。
pub fn フェアリーロック_check_trapped(
    _b: &mut Battle,
    _c: &mut EventCtx,
    _v: bool,
) -> HR<bool> {
    HR::cont(true)
}

/// `マジックルーム_apply` (`:530`, ON_FIELD_ACTIVATE): 道具を無効化 (value は見ない)。
pub fn マジックルーム_apply__ON_FIELD_ACTIVATE(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Field,
) -> HR<Field> {
    b.add_item_disabled_reason(src(c), DisableReason::MagicRoom);
    HR::cont(v)
}

/// `マジックルーム_apply` (`:530`, ON_SWITCH_IN)。
pub fn マジックルーム_apply__ON_SWITCH_IN(
    b: &mut Battle,
    c: &mut EventCtx,
    v: (),
) -> HR<()> {
    b.add_item_disabled_reason(src(c), DisableReason::MagicRoom);
    HR::cont(v)
}

/// `マジックルーム_remove` (`:536`, ON_FIELD_DEACTIVATE)。
pub fn マジックルーム_remove(b: &mut Battle, c: &mut EventCtx, v: Field) -> HR<Field> {
    if v != Field::MagicRoom {
        return HR::cont(v);
    }
    b.remove_item_disabled_reason(src(c), DisableReason::MagicRoom);
    HR::cont(v)
}

/// `ワンダールーム_def_modifier` (`:673`, ON_CALC_DEF_MODIFIER): 防御/特防の実数値比を掛ける。
pub fn ワンダールーム_def_modifier(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    let mv = c.mv.clone();
    let physical = b.deals_physical_damage(c.attacker, &mv);
    let (base, swap) = if physical {
        (Stat::Def, Stat::Spd)
    } else {
        (Stat::Spd, Stat::Def)
    };
    let st = &b.mon(def(c)).stats;
    let base_value = (st[base as usize] as i64).max(1);
    let swap_value = (st[swap as usize] as i64).max(1);
    HR::cont(floordiv(v as i64 * swap_value, base_value) as i32)
}

// ---- サイドの場 ----------------------------------------------------------

/// `いやしのねがい_heal` (`:84`, ON_SWITCH_IN): HP 全回復 + 状態異常回復 → 解除 (満タン・異常なしなら保留)。
pub fn いやしのねがい_heal(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = src(c);
    let m = b.mon(mon);
    if m.hp == m.max_hp() && !m.ailment.is_active() {
        return HR::cont(v);
    }
    let d = m.max_hp() as i32 - m.hp as i32;
    b.modify_hp(mon, HpDelta::Value(d), None, HpReason::None);
    b.remove_ailment(mon);
    b.deactivate_side(mon.seat(), SideField::HealingWish);
    HR::cont(v)
}

/// `みかづきのまい_heal` (`:554`, ON_SWITCH_IN): いやしのねがい + 全技 PP 回復。
pub fn みかづきのまい_heal(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = src(c);
    let m = b.mon(mon);
    let pp_full = m.moves.iter().all(|s| s.pp as u32 == s.id.data().pp);
    if m.hp == m.max_hp() && !m.ailment.is_active() && pp_full {
        return HR::cont(v);
    }
    let d = m.max_hp() as i32 - m.hp as i32;
    b.modify_hp(mon, HpDelta::Value(d), None, HpReason::None);
    b.remove_ailment(mon);
    for s in b.mon_mut(mon).moves.iter_mut() {
        s.reset(true);
    }
    b.deactivate_side(mon.seat(), SideField::LunarDance);
    HR::cont(v)
}

/// `おいかぜ_boost_spe` (`:136`, ON_CALC_SPEED)。
pub fn おいかぜ_boost_spe(_b: &mut Battle, _c: &mut EventCtx, v: i32) -> HR<i32> {
    HR::cont(v * 2)
}

/// 壁の補正倍率 (`2732 if double_battle else 2048`)。
fn screen_modifier(b: &Battle) -> i64 {
    if b.opt.double_battle {
        2732
    } else {
        2048
    }
}

/// `オーロラベール_reduce_damage` (`:167`, ON_CALC_DAMAGE_MODIFIER)。
pub fn オーロラベール_reduce_damage(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if !c.critical && !can_bypass_screen(b, c) && c.mv.id != Move::ConfusionSelfHit {
        let seat = def(c).seat();
        if c.mv.category == MoveCategory::Physical
            && side_slot(b, seat, SideField::Reflect).is_active()
        {
            return HR::cont(v);
        }
        if c.mv.category == MoveCategory::Special
            && side_slot(b, seat, SideField::LightScreen).is_active()
        {
            return HR::cont(v);
        }
        return HR::cont(fixed(v, screen_modifier(b)));
    }
    HR::cont(v)
}

/// `ひかりのかべ_reduce_damage` (`:485`)。
pub fn ひかりのかべ_reduce_damage(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if !c.critical && !can_bypass_screen(b, c) && c.mv.category == MoveCategory::Special {
        return HR::cont(fixed(v, screen_modifier(b)));
    }
    HR::cont(v)
}

/// `リフレクター_reduce_damage` (`:653`)。
pub fn リフレクター_reduce_damage(b: &mut Battle, c: &mut AttackCtx, v: i32) -> HR<i32> {
    if !c.critical
        && !can_bypass_screen(b, c)
        && c.mv.category == MoveCategory::Physical
        && c.mv.id != Move::ConfusionSelfHit
    {
        return HR::cont(fixed(v, screen_modifier(b)));
    }
    HR::cont(v)
}

/// `しろいきり_prevent_stat_drop` (`:262`, ON_BEFORE_MODIFY_STAT): 相手由来の能力低下を除く。
pub fn しろいきり_prevent_stat_drop(
    b: &mut Battle,
    c: &mut EventCtx,
    v: StatDelta,
) -> HR<StatDelta> {
    let mut v = v;
    if c.is_foe_target() && !can_bypass_status_guard(b, c) {
        v.retain(|(_, x)| *x > 0);
    }
    HR::cont(v)
}

/// `しんぴのまもり_prevent_ailment` (`:276`, ON_BEFORE_APPLY_AILMENT): 相手由来なら無効化 (停止しない)。
pub fn しんぴのまもり_prevent_ailment(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Ailment,
) -> HR<Ailment> {
    if c.is_foe_target() && !can_bypass_status_guard(b, c) {
        ailment_prevented(b, tgt(c), v, "しんぴのまもり");
        return HR::cont(Ailment::None);
    }
    HR::cont(v)
}

/// `しんぴのまもり_prevent_confusion` (`:295`, ON_BEFORE_APPLY_VOLATILE): こんらん・ねむけ (相手由来) を無効化。
pub fn しんぴのまもり_prevent_confusion(
    b: &mut Battle,
    c: &mut EventCtx,
    v: Volatile,
) -> HR<Volatile> {
    if matches!(v, Volatile::Confusion | Volatile::YawnState)
        && c.is_foe_target()
        && !can_bypass_status_guard(b, c)
    {
        return HR::cont(Volatile::None);
    }
    HR::cont(v)
}

/// `ステルスロック_damage` (`:341`, ON_SWITCH_IN): いわ相性 (タイプ表直接) × 1/8。
pub fn ステルスロック_damage(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = src(c);
    if b.is_hazard_immune(mon) {
        return HR::cont(v);
    }
    let mut base: i64 = 4096;
    for t in b.mon(mon).types() {
        base = (base as f64 * Type::Rock.effectiveness_against(t)) as i64;
    }
    b.modify_hp(
        mon,
        HpDelta::Ratio(-(base as f64) / (4096.0 * 8.0)),
        None,
        HpReason::None,
    );
    HR::cont(v)
}

/// `どくびし_apply_poison` (`:393`, ON_SWITCH_IN)。
pub fn どくびし_apply_poison(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = src(c);
    let seat = mon.seat();
    let count = side_slot(b, seat, SideField::ToxicSpikes).count;
    if b.is_floating(mon) {
        return HR::cont(v);
    }
    if b.mon(mon).has_type(Type::Poison) {
        b.deactivate_side(seat, SideField::ToxicSpikes);
        return HR::cont(v);
    }
    if b.is_hazard_immune(mon) {
        return HR::cont(v);
    }
    let a = if count >= 2 {
        Ailment::Toxic
    } else {
        Ailment::Poison
    };
    let opts = AilmentOpts {
        source: Some(mon),
        allow_type_immunity_bypass: false,
        ..Default::default()
    };
    b.apply_ailment(mon, a, opts);
    HR::cont(v)
}

/// `ねがいごと_heal` (`:425`, ON_FIELD_DEACTIVATE): 自分の席のねがいごと解除時に heal 回復。
pub fn ねがいごと_heal(b: &mut Battle, c: &mut EventCtx, v: Field) -> HR<Field> {
    let mon = src(c);
    if !is_own_side_field(b, v, mon.seat(), SideField::Wish) {
        return HR::cont(v);
    }
    let heal = side_slot(b, mon.seat(), SideField::Wish).heal as i32;
    b.modify_hp(mon, HpDelta::Value(heal), None, HpReason::None);
    HR::cont(v)
}

/// `ねばねばネット_reduce_spe` (`:437`, ON_SWITCH_IN): すばやさ -1 (相手由来)。
pub fn ねばねばネット_reduce_spe(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = src(c);
    if b.is_hazard_immune(mon) {
        return HR::cont(v);
    }
    if b.is_floating(mon) {
        return HR::cont(v);
    }
    let foe = b.foe(mon);
    b.modify_stats(mon, &[(Stat::Spe, -1)], Some(foe), StatReason::None);
    HR::cont(v)
}

/// みらいよち / はめつのねがい 共通 (`:450`, `:613`)。
fn delayed_damage(b: &mut Battle, c: &EventCtx, v: Field, s: SideField) {
    let mon = src(c);
    if !is_own_side_field(b, v, mon.seat(), s) {
        return;
    }
    if !b.mon(mon).alive() {
        return;
    }
    let dmg = side_slot(b, mon.seat(), s).damage as i32;
    b.modify_hp(mon, HpDelta::Value(-dmg), None, HpReason::MoveDamage);
}

/// `はめつのねがい_damage` (`:450`, ON_FIELD_DEACTIVATE)。
pub fn はめつのねがい_damage(b: &mut Battle, c: &mut EventCtx, v: Field) -> HR<Field> {
    delayed_damage(b, c, v, SideField::DoomDesire);
    HR::cont(v)
}

/// `みらいよち_damage` (`:613`, ON_FIELD_DEACTIVATE)。
pub fn みらいよち_damage(b: &mut Battle, c: &mut EventCtx, v: Field) -> HR<Field> {
    delayed_damage(b, c, v, SideField::FutureSight);
    HR::cont(v)
}

/// `まきびし_damage` (`:510`, ON_SWITCH_IN): 1 層 1/8、2 層 1/6、3 層以上 1/4。
pub fn まきびし_damage(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    let mon = src(c);
    if b.is_hazard_immune(mon) {
        return HR::cont(v);
    }
    if b.is_floating(mon) {
        return HR::cont(v);
    }
    let r = match side_slot(b, mon.seat(), SideField::Spikes).count {
        1 => -1.0 / 8.0,
        2 => -1.0 / 6.0,
        _ => -1.0 / 4.0,
    };
    b.modify_hp(mon, HpDelta::Ratio(r), None, HpReason::None);
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;

    #[test]
    fn weather_ticks_and_ends() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        b.set_weather(Weather::Rain, 2);
        let me = active(&b, 0);
        let foe = foe_of(&b, 0);
        // 2P 側では進まない
        super::tick_weather(&mut b, &mut EventCtx::source(foe), ());
        assert_eq!(b.field_count(Field::Rain, None), 2);
        super::tick_weather(&mut b, &mut EventCtx::source(me), ());
        super::tick_weather(&mut b, &mut EventCtx::source(me), ());
        assert_eq!(b.raw_weather(), Weather::None);
    }

    #[test]
    fn rain_and_sun_power() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        b.set_weather(Weather::Rain, 5);
        let mut c = attack_ctx(&b, 0, Move::WaterGun);
        assert_eq!(super::あめ_power_modifier(&mut b, &mut c, 4096).value, 6144);
        let mut c = attack_ctx(&b, 0, Move::Ember);
        assert_eq!(super::あめ_power_modifier(&mut b, &mut c, 4096).value, 2048);
        assert_eq!(super::はれ_power_modifier(&mut b, &mut c, 4096).value, 6144);
    }

    #[test]
    fn sandstorm_chip_skips_rock() {
        let mut b = battle1(Species::Pikachu, Species::Geodude);
        b.set_weather(Weather::Sandstorm, 5);
        let me = active(&b, 0);
        let foe = foe_of(&b, 0);
        let max = b.mon(me).max_hp() as i32;
        super::すなあらし_turn_end(&mut b, &mut EventCtx::source(me), ());
        super::すなあらし_turn_end(&mut b, &mut EventCtx::source(foe), ());
        assert_eq!(b.mon(me).hp as i32, max - max / 16);
        assert_eq!(b.mon(foe).hp, b.mon(foe).max_hp());
    }

    #[test]
    fn screens_halve_and_crit_bypasses() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            super::リフレクター_reduce_damage(&mut b, &mut c, 4096).value,
            2048
        );
        assert_eq!(
            super::ひかりのかべ_reduce_damage(&mut b, &mut c, 4096).value,
            4096
        );
        c.critical = true;
        assert_eq!(
            super::リフレクター_reduce_damage(&mut b, &mut c, 4096).value,
            4096
        );
        // オーロラベールはリフレクターと重複しない
        c.critical = false;
        assert_eq!(
            super::オーロラベール_reduce_damage(&mut b, &mut c, 4096).value,
            2048
        );
        b.activate_side_field(1, SideField::Reflect, 5);
        assert_eq!(
            super::オーロラベール_reduce_damage(&mut b, &mut c, 4096).value,
            4096
        );
    }

    #[test]
    fn spikes_layers_and_stealth_rock() {
        let mut b = battle1(Species::Pikachu, Species::Charizard);
        let me = active(&b, 0);
        let max = b.mon(me).max_hp() as i32;
        b.activate_side_field(0, SideField::Spikes, 1);
        b.activate_side_field(0, SideField::Spikes, 1);
        super::まきびし_damage(&mut b, &mut EventCtx::source(me), ());
        assert_eq!(b.mon(me).hp as i32, max - (max as f64 / 6.0) as i32);
        // ひこうは浮いている
        let foe = foe_of(&b, 0);
        b.activate_side_field(1, SideField::Spikes, 1);
        super::まきびし_damage(&mut b, &mut EventCtx::source(foe), ());
        assert_eq!(b.mon(foe).hp, b.mon(foe).max_hp());
        // リザードン (ほのお/ひこう) にステロは 1/2
        let fmax = b.mon(foe).max_hp() as i32;
        super::ステルスロック_damage(&mut b, &mut EventCtx::source(foe), ());
        assert_eq!(b.mon(foe).hp as i32, fmax - fmax / 2);
    }

    #[test]
    fn toxic_spikes_absorbed_by_poison_type() {
        let mut b = battle1(Species::Pikachu, Species::Grimer);
        let me = active(&b, 0);
        let foe = foe_of(&b, 0);
        b.activate_side_field(0, SideField::ToxicSpikes, 1);
        b.activate_side_field(0, SideField::ToxicSpikes, 1);
        super::どくびし_apply_poison(&mut b, &mut EventCtx::source(me), ());
        assert_eq!(b.mon(me).ailment.id, Ailment::Toxic);
        b.activate_side_field(1, SideField::ToxicSpikes, 1);
        super::どくびし_apply_poison(&mut b, &mut EventCtx::source(foe), ());
        assert_eq!(b.field_count(Field::ToxicSpikes, Some(1)), 0);
        assert_eq!(b.mon(foe).ailment.id, Ailment::None);
    }

    #[test]
    fn wish_heals_only_own_side() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        let foe = foe_of(&b, 0);
        b.mon_mut(me).hp = 1;
        b.mon_mut(foe).hp = 1;
        b.activate_side_field(0, SideField::Wish, 1);
        b.activate_side_field(1, SideField::Wish, 2);
        b.sides[0].slots[SideField::Wish as usize].heal = 30;
        b.sides[1].slots[SideField::Wish as usize].heal = 20;
        b.tick_down_field(Field::Wish, Some(0));
        assert_eq!(b.mon(me).hp, 31);
        assert_eq!(b.mon(foe).hp, 1, "相手のねがいごとは巻き込まれない");
    }

    #[test]
    fn misty_terrain_prevents_and_logs() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        b.set_terrain(Terrain::MistyTerrain, 5);
        let foe = foe_of(&b, 0);
        let me = active(&b, 0);
        let o = AilmentOpts {
            source: Some(me),
            ..Default::default()
        };
        assert!(!b.apply_ailment(foe, Ailment::Burn, o));
        assert_eq!(*log_codes(&b).last().unwrap(), LogCode::AilmentPrevented);
    }

    #[test]
    fn mist_filters_foe_drops() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        let foe = foe_of(&b, 0);
        b.activate_side_field(1, SideField::Mist, 5);
        let d = b.modify_stats(foe, &[(Stat::Atk, -1)], Some(me), StatReason::None);
        assert!(d.is_empty());
        let d = b.modify_stats(foe, &[(Stat::Atk, -1)], Some(foe), StatReason::None);
        assert_eq!(d.as_slice(), &[(Stat::Atk, -1)]);
    }

    #[test]
    fn trick_room_and_tailwind_and_gravity() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        let mut c = EventCtx::source(me);
        assert_eq!(
            super::トリックルーム_reverse_spe(&mut b, &mut c, 10).value,
            -10
        );
        assert_eq!(super::おいかぜ_boost_spe(&mut b, &mut c, 10).value, 20);
        let mut a = attack_ctx(&b, 0, Move::Tackle);
        assert_eq!(
            super::じゅうりょく_modify_accuracy(&mut b, &mut a, Some(100)).value,
            Some(apply_fixed_modifier(100, 6840) as i32)
        );
        assert_eq!(
            super::じゅうりょく_modify_accuracy(&mut b, &mut a, None).value,
            None
        );
    }

    #[test]
    fn magic_room_disables_items_until_end() {
        let mut p = mon(Species::Pikachu, Move::Tackle);
        p.item = Item::Leftovers;
        let mut b = battle_with(p, mon(Species::Magikarp, Move::Tackle));
        let me = active(&b, 0);
        b.activate_global_field(GlobalField::MagicRoom, 1);
        assert_eq!(b.mon(me).item.name(), Item::None);
        b.tick_down_field(Field::MagicRoom, None);
        assert_eq!(b.mon(me).item.name(), Item::Leftovers);
    }
}
