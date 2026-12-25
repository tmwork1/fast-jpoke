//! P2-B 単体テスト: Registry on/off、emit の順序・stop・snapshot・validity・値連鎖。
//! 合成ハンドラ (`emit_core` に渡すクロージャ) と手組みの最小 Battle で検証する。

use std::cell::RefCell;

use arrayvec::ArrayVec;
use fj_data::{
    Ability, DisableReason, GlobalField, HandlerSource, Nature, Role, Side, SideField, Species,
    Terrain, Type, Weather,
};

use crate::event::ctx::{CtxRoles, EventCtx};
use crate::event::gen_events::{ev, EventId};
use crate::event::gen_handlers::{HandlerKey, HANDLER_META};
use crate::event::registry::{EffectRef, Entry, Registry};
use crate::event::value::HR;
use crate::event::EventSig;
use crate::log::LogSink;
use crate::state::*;

fn mon(spe: u16) -> Pokemon {
    Pokemon {
        species: Species::Bulbasaur,
        base: [0; 6],
        gender: Gender::default(),
        nature: Nature::Serious,
        level: 50,
        ivs: [31; 6],
        evs: [0; 6],
        stats: [100, 100, 100, 100, 100, spe],
        tera_type: Type::None,
        is_terastallized: false,
        ability: AbilityState::default(),
        base_ability: Ability::None,
        item: ItemState::default(),
        moves: ArrayVec::new(),
        revealed: false,
        hp: 100,
        ailment: AilmentState::default(),
        volatiles: ArrayVec::new(),
        boosts: [0; 8],
        last_move: None,
        selected_move: None,
        pp_consumed_move: None,
        mem_turn: Default::default(),
        mem_switch: Default::default(),
        mem_battle: Default::default(),
    }
}

fn player(spes: &[u16]) -> PlayerState {
    PlayerState {
        team: spes.iter().map(|&s| mon(s)).collect(),
        selected: ArrayVec::new(),
        active: Some(0),
        reserved: ArrayVec::new(),
        last_available: ArrayVec::new(),
        required_command_type: None,
        interrupt: Interrupt::None,
        has_switched: false,
        switched_in_by_faint: false,
        baton_pass: None,
        last_move_succeeded: None,
        ally_fainted_turn: None,
        total_fainted_count: 0,
    }
}

/// 席 0: team [spe0, 50]、席 1: team [spe1]。両席とも team[0] が active。
fn battle(spe0: u16, spe1: u16) -> Battle {
    Battle {
        seed: 0,
        reseed_count: 0,
        rng: LazyRandom::Seeded(0),
        decision_rng: LazyRandom::Seeded(1),
        turn: 1,
        phase: Phase::default(),
        winner: None,
        n_selected: 1,
        states: [player(&[spe0, 50]), player(&[spe1])],
        weather: WeatherField::new(Weather::None),
        terrain: TerrainField::new(Terrain::None),
        global: GlobalFields::default(),
        sides: [SideFields::default(), SideFields::default()],
        reg: Registry::default(),
        opt: BattleOption {
            mega_evolution: false,
            terastal: false,
            critical_mode: CriticalMode::default(),
            damage_roll: DamageRoll::default(),
            accuracy_fix_threshold: None,
            effect_chance_threshold: None,
            double_battle: false,
            open_sheet: false,
            likely_events: false,
        },
        test: TestOption::default(),
        policies: Default::default(),
        obs_stub: Default::default(),
        obs_estimates: Default::default(),
        late_field_activation: false,
        last_used_move: None,
        round_used_turn: None,
        echoed_voice_power: 40,
        echoed_voice_last_turn: None,
        fusion_bolt_used_turn: None,
        fusion_flare_used_turn: None,
        tc: Default::default(),
        mx: Default::default(),
        dmg: Default::default(),
        switching_out: None,
        computing_speed: 0,
        observer: None,
        from_observation: false,
        use_command_snapshot: false,
        log: LogSink::default(),
        unsupported: false,
        chance: None,
        event_key: None,
        suppress_berry_consumed: false,
    }
}

const A: MonRef = MonRef::new(0, 0);
const A2: MonRef = MonRef::new(0, 1);
const B: MonRef = MonRef::new(1, 0);

/// 条件に合う HandlerKey を全て返す (データの実メタを使う)。
fn keys(ev: EventId, f: impl Fn(&crate::event::HandlerMeta) -> bool) -> Vec<HandlerKey> {
    HANDLER_META
        .iter()
        .enumerate()
        .filter(|(_, m)| m.event == ev && f(m))
        .map(|(i, _)| HandlerKey(i as u16))
        .collect()
}

