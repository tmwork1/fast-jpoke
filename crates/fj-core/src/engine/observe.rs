//! 観測構築 (DESIGN §9.2, `core/observation_builder.py`)。所有: P2-D。
//!
//! jpoke の方策 (`choose_command`) は本体ではなく `build_observation` の結果を受け取り、そこで
//! `available_commands` を計算する (`core/command_manager.py:214-218`)。相手の未公開特性
//! (ありじごく・かげふみ・じりょく) は観測ではハンドラ登録ごと消えるため、本体では交代不可でも
//! 観測では交代コマンドが合法になり、本体はそのまま交代を実行する (実行時の再検査は無い)。

use fj_data::{Ability, Event, EventKind, HandlerDecl, Nature, Side};

use crate::event::EffectRef;
use crate::state::{
    AbilityState, Battle, CmdList, CommandType, HpPolicy, ItemState, MonRef, Phase, Subject,
};

/// 観測で消えると自席の合法手計算 (`available_action_commands_at`) に影響しうるハンドラか:
/// ON_CHECK_TRAPPED / ON_MODIFY_COMMAND_OPTIONS で相手側 (foe) を主体にするもの。
fn affects_foe_legality(decls: &[HandlerDecl]) -> bool {
    decls.iter().any(|d| {
        matches!(
            d.event,
            EventKind::Event(Event::OnCheckTrapped | Event::OnModifyCommandOptions)
        ) && (d.side == Side::Foe || d.skip_subject_check)
    })
}

impl Battle {
    /// `build_observation(observer)` (`core/battle.py:659-688`, `core/observation_builder.py:15-78`)。
    /// clone → 相手席を mask (`_mask` `:95-125`) → `use_command_snapshot=true`、`from_observation=true`。
    /// 既に観測由来 (`from_observation`, 探索 sim) の盤面なら素の `copy(false)` (jpoke `:686-687`。
    /// rng・decision_rng とも複製、mask なし)。
    ///
    /// - **decision_rng の共有**: jpoke は観測の `decision_random` を本体と同一オブジェクトにする。fj の観測は
    ///   複製を持つので、方策が観測上で decision_rng を消費し本体にも反映させたいときは `with_observation`
    ///   を使う (終了時に本体へ書き戻す)。`build_observation` 単体は複製のまま (本体は進まない)。
    /// - **相手席の代役**: `self.obs_stub[seat]` (jpoke `observer.make_opponent_stub()`, 既定 `FirstLegal`
    ///   = `Player()`)。差し替えは `obs_stub` に代入する。
    /// - `copy_logs=false` 相当 (全文ログの有効状態は維持して空)。
    pub fn build_observation(&mut self, seat: u8) -> Battle {
        let mut new = self.copy(false);
        new.log.seq = 0;
        new.log.last_code = None;
        if let Some(e) = new.log.entries.as_mut() {
            e.clear();
        }
        if self.from_observation {
            return new;
        }
        new.observer = Some(seat);
        new.use_command_snapshot = true;
        let opp = 1 - seat;
        new.mask_seat(opp);
        new.policies[opp as usize] = self.obs_stub[seat as usize].clone();
        new.from_observation = true;
        new
    }

    /// 観測を作って `f` に渡し、観測で消費した `decision_rng` を本体へ書き戻す (jpoke の decision_random
    /// 共有の再現, PHASE4_5 §1.5)。本体が既に観測由来なら共有しない (jpoke も素の copy = 複製)。
    ///
    /// 観測から `branch` した子は reseed されるので本体には影響しない (jpoke と同じ)。
    pub fn with_observation<R>(&mut self, seat: u8, f: impl FnOnce(&mut Battle) -> R) -> R {
        let shared = !self.from_observation;
        let mut obs = self.build_observation(seat);
        let r = f(&mut obs);
        if shared {
            self.decision_rng = obs.decision_rng;
        }
        r
    }

    /// `_mask(battle, seat)` (`core/observation_builder.py:95-125`)。
    fn mask_seat(&mut self, seat: u8) {
        let active = self.state(seat).active;
        let n = self.state(seat).team.len() as u8;
        // 場のポケモンの技の新旧添字 (OBSERVED_MOVE_INDEXES[active])。
        let mut active_map: [Option<u8>; 4] = [None; 4];
        for i in 0..n {
            let is_active = active == Some(i);
            let map = self.mask_pokemon(MonRef::new(seat, i), is_active);
            if is_active {
                active_map = map;
            }
        }
        let st = self.state_mut(seat);
        let team = &st.team;
        let sel: arrayvec::ArrayVec<u8, 6> = st
            .selected
            .iter()
            .copied()
            .filter(|&i| team[i as usize].revealed)
            .collect();
        st.selected = sel;
        if self.phase == Phase::Selection {
            return;
        }
        self.mask_command(seat, active_map);
    }

