//! 特性管理 (DESIGN §3.6, `core/ability_manager.py`, `core/battle.py:1348, 1904-1911`)。所有: P2-E。

use fj_data::{Ability, DisableReason};

use crate::event::{ev, EffectRef, EventCtx};
use crate::state::{AbilityState, Battle, MonRef, Subject};

impl Battle {
    /// `_register_ability_handlers` (`core/ability_manager.py:44-50`)。
    pub fn register_ability_handlers(&mut self, mon: MonRef) {
        let a = &self.mon(mon).ability;
        let (id, enabled) = (a.id, a.enabled());
        self.register_effect(EffectRef::Ability(id), enabled, Subject::Mon(mon));
    }

    /// `_unregister_ability_handlers` (`:52-58`)。
    pub fn unregister_ability_handlers(&mut self, mon: MonRef) {
        let id = self.mon(mon).ability.id;
        self.unregister_effect(EffectRef::Ability(id), Subject::Mon(mon));
    }

    /// `is_change_blocked` (`:60-70`)。
    pub fn is_ability_change_blocked(&mut self, mon: MonRef) -> bool {
        self.emit::<ev::OnCheckAbilityDisable>(&mut EventCtx::source(mon), false)
    }

    /// `change_ability` (`:72-101`, `core/battle.py:1348`): DISABLED→unregister→差替→register→ENABLED。
    pub fn change_ability(&mut self, mon: MonRef, a: Ability) {
        if self.mon(mon).ability.id == a {
            return;
        }
        if self.is_ability_change_blocked(mon) {
            return;
        }
        let mut ctx = EventCtx::source(mon);
        let is_active = self.is_active(mon);
        if is_active {
            self.emit::<ev::OnAbilityDisabled>(&mut ctx, ());
            self.unregister_ability_handlers(mon);
        }
        let mut st = AbilityState::new(a);
        st.revealed = true;
        self.mon_mut(mon).ability = st;
        if is_active {
            self.register_ability_handlers(mon);
            self.emit::<ev::OnAbilityEnabled>(&mut ctx, ());
        }
    }

    /// `swap_ability` (`:103-128`)。
    pub fn swap_ability(&mut self, m1: MonRef, m2: MonRef) {
        if self.is_ability_change_blocked(m1) || self.is_ability_change_blocked(m2) {
            return;
        }
        let a1 = self.mon(m1).ability.id;
        let a2 = self.mon(m2).ability.id;
        self.emit_noctx::<ev::OnAbilityDisabled>((), false);
        for (mon, ab) in [(m1, a2), (m2, a1)] {
            self.unregister_ability_handlers(mon);
            self.mon_mut(mon).ability = AbilityState::new(ab);
            self.register_ability_handlers(mon);
        }
        self.emit_noctx::<ev::OnAbilityEnabled>((), false);
    }

    /// `add_disabled_reason` (`:130-149`)。
    pub fn add_ability_disabled_reason(&mut self, mon: MonRef, r: DisableReason) -> bool {
        let mut ctx = EventCtx::source(mon);
        if self.emit::<ev::OnCheckAbilityDisable>(&mut ctx, false) {
            return false;
        }
        let ab = &mut self.mon_mut(mon).ability;
        let was = ab.enabled();
        ab.disabled.insert(r);
        let is = ab.enabled();
        if was && !is {
            self.emit::<ev::OnAbilityDisabled>(&mut ctx, ());
            return true;
        }
        false
    }

    /// `remove_disabled_reason` (`:151-`)。
    pub fn remove_ability_disabled_reason(&mut self, mon: MonRef, r: DisableReason) -> bool {
        let ab = &mut self.mon_mut(mon).ability;
        let was = ab.enabled();
        ab.disabled.remove(r);
        let is = ab.enabled();
        if !was && is {
            self.emit::<ev::OnAbilityEnabled>(&mut EventCtx::source(mon), ());
            return true;
        }
        false
    }
}
