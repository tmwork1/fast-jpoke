//! 特性・持ち物で技が無効になるかの問い合わせ (盤面を変えない)。
//!
//! 無効にする特性の表は持たず、2 体だけの作業用の盤面でエンジンのハンドラ (ON_TRY_MOVE_1 / ON_BEFORE_APPLY_MOVE /
//! ON_CHECK_FLOATING) をそのまま動かす。場に出ていない個体どうしでも調べられる。登場時の効果は起こさない。

use arrayvec::ArrayVec;
use fj_data::{Ability, Event, EventKind, HandlerDecl, Move, MoveFlag, Type};

use crate::event::{ev, AttackCtx, EffectRef, EventCtx};
use crate::handlers::ability::かがくへんかガス_disable_foe_ability;
use crate::state::{ActiveMove, Battle, BattleOption, MonRef, Pokemon, Subject};

fn listens(handlers: &[HandlerDecl], events: &[Event]) -> bool {
    handlers
        .iter()
        .any(|h| events.iter().any(|&e| h.event == EventKind::Event(e)))
}

fn may_float(mon: &Pokemon) -> bool {
    let on = [Event::OnCheckFloating];
    listens(mon.ability.name().data().handlers, &on)
        || listens(mon.item.name().data().handlers, &on)
}

/// a (席 0) と d (席 1) だけの盤面。特性・持ち物のハンドラだけを登録する。
fn duel(a: &Pokemon, d: &Pokemon) -> (Battle, MonRef, MonRef) {
    let team = |m: &Pokemon| -> ArrayVec<Pokemon, 6> {
        let mut m = m.clone();
        m.hp = m.hp.max(1); // ひんしだとハンドラが動かない
        [m].into_iter().collect()
    };
    let mut b = Battle::new([team(a), team(d)], 0, 1, BattleOption::default());
    for st in b.states.iter_mut() {
        st.selected.clear();
        st.selected.push(0);
        st.active = Some(0);
    }
    let (ma, md) = (b.active(0).unwrap(), b.active(1).unwrap());
    for m in [ma, md] {
        b.register_ability_handlers(m);
        let item = &b.mon(m).item;
        let (id, on) = (item.id, item.enabled());
        b.register_effect(EffectRef::Item(id), on, Subject::Mon(m));
    }
    (b, ma, md)
}

/// 地面から浮いているか (ひこうタイプ・特性・持ち物。場の効果と一時状態は見ない)。
pub fn floats(mon: &Pokemon) -> bool {
    if !may_float(mon) {
        return mon.types().contains(&Type::Flying);
    }
    let (mut b, m, _) = duel(mon, mon);
    b.is_floating(m)
}

/// att が dfn に使う技 mv が、dfn の特性・持ち物で無効になるか (相性による無効は含まない)。技のタイプは元のタイプで見る。
/// 残り HP で決まる優先度の上昇 (はやてのつばさ) は att の今の HP で見る。
/// att のかたやぶり系・かがくへんかガス、特性を無視する技、dfn のとくせいガードを含む。
pub fn move_nullified(att: &Pokemon, dfn: &Pokemon, mv: Move) -> bool {
    let md = mv.data();
    let ground = md.type_ == Type::Ground && may_float(dfn);
    if !ground
        && !listens(
            dfn.ability.name().data().handlers,
            &[Event::OnTryMove1, Event::OnBeforeApplyMove],
        )
    {
        return false;
    }
    let (mut b, a, d) = duel(att, dfn);
    if b.mon(a).ability.name() == Ability::NeutralizingGas {
        let _ = かがくへんかガス_disable_foe_ability(&mut b, &mut EventCtx::source(a), ());
    }
    let mut c = AttackCtx::new(a, Some(d), ActiveMove::temp(mv, false));
    // 技自身のハンドラは、特性を無視する技のものだけ使う (ほかの技の成否は特性と関係がない)
    let ignores = md.flags & MoveFlag::IgnoreAbility.bit() != 0;
    if ignores {
        b.register_effect(EffectRef::Move(mv), true, Subject::Mon(a));
    }
    b.emit::<ev::OnSetupMove>(&mut c, ());
    if ignores {
        b.unregister_effect(EffectRef::Move(mv), Subject::Mon(a));
    }
    (ground && b.is_floating(d))
        || !b.emit::<ev::OnTryMove1>(&mut c, true)
        || !b.emit::<ev::OnBeforeApplyMove>(&mut c, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::PokemonBuild;
    use fj_data::{Item, Move as M, Species};

    fn mon(ab: &str, item: &str) -> Pokemon {
        let mut b = PokemonBuild::new(Species::from_name("カビゴン").unwrap());
        b.ability = Ability::from_name(ab).unwrap();
        b.item = Item::from_name(item).unwrap_or(Item::None);
        Pokemon::new(&b)
    }

    fn hit(own: &str, foe: &str, item: &str, mv: &str) -> bool {
        !move_nullified(&mon(own, ""), &mon(foe, item), M::from_name(mv).unwrap())
    }

    #[test]
    fn abilities_block_moves() {
        for (ab, mv) in [
            ("どしょく", "じしん"),
            ("ふゆう", "じしん"),
            ("うなぎのぼり", "じしん"),
            ("こんがりボディ", "かえんほうしゃ"),
            ("ちょすい", "なみのり"),
            ("ぼうおん", "ハイパーボイス"),
            ("ぼうだん", "はどうだん"),
            ("かぜのり", "ねっぷう"),
            ("ふしぎなまもり", "じしん"),
            ("じょおうのいげん", "しんそく"),
        ] {
            assert!(!hit("めんえき", ab, "", mv), "{ab}");
            assert!(hit("めんえき", ab, "", "かわらわり"), "{ab}");
            assert!(hit("かたやぶり", ab, "", mv), "{ab}");
            assert!(hit("かがくへんかガス", ab, "", mv), "{ab}");
            assert!(!hit("かたやぶり", ab, "とくせいガード", mv), "{ab}");
        }
        assert!(hit("めんえき", "ふしぎなまもり", "", "メテオドライブ"));
        assert!(hit("めんえき", "めんえき", "", "じしん"));
    }

    #[test]
    fn raised_priority_is_blocked() {
        let foe = mon("じょおうのいげん", "");
        let mut own = mon("はやてのつばさ", "");
        let fly = M::from_name("つばさでうつ").unwrap();
        assert!(move_nullified(&own, &foe, fly));
        own.hp -= 1;
        assert!(!move_nullified(&own, &foe, fly));
        assert!(!hit(
            "ヒーリングシフト",
            "じょおうのいげん",
            "",
            "ドレインパンチ"
        ));
    }

    #[test]
    fn balloon_and_iron_ball() {
        for own in ["めんえき", "かたやぶり", "かがくへんかガス"] {
            assert!(!hit(own, "めんえき", "ふうせん", "じしん"));
        }
        assert!(hit("めんえき", "めんえき", "ふうせん", "なみのり"));
        assert!(hit("めんえき", "ふゆう", "くろいてっきゅう", "じしん"));
        assert!(floats(&mon("めんえき", "ふうせん")) && floats(&mon("ふゆう", "")));
        assert!(!floats(&mon("めんえき", "")) && !floats(&mon("ふゆう", "くろいてっきゅう")));
    }
}
