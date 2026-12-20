//! `handlers/item.py`: 英字始まりのハンドラと、行をまたぐ共通ヘルパ (H-it 所有。初期版は指揮者, docs/PHASE3.md)。
//!
//! 行ファイル (a.rs 等) から使うヘルパは `pub(super)` (gen_core の移植済み判定は `pub fn` だけを拾う)。

use std::sync::OnceLock;

use crate::handlers::prelude::*;
use fj_data::Nature;

/// `announce_item_triggered` (`handlers/item.py:50`)。
pub fn announce_item_triggered(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _announce_item_triggered(b, c.source.expect("announce_item_triggered: source が無い"));
    HR::cont(v)
}

/// `_announce_item_triggered` (`:54`): `item.revealed = True` + ITEM_TRIGGERED (`item.name`)。
pub fn _announce_item_triggered(b: &mut Battle, mon: MonRef) {
    let m = b.mon_mut(mon);
    m.item.revealed = true;
    let item = m.item.name();
    b.log(
        LogSrc::Mon(mon),
        LogCode::ItemTriggered,
        Payload::Item {
            item,
            reason: ReasonStr::Empty,
        },
    );
}

/// `_announce_and_consume_item` (`:61`)。
pub(super) fn _announce_and_consume_item(b: &mut Battle, mon: MonRef, track_loss: bool) {
    _announce_item_triggered(b, mon);
    b.consume_item(mon, track_loss);
}

/// `_reset_negative_ranks` (`:65`): マイナスのランクを 0 に戻し STAT_CHANGED (ON_MODIFY_STAT を経由しない)。
/// 共通化候補 (くろいきり等も使う)。
pub(super) fn _reset_negative_ranks(b: &mut Battle, mon: MonRef, reason: &'static str) -> bool {
    let m = b.mon_mut(mon);
    let changed: StatDelta = Stat::ALL
        .iter()
        .filter(|s| m.boosts[s.idx()] < 0)
        .map(|&s| (s, -m.boosts[s.idx()]))
        .collect();
    if changed.is_empty() {
        return false;
    }
    for &(s, _) in &changed {
        m.boosts[s.idx()] = 0;
    }
    b.log(
        LogSrc::Mon(mon),
        LogCode::StatChanged,
        Payload::StatChange {
            stats: changed,
            source: None,
            reason: ReasonStr::Static(reason),
        },
    );
    true
}

/// `mega_prevent_item_change` (`:90`, ON_CHECK_ITEM_CHANGE): 対応種族 (メガ前後) が持つメガストーンは変更不可。
/// MEGA_STONES は fj-data の `SpeciesData.megas` / `mega_base` (同じ表から生成) で引く。
pub fn mega_prevent_item_change(b: &mut Battle, c: &mut EventCtx, v: bool) -> HR<bool> {
    let Some(t) = c.target else {
        return HR::cont(v);
    };
    let m = b.mon(t);
    let stone = m.item.name();
    if stone == Item::None {
        return HR::cont(v);
    }
    let d = m.name().data();
    let base_match = d.megas.iter().any(|&(i, _)| i == stone);
    let mega_match = matches!(d.mega_base, Some((_, i)) if i == stone);
    if base_match || mega_match {
        return HR::stop(false);
    }
    HR::cont(v)
}

/// `_modify_power_by_type` (`:105`)。
pub(super) fn _modify_power_by_type(c: &AttackCtx, v: i32, ty: Type, modifier: i64) -> HR<i32> {
    if c.mv.ty == ty {
        return HR::cont(apply_fixed_modifier(v as i64, modifier) as i32);
    }
    HR::cont(v)
}

/// `_modify_super_effective_damage` (`:113`): タイプ半減きのみ (ON_CALC_DAMAGE_MODIFIER)。
pub(super) fn _modify_super_effective_damage(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: i32,
    ty: Type,
    modifier: f64,
    super_effective_only: bool,
) -> HR<i32> {
    if c.mv.ty != ty {
        return HR::cont(v);
    }
    let d = c.defender.expect("半減きのみ: defender が無い");
    if b.is_nervous(d) {
        return HR::cont(v);
    }
    let m = b.calc_def_type_modifier(c);
    let triggers = if super_effective_only {
        m > 4096
    } else {
        m > 0
    };
    let mut v = v;
    if triggers {
        let applied = if is_ripen(b, d) {
            modifier * modifier
        } else {
            modifier
        };
        v = (v as f64 * applied) as i32;
        _announce_and_consume_item(b, d, true);
    }
    HR::cont(v)
}