/// source:self、主体照合あり、発生源判定なし (field/volatile) の ON_TURN_END キー。
fn plain_turn_end_keys() -> Vec<HandlerKey> {
    keys(EventId::OnTurnEnd, |m| {
        matches!(m.source, HandlerSource::Field | HandlerSource::Volatile)
            && m.role == Role::Source
            && m.side == Side::SelfSide
            && !m.skip_subject_check
            && !m.once
    })
}

fn spe(b: &mut Battle, m: MonRef) -> i32 {
    b.mon(m).stats[5] as i32
}

type Log = RefCell<Vec<(HandlerKey, Option<MonRef>)>>;

/// ON_TURN_END を ctx なしで発火し、呼ばれた (key, ctx.source) を記録する。
fn run_turn_end(
    b: &mut Battle,
    stop_if_winner: bool,
    mut hook: impl FnMut(&mut Battle, HandlerKey) -> bool,
) -> Vec<(HandlerKey, Option<MonRef>)> {
    let log: Log = RefCell::new(vec![]);
    b.emit_core::<ev::OnTurnEnd>(
        None,
        (),
        stop_if_winner,
        |k, b, c, v| {
            log.borrow_mut().push((k, c.source));
            if hook(b, k) {
                HR::stop(v)
            } else {
                HR::cont(v)
            }
        },
        Battle::build_ctx,
        spe,
    );
    log.into_inner()
}

#[test]
fn registry_on_off_equality() {
    let mut r = Registry::default();
    let k = HandlerKey(0);
    let k2 = HandlerKey(1);
    let e = EventId::OnSwitchIn;
    r.on(e, k, Subject::Mon(A));
    r.on(e, k, Subject::Mon(A)); // 重複登録も保持
    r.on(e, k, Subject::Mon(B));
    r.on(e, k2, Subject::Mon(A));
    r.on(e, k, Subject::Seat(0)); // Seat(0) と Mon(A) は別物
    r.on(EventId::OnTurnEnd, k, Subject::Mon(A));
    assert_eq!(r.ev_count[e as usize], 5);
    r.off(e, k, Subject::Mon(A)); // 等価な全エントリ
    let left: Vec<_> = r.entries.iter().map(|x| (x.ev, x.key, x.subject)).collect();
    assert_eq!(
        left,
        vec![
            (e, k, Subject::Mon(B)),
            (e, k2, Subject::Mon(A)),
            (e, k, Subject::Seat(0)),
            (EventId::OnTurnEnd, k, Subject::Mon(A)),
        ]
    );
    assert_eq!(r.ev_count[e as usize], 3);
    r.off(EventId::OnHit, k, Subject::Mon(A)); // 未登録イベントは no-op
    assert_eq!(r.entries.len(), 4);
    assert!(r.has_any(EventId::OnTurnEnd) && !r.has_any(EventId::OnHit));
}

#[test]
fn register_unregister_effect() {
    let mut b = battle(100, 100);
    let a = Ability::ALL
        .into_iter()
        .find(|&a| crate::event::effect_handlers(EffectRef::Ability(a)).len() >= 2)
        .unwrap();
    let eff = EffectRef::Ability(a);
    b.register_effect(eff, false, Subject::Mon(A)); // 無効なら登録しない
    assert!(b.reg.entries.is_empty());
    b.register_effect(eff, true, Subject::Mon(A));
    b.register_effect(eff, true, Subject::Mon(B));
    let hs = crate::event::effect_handlers(eff);
    let got: Vec<_> = b.reg.entries[..hs.len()]
        .iter()
        .map(|e| (e.ev, e.key))
        .collect();
    assert_eq!(got, hs.to_vec());
    b.unregister_effect(eff, Subject::Mon(A));
    assert!(b.reg.entries.iter().all(|e| e.subject == Subject::Mon(B)));
    assert_eq!(b.reg.entries.len(), hs.len());
}

#[test]
fn shared_handler_off_removes_other_effect_entry() {
    // DESIGN §2.2: 等価な Handler を共有する 2 効果 → 片方の解除で両方のエントリが消える。
    let mut b = battle(100, 100);
    let (x, y, key) = fj_data::Volatile::ALL
        .into_iter()
        .flat_map(|x| fj_data::Volatile::ALL.into_iter().map(move |y| (x, y)))
        .filter(|(x, y)| x != y)
        .find_map(|(x, y)| {
            let hx = crate::event::effect_handlers(EffectRef::Volatile(x));
            let hy = crate::event::effect_handlers(EffectRef::Volatile(y));
            hx.iter().find(|h| hy.contains(h)).map(|h| (x, y, h.1))
        })
        .expect("共有ハンドラを持つ volatile の組");
    b.register_effect(EffectRef::Volatile(x), true, Subject::Mon(A));
    b.register_effect(EffectRef::Volatile(y), true, Subject::Mon(A));
    b.unregister_effect(EffectRef::Volatile(x), Subject::Mon(A));
    assert!(b.reg.entries.iter().all(|e| e.key != key));
}