    /// `_mask_pokemon` (`:128-158`)。戻り値は技の新旧添字表 (旧 → 新)。
    fn mask_pokemon(&mut self, mon: MonRef, is_active: bool) -> [Option<u8>; 4] {
        let open_sheet = self.opt.open_sheet;
        let m = self.mon_mut(mon);
        // 性格は再計算せず差し替え、set_evs の 1 回で再計算 (keep_ratio)。
        m.nature = Nature::Serious;
        m.set_evs([0; 6], HpPolicy::KeepRatio);
        if !m.is_terastallized && !open_sheet {
            m.tera_type = m.base_types()[0];
        }
        self.mask_ability(mon, is_active);
        self.mask_item(mon, is_active);
        self.mask_moves(mon)
    }

    /// `_mask_ability` (`:161-200`)。
    fn mask_ability(&mut self, mon: MonRef, is_active: bool) {
        let m = self.mon_mut(mon);
        if m.species.data().abilities.len() <= 1 {
            return;
        }
        if !(m.ability.id == m.base_ability && m.ability.revealed) {
            m.base_ability = Ability::None;
        }
        if !m.ability.revealed {
            let mut a = AbilityState::new(Ability::None);
            a.revealed = false;
            self.replace_ability_raw(mon, a, is_active);
        }
    }

    /// `_mask_item` (`:203-221`)。
    fn mask_item(&mut self, mon: MonRef, is_active: bool) {
        if self.mon(mon).item.revealed {
            return;
        }
        let mut it = ItemState::new(fj_data::Item::None);
        it.revealed = false;
        self.replace_item_raw(mon, it, is_active);
    }

    /// `mon.item = Item(x)` の生代入 + ハンドラ付替え (jpoke: `is_active` なら旧 item の
    /// `unregister_handlers` → 代入 → 新 item の `register_handlers` (enabled のときだけ))。ログ・イベントなし。
    /// 観測マスク (`_mask_item` `core/observation_builder.py:203-221`) と bot `fill_from_belief`
    /// (`party/sim_eval.py:411-417`) が共用。`is_active` は呼び出し側が判定する (fill_from_belief は
    /// `get_active` 例外時に None 扱いのため)。
    pub fn replace_item_raw(&mut self, mon: MonRef, item: ItemState, is_active: bool) {
        if is_active {
            let id = self.mon(mon).item.id;
            self.unregister_effect(EffectRef::Item(id), Subject::Mon(mon));
        }
        let (id, enabled) = (item.id, item.enabled());
        self.mon_mut(mon).item = item;
        if is_active {
            self.register_effect(EffectRef::Item(id), enabled, Subject::Mon(mon));
        }
    }

    /// `mon.ability = Ability(x)` の生代入 + ハンドラ付替え (`replace_item_raw` の特性版。
    /// `_mask_ability` `:161-200` / `fill_from_belief` `party/sim_eval.py:418-425`)。`base_ability` は触らない。
    pub fn replace_ability_raw(&mut self, mon: MonRef, ability: AbilityState, is_active: bool) {
        if is_active {
            self.unregister_ability_handlers(mon);
        }
        self.mon_mut(mon).ability = ability;
        if is_active {
            self.register_ability_handlers(mon);
        }
    }

    /// `_mask_move` (`:224-252`): 公開済みの技だけに絞る。
    fn mask_moves(&mut self, mon: MonRef) -> [Option<u8>; 4] {
        let m = self.mon_mut(mon);
        let mut map = [None; 4];
        let mut k = 0u8;
        for (i, s) in m.moves.iter().enumerate() {
            if s.revealed {
                map[i] = Some(k);
                k += 1;
            }
        }
        m.moves.retain(|s| s.revealed);
        if let Some(p) = m.mem_switch.pre_transform_moves.as_mut() {
            p.retain(|s| s.revealed);
        }
        map
    }