/// `_resolve_field_count` (`:144`, ON_MODIFY_DURATION)。
pub(super) fn _resolve_field_count(
    v: (Field, i32),
    fields: &[Field],
    add: i32,
) -> HR<(Field, i32)> {
    if fields.contains(&v.0) {
        return HR::cont((v.0, v.1 + add));
    }
    HR::cont(v)
}

/// `_terrain_seed_boost` (`:152`): 対応フィールドならランク +1 して消費 (消費済みなら何もしない)。
pub(super) fn _terrain_seed_boost(
    b: &mut Battle,
    c: &EventCtx,
    terrain: Terrain,
    stat: Stat,
    item: Item,
) {
    let mon = c.source.expect("シード: source が無い");
    if !b.mon(mon).has_item(Some(item), false) {
        return;
    }
    if b.terrain() == terrain {
        let changes = b.modify_stats(mon, &[(stat, 1)], None, StatReason::None);
        if !changes.is_empty() {
            _announce_and_consume_item(b, mon, true);
        }
    }
}

/// `_apply_contact_item_chip` (`:178`)。
pub(super) fn _apply_contact_item_chip(b: &mut Battle, c: &mut AttackCtx, ratio: f64) -> bool {
    if b.is_contact_reaction(c) {
        let v = b.modify_hp(c.attacker, HpDelta::Ratio(-ratio), None, HpReason::None);
        if v != 0 {
            add_hits_taken(b, c.attacker);
        }
        return v != 0;
    }
    false
}

/// `ctx.attacker.hits_taken += 1`。
pub(super) fn add_hits_taken(b: &mut Battle, mon: MonRef) {
    let h = &mut b.mon_mut(mon).mem_turn.hits_taken;
    *h = h.saturating_add(1);
}

/// `_gluttony_denominator` (`:197`)。
pub(super) fn _gluttony_denominator(b: &Battle, mon: MonRef, denominator: i32) -> i32 {
    if denominator == 4 && b.mon(mon).ability.name() == Ability::Gluttony {
        return 2;
    }
    denominator
}

/// `is_ripen` (`:209`)。共通化候補 (ability.py / move_status.py も使う)。
pub(super) fn is_ripen(b: &Battle, mon: MonRef) -> bool {
    b.mon(mon).ability.name() == Ability::Ripen
}

/// きのみの回復量指定 (`berry_heal_amount` の r / v)。
#[derive(Clone, Copy)]
pub(super) enum BerryHeal {
    Ratio(f64),
    Value(i32),
}

/// `berry_heal_amount` (`:213`)。共通化候補。
pub(super) fn berry_heal_amount(b: &Battle, mon: MonRef, h: BerryHeal) -> i32 {
    let mut amount = match h {
        BerryHeal::Ratio(r) => ((b.mon(mon).max_hp() as f64 * r) as i32).max(1),
        BerryHeal::Value(v) => v,
    };
    if is_ripen(b, mon) {
        amount *= 2;
    }
    amount
}

/// `_heal_berry` (`:230`, ON_HP_CHANGED)。
pub(super) fn _heal_berry(
    b: &mut Battle,
    c: &mut EventCtx,
    v: i32,
    denominator: i32,
    heal: BerryHeal,
    confuse_natures: &[Nature],
) -> HR<i32> {
    let mon = c.target.expect("_heal_berry: target が無い");
    let denominator = _gluttony_denominator(b, mon, denominator);
    let max_hp = b.mon(mon).max_hp() as i32;
    let forced = v >= max_hp;
    if !forced {
        if c.hp_reason == HpReason::SelfAttack {
            return HR::cont(v);
        }
        if b.is_nervous(mon) {
            return HR::cont(v);
        }
    }
    if forced || b.mon(mon).hp as i32 * denominator <= max_hp {
        let amount = berry_heal_amount(b, mon, heal);
        let healed = b.modify_hp(mon, HpDelta::Value(amount), None, HpReason::None);
        if forced || healed != 0 {
            _announce_and_consume_item(b, mon, true);
            if confuse_natures.contains(&b.mon(mon).nature) {
                b.apply_confusion(Some(mon), Some(mon));
            }
        }
    }
    HR::cont(v)
}

