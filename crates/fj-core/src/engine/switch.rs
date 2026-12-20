//! 交代 (DESIGN §3.3, `core/switch_manager.py`)。所有: P2-D。

use arrayvec::ArrayVec;
use fj_data::{AbilityFlag, Volatile};

use crate::event::{ev, EffectRef, EventCtx, StatDelta};
use crate::log::{LogCode, LogSrc, Payload, ReasonStr};
use crate::state::{Battle, Interrupt, MonRef, Phase, Stat, Subject};

impl Battle {
    /// `Battle.run_switch(player, new, emit)` (`core/battle.py:1851`) / `run_switch_at` (`core/switch_manager.py:70-139`)。
    /// new_idx は team 添字。ハンドラ (ほえる/レッドカード等) からも呼ばれる。
    pub fn run_switch_at(&mut self, seat: u8, new_idx: u8, emit: bool) {
        let st = self.state_mut(seat);
        let fainted_switch = st.interrupt == Interrupt::Fainted;
        st.interrupt = Interrupt::None;
        let baton = st.baton_pass.take();
        let old = self.active(seat);

        if let Some(old) = old {
            self.switch_out(old);
        }

        self.switch_in(seat, new_idx);
        self.state_mut(seat).switched_in_by_faint = fainted_switch;
        let new = MonRef::new(seat, new_idx);

        if let Some(baton) = baton {
            // ランク引き継ぎ (直接代入)
            let mut inherited = StatDelta::new();
            if let Some(boosts) = baton.boosts {
                for s in Stat::ALL {
                    let v = boosts[s.idx()];
                    if v != self.mon(new).boosts[s.idx()] {
                        inherited.push((s, v));
                    }
                }
                self.mon_mut(new).boosts = boosts;
            }
            if !inherited.is_empty() {
                self.log(
                    LogSrc::Mon(new),
                    LogCode::StatChanged,
                    Payload::StatChange {
                        stats: inherited,
                        source: None,
                        reason: ReasonStr::Static("バトンタッチ"),
                    },
                );
            }
            // volatile 引き継ぎ (挿入順)
            for (v, init) in baton.volatiles {
                if v == Volatile::NoAbility
                    && (self.mon(new).ability.has_flag(AbilityFlag::Protected)
                        || self.is_ability_change_blocked(new))
                {
                    continue;
                }
                self.apply_volatile(new, v, init);
            }
        }

        if emit {
            self.process_events_after_switch(new);
        }
    }
    /// `_process_events_after_switch` (`:141-155`)。
    pub fn process_events_after_switch(&mut self, mon: MonRef) {
        self.emit::<ev::OnSwitchIn>(&mut EventCtx::source(mon), ());
        self.resolve_pending_interrupts(Interrupt::EjectpackOnAfterSwitch);
    }
    /// `resolve_pending_interrupts(ejectpack_flag)` (`:157-216`)。
    pub fn resolve_pending_interrupts(&mut self, flag: Interrupt) {
        let mut settled = false;
        while !settled {
            settled = true;
            if self
                .states
                .iter()
                .any(|s| s.interrupt == Interrupt::EjectpackRequested)
            {
                self.override_ejectpack_interrupt(flag);
                self.run_interrupt_switch(flag, true);
                settled = false;
            }
            if self
                .states
                .iter()
                .any(|s| s.interrupt == Interrupt::Emergency)
            {
                self.run_interrupt_switch(Interrupt::Emergency, true);
                settled = false;
            }
        }
    }
    /// `run_initial_switch` (`:218-232`)。
    pub fn run_initial_switch(&mut self) {
        for seat in 0..2u8 {
            let idx = self.state(seat).selected[0];
            self.switch_in(seat, idx);
        }
        self.emit_noctx::<ev::OnSwitchIn>((), false);
        self.override_ejectpack_interrupt(Interrupt::EjectpackOnStart);
    }
    /// `run_interrupt_switch(flag, each)` (`:234-295`)。
    pub fn run_interrupt_switch(&mut self, flag: Interrupt, each: bool) {
        let mut switched = [false; 2];

        for seat in 0..2u8 {
            if self.state(seat).interrupt != flag {
                continue;
            }
            if flag.requires_item_consumption() {
                let active = self.active(seat).expect("interrupt: active なし");
                if let Some(req) = flag.required_item_name() {
                    if self.mon(active).item.name() != req {
                        self.state_mut(seat).interrupt = Interrupt::None;
                        continue;
                    }
                }
                self.consume_item(active, true);
            }

            let st = self.state(seat);
            let cmd = if st.command_reserved() && st.next_command().is_some_and(|c| c.is_switch()) {
                self.state_mut(seat).pop_command().unwrap()
            } else {
                self.resolve_switch_command(Phase::Switch, seat)
            };
            self.run_switch_at(seat, cmd.index(), each);
            switched[seat as usize] = true;
        }

        if each {
            return;
        }

        // 交代した席の着地処理を素早さ順にまとめて実行
        for mon in self.resolve_speed_order() {
            if switched[mon.seat() as usize] {
                self.emit::<ev::OnSwitchIn>(&mut EventCtx::source(mon), ());
            }
        }
        self.resolve_pending_interrupts(Interrupt::EjectpackOnAfterSwitch);
    }
    /// `run_faint_switch` (`:297-358`)。
    pub fn run_faint_switch(&mut self) {
        self.run_faint_switch_depth(0);
    }

