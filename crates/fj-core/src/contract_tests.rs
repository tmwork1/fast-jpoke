//! 契約 (型・生成表) の整合性テスト。

use crate::event::{effect_handlers, EffectRef, EventId, HANDLER_META};
use crate::state::{Command, Interrupt, MonRef};
use fj_data::{Ability, EventKind, Item};

#[test]
fn event_id_from_kind() {
    for e in fj_data::Event::ALL {
        assert_eq!(EventId::from_event(e).name(), e.name());
        assert!(!EventId::from_event(e).is_domain());
    }
    for d in fj_data::DomainEvent::ALL {
        assert_eq!(EventId::from_kind(EventKind::Domain(d)).name(), d.name());
        assert!(EventId::from_domain(d).is_domain());
    }
}

#[test]
fn effect_handlers_match_meta_and_decls() {
    for a in Ability::ALL {
        let decls = a.data().handlers;
        let hs = effect_handlers(EffectRef::Ability(a));
        assert_eq!(decls.len(), hs.len());
        for (d, (ev, k)) in decls.iter().zip(hs) {
            let m = &HANDLER_META[k.0 as usize];
            assert_eq!(m.event, *ev);
            assert_eq!(EventId::from_kind(d.event), *ev);
            assert_eq!(m.func, d.func);
            assert_eq!(m.priority, d.priority);
        }
    }
}

#[test]
fn command_and_refs() {
    for c in [
        Command::Struggle,
        Command::Forced,
        Command::Switch(3),
        Command::Megaevol(0),
    ] {
        assert_eq!(Command::from_name(&c.name()), Some(c));
    }
    assert!(Command::Struggle.is_move() && !Command::Switch(0).is_move());
    let r = MonRef::new(1, 5);
    assert_eq!((r.seat(), r.idx()), (1, 5));
    assert_eq!(
        Interrupt::EjectButton.required_item(),
        Some(Item::EjectButton)
    );
    assert!(!Interrupt::EjectpackRequested.requires_item_consumption());
    assert_eq!(
        Interrupt::EjectpackRequested.required_item_name(),
        Some(Item::EjectPack)
    );
}