/// `_apply_ailment_from_item` (`:263`)。
pub(super) fn _apply_ailment_from_item(b: &mut Battle, c: &EventCtx, a: Ailment) {
    let mon = c.source.expect("_apply_ailment_from_item: source が無い");
    let opts = AilmentOpts {
        source: Some(mon),
        ..Default::default()
    };
    if b.apply_ailment(mon, a, opts) {
        _announce_item_triggered(b, mon);
    }
}

/// `_cure_ailment_berry` (`:270`)。`names` 空 = 任意の状態異常。
pub(super) fn _cure_ailment_berry(b: &mut Battle, c: &EventCtx, names: &[Ailment]) {
    let mon = c.source.expect("_cure_ailment_berry: source が無い");
    let a = &b.mon(mon).ailment;
    let condition = if names.is_empty() {
        a.is_active()
    } else {
        names.contains(&a.name())
    };
    if condition && b.remove_ailment(mon) {
        _announce_and_consume_item(b, mon, true);
    }
}

/// `_cure_ailment_berry_on_apply` (`:281`, ON_APPLY_AILMENT)。
pub(super) fn _cure_ailment_berry_on_apply(
    b: &mut Battle,
    c: &EventCtx,
    v: Ailment,
    names: &[Ailment],
) {
    let mon = c
        .target
        .expect("_cure_ailment_berry_on_apply: target が無い");
    if (names.is_empty() || names.contains(&v)) && b.remove_ailment(mon) {
        _announce_and_consume_item(b, mon, true);
    }
}

/// `_cure_ailment_and_confusion` (`:294`)。
pub(super) fn _cure_ailment_and_confusion(b: &mut Battle, mon: MonRef) -> bool {
    let cured_ailment = b.mon(mon).ailment.is_active() && b.remove_ailment(mon);
    let cured_confusion = b.mon(mon).has_volatile(Volatile::Confusion)
        && b.remove_volatile(mon, Volatile::Confusion, ReasonStr::Empty);
    cured_ailment || cured_confusion
}

/// `_boost_on_quarter_hp` (`:307`, ON_HP_CHANGED)。
pub(super) fn _boost_on_quarter_hp(
    b: &mut Battle,
    c: &mut EventCtx,
    v: i32,
    stat: Stat,
    amount: i8,
) -> HR<i32> {
    let mon = c.target.expect("_boost_on_quarter_hp: target が無い");
    let max_hp = b.mon(mon).max_hp() as i32;
    let forced = v >= max_hp;
    let denominator = _gluttony_denominator(b, mon, 4);
    if !forced {
        if c.hp_reason == HpReason::SelfAttack {
            return HR::cont(v);
        }
        if b.is_nervous(mon) {
            return HR::cont(v);
        }
        if b.mon(mon).hp as i32 * denominator > max_hp {
            return HR::cont(v);
        }
    }
    let boost = if is_ripen(b, mon) { amount * 2 } else { amount };
    if !b
        .modify_stats(mon, &[(stat, boost)], None, StatReason::None)
        .is_empty()
    {
        _announce_and_consume_item(b, mon, true);
    }
    HR::cont(v)
}

/// `_boost_on_attack_category` (`:337`, ON_DAMAGE_HIT)。
pub(super) fn _boost_on_attack_category(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
    category: MoveCategory,
    stat: Stat,
    amount: i8,
) -> HR<PyVal> {
    let mon = c
        .defender
        .expect("_boost_on_attack_category: defender が無い");
    if is_sheer_force_blocked(b, c) {
        return HR::cont(v);
    }
    if b.is_nervous(mon) {
        return HR::cont(v);
    }
    if c.mv.category == category {
        let boost = if is_ripen(b, mon) { amount * 2 } else { amount };
        if !b
            .modify_stats(mon, &[(stat, boost)], Some(mon), StatReason::None)
            .is_empty()
        {
            _announce_and_consume_item(b, mon, true);
        }
    }
    HR::cont(v)
}

