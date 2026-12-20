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

// ---- Phase 4 契約 (PHASE4_5 §2.4) -------------------------------------------

mod phase4 {
    use std::sync::Arc;

    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;
    use crate::state::{AbilityState, Command, CommandType, ItemState, Phase, SwitchPolicy};

    fn fp(b: &Battle) -> (u32, u32, u32) {
        let mut r = b.rng.clone();
        (b.seed, b.reseed_count, r.get().random().to_bits() as u32)
    }

    /// branch_nth(k) == k 回 branch した後の branch。親は変えない。
    #[test]
    fn branch_nth_matches_sequential_branch() {
        let b = battle1(Species::Pikachu, Species::Magikarp);
        let mut seq = b.clone();
        let mut kids = Vec::new();
        for _ in 0..5 {
            kids.push(seq.branch());
        }
        for (k, kid) in kids.iter().enumerate() {
            let nth = b.branch_nth(k as u32);
            assert_eq!(fp(&nth), fp(kid));
            assert!(nth.log.entries().is_empty());
        }
        assert_eq!(b.reseed_count, 0);
        let mut adv = b.clone();
        adv.advance_reseed(5);
        assert_eq!(adv.reseed_count, seq.reseed_count);
        assert_eq!(fp(&adv.branch()), fp(&seq.branch()));
    }

    /// try_step: 不正コマンドは盤面を変えずに Err (席 0 から検証)。
    #[test]
    fn try_step_rejects_invalid_command() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        b.states[1].required_command_type = Some(CommandType::Switch);
        let turn = b.turn;
        let e = b
            .try_step([Command::Move(0), Command::Move(0)])
            .unwrap_err();
        assert_eq!((e.seat, e.cmd), (1, Command::Move(0)));
        assert_eq!(b.turn, turn);
        b.states[0].required_command_type = Some(CommandType::Switch);
        assert_eq!(
            b.try_step([Command::Move(0), Command::Move(0)])
                .unwrap_err()
                .seat,
            0
        );
        b.states[0].required_command_type = None;
        b.states[1].required_command_type = None;
        b.try_step([Command::Move(0), Command::Move(0)]).unwrap();
        assert_eq!(b.turn, turn + 1);
    }

    /// ExternalPolicy は &mut Battle を受け取り、本物の decision_rng を進められる。
    #[test]
    fn external_policy_gets_mut_battle() {
        let mut b = battle3(&[Species::Pikachu, Species::Eevee], &[Species::Magikarp]);
        b.policies[0] = SwitchPolicy::External(Arc::new(|b: &mut Battle, s: u8| {
            let cmds = b.state(s).last_available.clone();
            let i = b.decision_rng().choice_index(cmds.len());
            cmds[i]
        }));
        let mut r = b.decision_rng().clone();
        b.step_auto();
        r.choice_index(b.states[0].last_available.len());
        assert_eq!(b.decision_rng().state(), r.state());
    }

    /// with_observation: 観測で消費した decision_rng を本体へ書き戻す。build_observation 単体は複製。
    #[test]
    fn observation_shares_decision_rng_and_stub() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        b.phase = Phase::Action;
        let before = b.decision_rng().state();
        let mut obs = b.build_observation(0);
        obs.decision_rng().random();
        assert_eq!(b.decision_rng().state(), before);
        let x = b.with_observation(0, |o| o.decision_rng().random());
        let mut r = b.clone();
        r.decision_rng = crate::state::LazyRandom::Seeded(crate::pyhash::decision_seed(r.seed));
        assert_eq!(r.decision_rng().random(), x);
        assert_ne!(b.decision_rng().state(), before);
        // 代役方策の差し替え
        assert!(matches!(obs.policies[1], SwitchPolicy::FirstLegal));
        b.obs_stub[0] = SwitchPolicy::FallbackCopy;
        let obs = b.build_observation(0);
        assert!(matches!(obs.policies[1], SwitchPolicy::FallbackCopy));
        // 観測からの観測は素の複製 (mask なし・decision_rng 複製)
        let mut obs2 = obs.clone().build_observation(0);
        assert!(obs2.from_observation);
        obs2.decision_rng().random();
    }

    /// replace_item_raw / replace_ability_raw: 場の個体はハンドラを付け替える。
    #[test]
    fn replace_raw_swaps_handlers() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        let m = active(&b, 0);
        let mut it = ItemState::new(Item::Leftovers);
        it.revealed = false;
        b.replace_item_raw(m, it, true);
        assert_eq!(b.mon(m).item.id, Item::Leftovers);
        assert!(!b.mon(m).item.revealed);
        let hp = b.mon(m).hp;
        b.mon_mut(m).hp = hp / 2;
        b.step([Command::Move(0), Command::Move(0)]);
        assert!(b.mon(m).hp > hp / 2, "たべのこしが発動する");
        let mut a = AbilityState::new(Ability::Intimidate);
        a.revealed = false;
        b.replace_ability_raw(m, a, true);
        assert_eq!(b.mon(m).ability.id, Ability::Intimidate);
    }

    /// event_logs(None) は現在のターン (jpoke get_event_logs)。
    #[test]
    fn event_logs_none_is_current_turn() {
        let mut b = battle1(Species::Pikachu, Species::Magikarp);
        b.step([Command::Move(0), Command::Move(0)]);
        assert!(!b.event_logs(None).is_empty());
        assert!(b.event_logs(None).iter().all(|l| l.turn == b.turn));
        assert!(b.log.entries().iter().any(|l| l.turn == 0));
    }
}