    /// `_mask_command` (`:255-305`)。
    fn mask_command(&mut self, seat: u8, map: [Option<u8>; 4]) {
        let phase = self.phase;
        let second = self.is_second_actor(seat) == Some(true);
        let st = self.state_mut(seat);
        st.reserved.clear();
        st.required_command_type = match phase {
            Phase::Action => Some(CommandType::Any),
            Phase::Switch => {
                let alive = st.active.is_some_and(|a| st.team[a as usize].alive());
                (second && alive).then_some(CommandType::Move)
            }
            _ => None,
        };
        let has_moves = st
            .active
            .is_some_and(|a| !st.team[a as usize].moves.is_empty());
        let mut cmds = CmdList::new();
        for &c in &st.last_available {
            let idx = c.index();
            if c.is_switch() {
                if st.team[idx as usize].revealed {
                    cmds.push(c);
                }
                continue;
            }
            if !has_moves {
                continue;
            }
            if let Some(Some(n)) = map.get(idx as usize) {
                cmds.push(c.change_index(*n));
            }
        }
        if let Some(t) = st.required_command_type {
            if t != CommandType::Any {
                cmds.retain(|c| c.is_type(Some(t)));
            }
        }
        st.last_available = cmds;
    }

    /// 相手の場のポケモンの未公開特性・持ち物が観測で消えると、自席の合法手が本体と変わりうるか。
    /// 偽なら観測上の自席の合法手は本体の `last_available` と同一 (観測構築を省ける)。
    pub(crate) fn observation_may_change_legality(&self, seat: u8) -> bool {
        let Some(o) = self.active(1 - seat) else {
            return false;
        };
        let m = self.mon(o);
        (!m.ability.revealed
            && m.species.data().abilities.len() > 1
            && affects_foe_legality(m.ability.id.data().handlers))
            || (!m.item.revealed && affects_foe_legality(m.item.id.data().handlers))
    }

    /// 方策が見る自席の合法手 (jpoke: `build_observation` 上の `available_commands`)。
    /// 本体と変わりえない局面 (大半) は観測を作らず `last_available` を返す。
    pub(crate) fn policy_commands(&mut self, seat: u8) -> CmdList {
        if self.from_observation || !self.observation_may_change_legality(seat) {
            return self.state(seat).last_available.clone();
        }
        let mut obs = self.build_observation(seat);
        obs.available_commands(seat)
    }
}

#[cfg(test)]
mod tests {
    use crate::handlers::prelude::*;
    use crate::handlers::test_util::*;
    use crate::state::{Command, Phase};

    fn trapper_battle(a: Ability) -> Battle {
        let mut p1 = mon(Species::Dugtrio, Move::Tackle);
        p1.ability = a;
        let t0 = [
            mon(Species::Magnezone, Move::Tackle),
            mon(Species::Pikachu, Move::Tackle),
        ];
        let t1 = [p1, mon(Species::Magikarp, Move::Tackle)];
        battle_teams(&t0, &t1)
    }

    /// ありじごく (未公開): 本体では交代不可、観測では交代可。
    #[test]
    fn hidden_arena_trap_is_masked_in_observation() {
        let mut b = trapper_battle(Ability::ArenaTrap);
        b.phase = Phase::Action;
        let real = b.available_commands(0);
        assert!(!real.iter().any(|c| c.is_switch()));
        b.states[0].last_available = real;
        assert!(b.observation_may_change_legality(0));
        let obs = b.policy_commands(0);
        assert!(obs.contains(&Command::Switch(1)));
        // 本体は変更されない
        assert_eq!(b.mon(active(&b, 1)).ability.id, Ability::ArenaTrap);
    }

    /// 公開済みなら観測でも交代不可 (観測は作らない)。
    #[test]
    fn revealed_trapper_keeps_trapping() {
        let mut b = trapper_battle(Ability::ArenaTrap);
        b.phase = Phase::Action;
        let o = active(&b, 1);
        b.mon_mut(o).ability.revealed = true;
        assert!(!b.observation_may_change_legality(0));
        let mut obs = b.build_observation(0);
        assert!(!obs.available_commands(0).iter().any(|c| c.is_switch()));
    }

    /// 観測: 相手の未公開の技・持ち物・特性を隠す。
    #[test]
    fn observation_masks_opponent() {
        let mut p1 = mon(Species::Dugtrio, Move::Tackle);
        p1.item = Item::Leftovers;
        p1.ability = Ability::ArenaTrap;
        let mut b = battle_with(mon(Species::Pikachu, Move::Tackle), p1);
        b.phase = Phase::Action;
        let obs = b.build_observation(0);
        let o = active(&obs, 1);
        assert_eq!(obs.mon(o).item.id, Item::None);
        assert_eq!(obs.mon(o).ability.id, Ability::None);
        assert!(obs.mon(o).moves.is_empty());
        assert!(obs.from_observation && obs.use_command_snapshot);
        assert_eq!(obs.observer, Some(0));
        // 自席は隠さない
        assert_eq!(obs.mon(active(&obs, 0)).moves.len(), 1);
    }
}