/// `_retaliate_on_category` (`:371`, ON_DAMAGE_HIT)。
pub(super) fn _retaliate_on_category(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
    category: MoveCategory,
) -> HR<PyVal> {
    let mon = c.defender.expect("_retaliate_on_category: defender が無い");
    if b.is_nervous(mon) {
        return HR::cont(v);
    }
    if c.mv.category == category {
        let r = if is_ripen(b, mon) {
            -1.0 / 4.0
        } else {
            -1.0 / 8.0
        };
        if b.modify_hp(c.attacker, HpDelta::Ratio(r), None, HpReason::None) != 0 {
            add_hits_taken(b, c.attacker);
            _announce_and_consume_item(b, mon, true);
        }
    }
    HR::cont(v)
}

/// `_dedicated_item_form_change` (`:399`)。
pub(super) fn _dedicated_item_form_change(
    b: &mut Battle,
    c: &EventCtx,
    base_form: Species,
    origin_form: Species,
) {
    if let Some(mon) = c.source {
        if b.mon(mon).name() == base_form {
            b.mon_mut(mon)
                .set_form(origin_form, crate::state::HpPolicy::KeepAbsolute);
        }
    }
}

/// `_dedicated_item_modify_power` (`:409`): 専用道具 ×1.2。
pub(super) fn _dedicated_item_modify_power(
    b: &Battle,
    c: &AttackCtx,
    v: i32,
    allowed_names: &[Species],
    allowed_types: &[Type],
) -> HR<i32> {
    if allowed_names.contains(&b.mon(c.attacker).name()) && allowed_types.contains(&c.mv.ty) {
        return HR::cont(apply_fixed_modifier(v as i64, 4915) as i32);
    }
    HR::cont(v)
}

/// `_dedicated_item_prevent_item_change` (`:420`): 名前が prefix で始まる種族が持つ間は変更不可。
pub(super) fn _dedicated_item_prevent_item_change(
    b: &Battle,
    c: &EventCtx,
    v: bool,
    name_prefix: &str,
) -> HR<bool> {
    if let Some(t) = c.target {
        if b.mon(t).name().name().starts_with(name_prefix) {
            return HR::stop(false);
        }
    }
    HR::cont(v)
}

/// `_dedicated_item_prevent_transfer_to_base_form` (`:430`)。
pub(super) fn _dedicated_item_prevent_transfer_to_base_form(
    b: &Battle,
    c: &EventCtx,
    v: bool,
    base_form: Species,
) -> HR<bool> {
    if let Some(t) = c.target {
        if b.mon(t).name() == base_form {
            return HR::stop(false);
        }
    }
    HR::cont(v)
}

/// `_boost_stat_on_type_hit` (`:438`, ON_DAMAGE_HIT)。
pub(super) fn _boost_stat_on_type_hit(
    b: &mut Battle,
    c: &mut AttackCtx,
    v: PyVal,
    ty: Type,
    st: &[(Stat, i8)],
) -> HR<PyVal> {
    let mon = c
        .defender
        .expect("_boost_stat_on_type_hit: defender が無い");
    if c.mv.ty == ty && !b.modify_stats(mon, st, None, StatReason::None).is_empty() {
        _announce_and_consume_item(b, mon, true);
    }
    HR::cont(v)
}

/// `_HAS_EVOLUTION` (`:24`): いずれかの種族の進化前として登録されている種族。
pub(super) fn has_evolution(sp: Species) -> bool {
    static SET: OnceLock<Vec<bool>> = OnceLock::new();
    let set = SET.get_or_init(|| {
        let mut v = vec![false; Species::ALL.len()];
        for s in Species::ALL.iter() {
            if let Some(p) = s.data().pre_evolution {
                v[p as usize] = true;
            }
        }
        v
    });
    set[sp as usize]
}