    fn run_faint_switch_depth(&mut self, depth: usize) {
        if self.judge_winner().is_some() {
            return;
        }
        if !self.has_interrupt() {
            for seat in 0..2u8 {
                let a = self.active(seat).expect("faint_switch: active なし");
                if self.mon(a).fainted() {
                    self.state_mut(seat).interrupt = Interrupt::Fainted;
                }
            }
        }
        let any_faint = self
            .states
            .iter()
            .any(|s| s.interrupt == Interrupt::Fainted);
        let any_emergency = self
            .states
            .iter()
            .any(|s| s.interrupt == Interrupt::Emergency);
        if !any_faint && !any_emergency {
            return;
        }
        let max_depth: usize = self.states.iter().map(|s| s.team.len()).sum();
        assert!(
            depth <= max_depth,
            "瀕死交代が進行していません。方策関数が有効な交代コマンドを返しているか確認してください。"
        );
        if any_faint {
            self.run_interrupt_switch(Interrupt::Fainted, false);
        }
        if any_emergency {
            self.run_interrupt_switch(Interrupt::Emergency, true);
        }
        self.run_faint_switch_depth(depth + 1);
    }
    /// `_switch_in` (`:360-373`)。
    pub fn switch_in(&mut self, seat: u8, idx: u8) {
        let st = self.state_mut(seat);
        st.active = Some(idx);
        st.has_switched = true;
        let mon = MonRef::new(seat, idx);
        self.mon_mut(mon).reset_on_switch_in();
        self.register_handlers_on_switch_in(mon);
        self.log(LogSrc::Mon(mon), LogCode::SwitchedIn, Payload::None);
    }
    /// `_switch_out` (`:375-400`)。
    pub fn switch_out(&mut self, mon: MonRef) {
        self.emit::<ev::OnSwitchOut>(&mut EventCtx::source(mon), ());
        self.switching_out = Some(mon);
        self.remove_all_volatiles(mon);
        self.switching_out = None;
        // reset_on_switch_out で特性が素の特性に戻る前に、実際に登録されていた特性を解除する
        self.unregister_handlers_on_switch_out(mon);
        self.mon_mut(mon).reset_on_switch_out();
        self.log(LogSrc::Mon(mon), LogCode::SwitchedOut, Payload::None);
    }
    /// `override_ejectpack_interrupt(flag)` (`:402-434`)。
    pub fn override_ejectpack_interrupt(&mut self, flag: Interrupt) {
        let requested: ArrayVec<u8, 2> = (0..2u8)
            .filter(|&s| self.state(s).interrupt == Interrupt::EjectpackRequested)
            .collect();
        if requested.len() <= 1 {
            for s in requested {
                self.state_mut(s).interrupt = flag;
            }
            return;
        }
        let mut decided = false;
        for mon in self.resolve_speed_order() {
            let st = self.state_mut(mon.seat());
            if st.interrupt != Interrupt::EjectpackRequested {
                continue;
            }
            if !decided {
                st.interrupt = flag;
                decided = true;
            } else {
                st.interrupt = Interrupt::None;
            }
        }
    }
    /// `_register_handlers_on_switch_in` (`:436-444`): ability → item → ailment。
    pub fn register_handlers_on_switch_in(&mut self, mon: MonRef) {
        let m = self.mon(mon);
        let (ab, ab_en) = (m.ability.id, m.ability.enabled());
        let (it, it_en) = (m.item.id, m.item.enabled());
        let (al, al_en) = (m.ailment.id, m.ailment.disabled.is_empty());
        let s = Subject::Mon(mon);
        self.register_effect(EffectRef::Ability(ab), ab_en, s);
        self.register_effect(EffectRef::Item(it), it_en, s);
        self.register_effect(EffectRef::Ailment(al), al_en, s);
    }
    /// `_unregister_handlers_on_switch_out` (`:446-454`)。
    pub fn unregister_handlers_on_switch_out(&mut self, mon: MonRef) {
        let m = self.mon(mon);
        let (ab, it, al) = (m.ability.id, m.item.id, m.ailment.id);
        let s = Subject::Mon(mon);
        self.unregister_effect(EffectRef::Ability(ab), s);
        self.unregister_effect(EffectRef::Item(it), s);
        self.unregister_effect(EffectRef::Ailment(al), s);
    }
}

#[cfg(test)]
mod tests {
    use super::super::turn::test_util::{mon, test_battle};
    use crate::state::Interrupt;

    #[test]
    fn override_ejectpack_single_requester() {
        let mut b = test_battle(vec![mon(100)], vec![mon(100)]);
        b.override_ejectpack_interrupt(Interrupt::EjectpackOnTurnEnd); // 誰も要求していない
        assert!(b.is_new_turn());
        b.states[1].interrupt = Interrupt::EjectpackRequested;
        b.override_ejectpack_interrupt(Interrupt::EjectpackOnTurnEnd);
        assert_eq!(b.states[1].interrupt, Interrupt::EjectpackOnTurnEnd);
        assert_eq!(b.states[0].interrupt, Interrupt::None);
    }

    #[test]
    fn faint_switch_returns_when_decided() {
        let mut b = test_battle(vec![mon(100)], vec![mon(0)]);
        // 控えなしで全滅 → judge_winner が決着させて交代は起きない
        b.run_faint_switch();
        assert_eq!(b.winner, Some(0));
        assert_eq!(b.states[1].interrupt, Interrupt::None);
    }

    #[test]
    fn interrupt_switch_skips_without_item() {
        // だっしゅつボタンを持っていなければフラグを下ろして交代しない (アイテム消費・方策呼び出しなし)
        let mut b = test_battle(vec![mon(100), mon(100)], vec![mon(100)]);
        b.states[0].interrupt = Interrupt::EjectButton;
        b.run_interrupt_switch(Interrupt::EjectButton, true);
        assert_eq!(b.states[0].interrupt, Interrupt::None);
        assert_eq!(b.states[0].active, Some(0));
    }
}