#[test]
fn emit_fast_path_without_handlers() {
    let mut b = battle(100, 100);
    // 登録なし: calc_effective_speed 等 (他ストリーム未実装) に触れずに値を返す。
    b.emit_noctx::<ev::OnTurnEnd>((), true);
    let mut c = EventCtx::source(A);
    assert_eq!(b.emit::<ev::OnCalcSpeed>(&mut c, 123), 123);
    // データ上ハンドラが無いイベントは定数で false。
    assert!(!EventId::OnBeforeAction.has_handlers());
    assert!(EventId::OnTurnEnd.has_handlers());
}

#[test]
fn emit_sort_priority_speed_stable() {
    let ks = plain_turn_end_keys();
    let mut by_prio: Vec<(i16, HandlerKey)> = ks.iter().map(|&k| (k.meta().priority, k)).collect();
    by_prio.sort();
    let (lo, hi) = (by_prio[0].1, by_prio.last().unwrap().1);
    assert!(
        lo.meta().priority < hi.meta().priority,
        "優先度の異なるキーが必要"
    );
    // 同優先度の 2 キー
    let same: Vec<HandlerKey> = ks
        .iter()
        .copied()
        .filter(|k| k.meta().priority == hi.meta().priority)
        .collect();
    let (s1, s2) = (same[0], *same.get(1).unwrap_or(&same[0]));

    let mut b = battle(80, 120); // B の方が速い
    let e = EventId::OnTurnEnd;
    b.reg.on(e, hi, Subject::Seat(0));
    b.reg.on(e, s2, Subject::Seat(1));
    b.reg.on(e, s1, Subject::Seat(0));
    b.reg.on(e, lo, Subject::Seat(0)); // 低優先度 (小さい) が先
    let got = run_turn_end(&mut b, false, |_, _| false);
    // 期待: lo(A) → 同優先度は速い B → 遅い A 同士は登録順 (hi, s1)
    assert_eq!(
        got,
        vec![(lo, Some(A)), (s2, Some(B)), (hi, Some(A)), (s1, Some(A))]
    );

    // 同速は登録順 (RNG を使わない)
    let mut b = battle(100, 100);
    b.reg.on(e, s1, Subject::Seat(1));
    b.reg.on(e, s2, Subject::Seat(0));
    let got = run_turn_end(&mut b, false, |_, _| false);
    assert_eq!(got, vec![(s1, Some(B)), (s2, Some(A))]);
}

#[test]
fn emit_domain_keeps_registration_order_and_chains_value() {
    let ks = keys(EventId::OnCalcSpeed, |m| {
        m.role == Role::Source && m.side == Side::SelfSide
    });
    let (k1, k2) = (ks[0], ks[1]);
    let mut b = battle(100, 100);
    let e = EventId::OnCalcSpeed;
    b.reg.on(e, k2, Subject::Mon(A));
    b.reg.on(e, k1, Subject::Mon(A));
    b.reg.on(e, k1, Subject::Mon(B)); // 主体不一致 → 不実行
    let mut c = EventCtx::source(A);
    let order = RefCell::new(vec![]);
    let v = b.emit_core::<ev::OnCalcSpeed>(
        Some(&mut c),
        10,
        false,
        |k, _, c, v| {
            order.borrow_mut().push(k);
            c.dry_run = true; // ctx は全ハンドラで共有・呼び出し元に見える
            HR::cont(if k == k2 { v * 2 } else { v + 1 })
        },
        |_, _| unreachable!(),
        |_, _| panic!("domain はソートしない"),
    );
    assert_eq!(v, 21);
    assert_eq!(order.into_inner(), vec![k2, k1]);
    assert!(c.dry_run);
}

#[test]
fn emit_stop_and_stop_if_winner() {
    let ks = plain_turn_end_keys();
    let k = ks[0];
    let e = EventId::OnTurnEnd;
    let mut b = battle(100, 100);
    for _ in 0..3 {
        b.reg.on(e, k, Subject::Seat(0));
    }
    let mut n = 0;
    let got = run_turn_end(&mut b, false, |_, _| {
        n += 1;
        n == 2
    });
    assert_eq!(got.len(), 2);

    let mut got_n = 0;
    let got = run_turn_end(&mut b, true, |b, _| {
        got_n += 1;
        b.winner = Some(0);
        false
    });
    assert_eq!(got.len(), 1);
    b.winner = None;
    assert_eq!(
        run_turn_end(&mut b, false, |b, _| {
            b.winner = Some(1);
            false
        })
        .len(),
        3
    );
}