/// `himeri_pp_restore_cap` (`:1655`)。共通化候補 (むしくい等)。
pub(super) fn himeri_pp_restore_cap(b: &Battle, mon: MonRef) -> u32 {
    if is_ripen(b, mon) {
        20
    } else {
        10
    }
}

/// `himeri_select_move_to_restore` (`:1659`): 戻り値はスロット添字。共通化候補。
pub(super) fn himeri_select_move_to_restore(b: &Battle, mon: MonRef) -> Option<u8> {
    let m = b.mon(mon);
    if let Some(i) = m.pp_consumed_move.and_then(|mv| m.find_move(mv)) {
        if m.moves[i as usize].pp == 0 {
            return Some(i);
        }
    }
    m.moves.iter().position(|s| s.pp == 0).map(|i| i as u8)
}

/// 実行中技の pp 書き込み (engine `set_active_move_pp` が非公開のため。共通化候補)。
pub(super) fn set_active_move_pp(b: &mut Battle, mv: &mut ActiveMove, pp: u32) {
    match mv.slot {
        Some((o, i)) => b.mon_mut(o).moves[i as usize].pp = pp.min(u8::MAX as u32) as u8,
        None => mv.temp_pp = pp,
    }
}

/// `flinch_on_hit_10pct` の対象外 (`_INNATE_FLINCH_MOVES`, `:588`)。jpoke に無い技名 (未実装技) は除外。
const _INNATE_FLINCH_MOVES: &[&str] = &[
    "3ぼんのや",
    "アイアンヘッド",
    "あくのはどう",
    "いびき",
    "いわなだれ",
    "エアスラッシュ",
    "おどろかす",
    "かみつく",
    "かみなりのキバ",
    "こおりのキバ",
    "ゴッドバード",
    "しねんのずつき",
    "じんつうりき",
    "ずつき",
    "たきのぼり",
    "たつまき",
    "つららおとし",
    "ドラゴンダイブ",
    "ねこだまし",
    "はやてがえし",
    "ひょうざんおろし",
    "びりびりちくちく",
    "ふみつけ",
    "ほのおのキバ",
    "もえあがるいかり",
];

/// `flinch_on_hit_10pct` (`:599`, ON_DAMAGE_HIT): おうじゃのしるし・するどいキバ。
/// [R] 条件を満たせば (chance に関わらず) `random()` を 1 回。
pub fn flinch_on_hit_10pct(b: &mut Battle, c: &mut AttackCtx, v: PyVal) -> HR<PyVal> {
    let Some(def) = c.defender else {
        return HR::cont(v);
    };
    if c.mv.is_attack()
        && !c.mv.has_flag(MoveFlag::Ohko)
        && !_INNATE_FLINCH_MOVES.contains(&c.mv.id.name())
    {
        let chance = b.resolve_secondary_chance(c, 0.1, AtkRole::Defender);
        if b.rng().random() < chance {
            let init = VolatileInit {
                source: Some(c.attacker),
                ..Default::default()
            };
            b.apply_volatile(def, Volatile::Flinch, init);
        }
    }
    HR::cont(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::test_util::*;

    #[test]
    fn evolution_table() {
        assert!(has_evolution(Species::Pichu));
        assert!(!has_evolution(Species::Raichu));
    }

    #[test]
    fn reset_negative_ranks_logs_once() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let me = active(&b, 0);
        assert!(!_reset_negative_ranks(&mut b, me, "x"));
        b.mon_mut(me).boosts[Stat::Atk.idx()] = -2;
        b.mon_mut(me).boosts[Stat::Spe.idx()] = 1;
        assert!(_reset_negative_ranks(&mut b, me, "x"));
        assert_eq!(b.mon(me).boosts[Stat::Atk.idx()], 0);
        assert_eq!(b.mon(me).boosts[Stat::Spe.idx()], 1);
    }

    #[test]
    fn king_rock_flinch_forced() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        b.test.secondary_chance = Some(1.0);
        let mut c = attack_ctx(&b, 0, Move::Tackle);
        flinch_on_hit_10pct(&mut b, &mut c, PyVal::Int(1));
        assert!(b.mon(foe_of(&b, 0)).has_volatile(Volatile::Flinch));
    }
}
