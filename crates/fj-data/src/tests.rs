use crate::stats::*;
use crate::*;

#[test]
fn name_roundtrip_all_ids() {
    for s in Species::ALL {
        assert_eq!(Species::from_name(s.name()), Some(s));
        assert_eq!(s.data().id, s);
    }
    for m in Move::ALL {
        assert_eq!(Move::from_name(m.name()), Some(m));
        assert_eq!(m.data().id, m);
    }
    for a in Ability::ALL {
        assert_eq!(Ability::from_name(a.name()), Some(a));
    }
    for i in Item::ALL {
        assert_eq!(Item::from_name(i.name()), Some(i));
    }
    for h in HandlerFn::ALL {
        assert_eq!(HandlerFn::from_name(h.name()), Some(h));
    }
    assert_eq!(Move::from_name("存在しない技"), None);
}

#[test]
fn type_chart_samples() {
    assert_eq!(Type::Fire.effectiveness_against(Type::Grass), 2.0);
    assert_eq!(Type::Normal.effectiveness_against(Type::Ghost), 0.0);
    assert_eq!(
        type_effectiveness(Type::Ice, &[Type::Dragon, Type::Ground]),
        4.0
    );
    assert_eq!(type_effectiveness(Type::None, &[Type::Steel]), 1.0);
}

#[test]
fn species_and_move_samples() {
    let p = Species::from_name("フシギダネ").unwrap().data();
    assert_eq!(p.base, [45, 49, 49, 65, 65, 45]);
    assert_eq!(p.types, &[Type::Grass, Type::Poison]);
    assert_eq!(p.weight, 6.9);
    let m = Move::from_name("10まんボルト").unwrap().data();
    assert_eq!(
        (m.power, m.accuracy, m.type_),
        (Some(90), Some(100), Type::Electric)
    );
    assert!(m.has_flag(MoveFlag::SecondaryEffect));
}

#[test]
fn mega_api() {
    let zard = Species::from_name("リザードン").unwrap();
    let forms = mega::mega_forms(zard);
    assert_eq!(forms.len(), 2);
    for &(stone, mega) in forms {
        assert_eq!(mega::mega_base(mega), Some((zard, stone)));
        assert!(mega::is_mega(mega));
    }
    assert!(!mega::is_mega(zard));
}

#[test]
fn handler_decls_present() {
    let a = Ability::from_name("いかく").unwrap().data();
    assert!(a
        .handlers
        .iter()
        .any(|h| h.event == EventKind::Event(Event::OnSwitchIn)));
}

#[test]
fn stats_formula() {
    // ガブリアス A130, Lv50, 個体値31, 努力値32 (=252), いじっぱり
    let eff = chmp_to_legacy_effort(32);
    assert_eq!(eff, 252);
    assert_eq!(calc_stat(50, 130, 31, eff, 1.1), 200);
    assert_eq!(calc_hp(50, 108, 31, eff), 215);
    assert_eq!(calc_hp(50, 1, 31, eff), 1);
}

#[test]
fn mega_forms_by_name_bracket_and_regional() {
    use crate::mega::mega_forms_by_name;
    assert_eq!(mega_forms_by_name("シャリタツ(たれた)").len(), 1);
    assert_eq!(mega_forms_by_name("フラエッテ(えいえん)").len(), 1);
    assert!(mega_forms_by_name("ヤドラン(ガラル)").is_empty());
    assert!(mega_forms_by_name("ライチュウ(アローラ)").is_empty());
    assert_eq!(mega_forms_by_name("ヤドラン").len(), 1);
    assert!(mega_forms_by_name("フラエッテ").is_empty());
    assert!(mega_forms_by_name("リザードン(キョダイ)").is_empty());
}