#[test]
fn emit_snapshot_semantics() {
    let ks = plain_turn_end_keys();
    let k = ks[0];
    let k_other = *ks.iter().find(|&&x| x != k).unwrap();
    let e = EventId::OnTurnEnd;
    let mut b = battle(100, 100);
    b.reg.on(e, k, Subject::Seat(0));
    b.reg.on(e, k_other, Subject::Seat(0));
    let mut first = true;
    let got = run_turn_end(&mut b, false, |b, key| {
        if first {
            first = false;
            assert_eq!(key, k);
            b.reg.off(e, k_other, Subject::Seat(0)); // 解除されても同じ emit 内では実行
            b.reg.on(e, k, Subject::Seat(1)); // 登録されても実行されない
        }
        false
    });
    assert_eq!(got, vec![(k, Some(A)), (k_other, Some(A))]);
    assert_eq!(b.reg.entries.len(), 2);
}

#[test]
fn validity_checks() {
    let e = EventId::OnTurnEnd;
    let k = plain_turn_end_keys()[0];
    // 1. 瀕死の主体はスキップ
    let mut b = battle(100, 100);
    b.reg.on(e, k, Subject::Seat(0));
    b.reg.on(e, k, Subject::Seat(1));
    b.states[0].team[0].hp = 0;
    let got = run_turn_end(&mut b, false, |_, _| false);
    assert_eq!(got, vec![(k, Some(B))]);

    // 2. 控えの Mon 主体 (ctx なし: build_ctx で source=控え) — 照合は通るが foe 解決は None
    let foe_keys = keys(e, |m| {
        matches!(m.source, HandlerSource::Field | HandlerSource::Volatile)
            && m.side == Side::Foe
            && m.role == Role::Source
            && !m.skip_subject_check
    });
    let ctx = EventCtx::source(A2);
    assert_eq!(ctx.resolve_role(&b, Role::Source, Side::Foe), None);
    assert_eq!(ctx.resolve_role(&b, Role::Source, Side::SelfSide), Some(A2));
    assert_eq!(
        EventCtx::target(A).resolve_role(&b, Role::Target, Side::Foe),
        Some(B)
    );
    if let Some(&fk) = foe_keys.first() {
        // foe 側ハンドラ: ctx.source = foe(subject)
        let mut b = battle(100, 100);
        b.reg.on(e, fk, Subject::Seat(0));
        let ent = Entry {
            ev: e,
            key: fk,
            subject: Subject::Seat(0),
        };
        assert_eq!(b.build_ctx(&ent).source, Some(B));
        let got = run_turn_end(&mut b, false, |_, _| false);
        assert_eq!(got, vec![(fk, Some(B))]);
    }

    // 3. 特性ハンドラ: 無効化理由 (ignored 以外) があればスキップ
    let ak = keys(e, |m| {
        m.source == HandlerSource::Ability
            && m.role == Role::Source
            && m.side == Side::SelfSide
            && !m.skip_subject_check
            && m.ignored_reasons == 0
    })[0];
    let mut b = battle(100, 100);
    b.reg.on(e, ak, Subject::Mon(A));
    assert_eq!(run_turn_end(&mut b, false, |_, _| false).len(), 1);
    b.mon_mut(A).ability.disabled.insert(DisableReason::ALL[0]);
    assert_eq!(run_turn_end(&mut b, false, |_, _| false).len(), 0);
}

#[test]
fn check_supported_uses_ported_table() {
    let b = battle(100, 100);
    // 効果なし (Ability/Item None, 技なし) のチームは常に supported。
    assert!(b.check_supported(0));
    let mut b = battle(100, 100);
    // 特性ハンドラは全移植済み (Phase 3)。未移植が残っている場合のみ検査する。
    let Some(a) = Ability::ALL.into_iter().find(|&a| {
        crate::event::effect_handlers(EffectRef::Ability(a))
            .iter()
            .any(|&(_, k)| !crate::event::gen_dispatch::is_ported(k))
    }) else {
        return;
    };
    b.states[1].team[0].ability.id = a;
    assert!(b.check_supported(0) && !b.check_supported(1));
    let _ = (
        GlobalField::COUNT,
        SideField::COUNT,
        <ev::OnTurnEnd as EventSig>::ID,
    );
}
