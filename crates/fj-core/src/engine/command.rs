//! コマンド (DESIGN §3.0, `core/command_manager.py`, `core/battle.py:975-1060`)。所有: P2-D。

use fj_data::Move;

use crate::event::{ev, EventCtx};
use crate::state::{
    ActiveMove, Battle, CmdList, Command, CommandType, Interrupt, Phase, SwitchPolicy,
};

impl Battle {
    /// `available_switch_commands_at(index, force)` (`core/command_manager.py:42-91`)。
    pub fn available_switch_commands(&mut self, seat: u8, force: bool) -> CmdList {
        let ip = self.state(seat).interrupt;
        let bypass = matches!(
            ip,
            Interrupt::Pivot
                | Interrupt::EjectButton
                | Interrupt::Fainted
                | Interrupt::Emergency
                | Interrupt::EjectpackRequested
                | Interrupt::EjectpackOnAfterSwitch
                | Interrupt::EjectpackOnStart
                | Interrupt::EjectpackOnSwitch0
                | Interrupt::EjectpackOnSwitch1
                | Interrupt::EjectpackOnAfterMegaevolve
                | Interrupt::EjectpackOnAfterMove0
                | Interrupt::EjectpackOnAfterMove1
                | Interrupt::EjectpackOnTurnEnd
        );
        if !force && !bypass && !self.can_switch(seat) {
            return CmdList::new();
        }
        let bench = self.state(seat).bench();
        let st = self.state(seat);
        if !bench.iter().any(|&i| st.team[i as usize].alive()) {
            return CmdList::new();
        }
        (0..st.team.len() as u8)
            .filter(|i| bench.contains(i) && st.team[*i as usize].alive())
            .map(Command::Switch)
            .collect()
    }
    /// `available_action_commands_at(index)` (`:97-137`)。ON_MODIFY_COMMAND_OPTIONS を発火。
    pub fn available_action_commands(&mut self, seat: u8) -> CmdList {
        let active = self
            .active(seat)
            .expect("available_action_commands: active なし");
        let n = self.mon(active).moves.len();
        let mut move_indexes = arrayvec::ArrayVec::<u8, 4>::new();
        for i in 0..n {
            let slot = &self.mon(active).moves[i];
            let (pp, id) = (slot.pp, slot.id);
            if pp > 0 && (id != Move::LastResort || self.can_use_last_resort(active)) {
                move_indexes.push(i as u8);
            }
        }

        let mut cmds: CmdList = move_indexes.iter().map(|&i| Command::Move(i)).collect();
        if self.can_use_megaevol(seat) {
            cmds.extend(move_indexes.iter().map(|&i| Command::Megaevol(i)));
        }
        if self.can_use_terastal(seat) {
            cmds.extend(move_indexes.iter().map(|&i| Command::Terastal(i)));
        }
        let sw = self.available_switch_commands(seat, false);
        cmds.extend(sw);

        let mut ctx = EventCtx::source(active);
        let mut cmds = self.emit::<ev::OnModifyCommandOptions>(&mut ctx, cmds);

        if cmds.contains(&Command::Forced) {
            let mut v = CmdList::new();
            v.push(Command::Forced);
            return v;
        }
        if !cmds.iter().any(|c| c.is_move()) {
            cmds.push(Command::Struggle);
        }
        cmds
    }
    /// `Battle.available_commands(player)` (`core/battle.py:975-1007`)。
    pub fn available_commands(&mut self, seat: u8) -> CmdList {
        if self.use_command_snapshot && self.observer == Some(1 - seat) {
            return self.state(seat).last_available.clone();
        }
        match self.phase {
            Phase::Action => self.available_action_commands(seat),
            Phase::Switch => {
                let cmds = self.available_switch_commands(seat, false);
                if !cmds.is_empty() || !self.from_observation {
                    return cmds;
                }
                // 観測由来の盤面: 生存している非アクティブ個体で補完
                let st = self.state(seat);
                (0..st.team.len() as u8)
                    .filter(|&i| Some(i) != st.active && st.team[i as usize].alive())
                    .map(Command::Switch)
                    .collect()
            }
            p => panic!("Invalid phase: {p:?}"),
        }
    }
    /// `is_struggle_only` (`core/battle.py:1009`)。
    pub fn is_struggle_only(&mut self, seat: u8) -> bool {
        self.available_commands(seat).contains(&Command::Struggle)
    }
    /// `resolve_move_at(index, command)` (`:151-171`): スロットの技 (ActiveMove::from_slot)、
    /// FORCED/STRUGGLE は新規一時技。
    pub fn resolve_move_at(&mut self, seat: u8, cmd: Command) -> ActiveMove {
        let att = self.active(seat).expect("resolve_move_at: active なし");
        match cmd {
            Command::Struggle | Command::Gigamax(_) | Command::Zmove(_) => {
                ActiveMove::temp(Move::Struggle, false)
            }
            Command::Forced => match self.get_forced_move_name(att) {
                Some(m) => ActiveMove::temp(m, true),
                None => ActiveMove::temp(Move::Struggle, false),
            },
            Command::Move(i) | Command::Terastal(i) | Command::Megaevol(i) | Command::Switch(i) => {
                let moves = &self.mon(att).moves;
                match moves.get(i as usize) {
                    Some(m) => ActiveMove::from_slot(att, i, m),
                    // jpoke: `attacker.moves[command.index]` の IndexError
                    None => std::panic::panic_any(super::MoveSlotOutOfRange {
                        seat,
                        cmd,
                        len: moves.len() as u8,
                    }),
                }
            }
        }
    }
    /// `resolve_command_at(phase, indexes)` (`:187-228`) の 1 席分 (交代先の問い合わせ):
    /// (a) 各席の `last_available` 更新 (b) `required_command_type` 設定 (c) `self.policies[seat]` 呼び出し、の順。
    pub fn resolve_switch_command(&mut self, phase: Phase, seat: u8) -> Command {
        self.resolve_commands_at(phase, &[seat])[0]
    }

    /// `resolve_command_at("action")` (全席): `Battle.step()` (commands=None) 用。
    pub(crate) fn resolve_action_commands(&mut self) -> [Command; 2] {
        let c = self.resolve_commands_at(Phase::Action, &[0, 1]);
        [c[0], c[1]]
    }

    /// `resolve_command_at(phase, seats)` (`core/command_manager.py:187-228`)。戻り値は seats 順。
    fn resolve_commands_at(
        &mut self,
        phase: Phase,
        seats: &[u8],
    ) -> arrayvec::ArrayVec<Command, 2> {
        let old = self.phase;
        self.phase = phase;
        for &i in seats {
            let cmds = self.available_commands(i);
            let st = self.state_mut(i);
            st.last_available = cmds;
            st.required_command_type = Some(if phase == Phase::Action {
                CommandType::Any
            } else {
                CommandType::Switch
            });
        }
        let mut out = arrayvec::ArrayVec::new();
        for &i in seats {
            out.push(self.choose_by_policy(i));
        }
        self.phase = old;
        out
    }

    /// `player.choose_command(build_observation(...))` 相当。方策が見る合法手は観測上の
    /// `available_commands` (`policy_commands`: 相手の未公開特性で変わりえない局面は `last_available`)。
    fn choose_by_policy(&mut self, seat: u8) -> Command {
        let cmds = self.policy_commands(seat);
        match &mut self.policies[seat as usize] {
            SwitchPolicy::FirstLegal => *cmds.first().expect("合法手が無い"),
            SwitchPolicy::Scripted(script) => {
                if script.is_empty() {
                    // jpoke テストランナーの ScriptedPlayer と同じく尽きたら先頭
                    return *cmds.first().expect("合法手が無い");
                }
                let c = script.remove(0);
                assert!(
                    cmds.contains(&c),
                    "P{seat}: スクリプトの {c:?} は合法手でない (turn={}, available={cmds:?})",
                    self.turn
                );
                c
            }
            SwitchPolicy::SharedRandom => {
                assert!(!cmds.is_empty(), "合法手が無い");
                let i = self.decision_rng().choice_index(cmds.len());
                cmds[i]
            }
            SwitchPolicy::FallbackCopy => {
                assert!(!cmds.is_empty(), "合法手が無い");
                let mut r = self.decision_rng().clone();
                cmds[r.choice_index(cmds.len())]
            }
            SwitchPolicy::External(f) => {
                // External は `state.last_available` を合法手として読む: 呼び出し中だけ観測の合法手に差し替える。
                let f = f.clone();
                let real = std::mem::replace(&mut self.states[seat as usize].last_available, cmds);
                let c = f(self, seat);
                self.states[seat as usize].last_available = real;
                c
            }
        }
    }
    /// `validate_command_at(index, command)` (`:234-250`)。
    pub fn validate_command(&mut self, seat: u8, cmd: Command) -> bool {
        match self.state(seat).required_command_type {
            None | Some(CommandType::Any) => true,
            t => cmd.is_type(t),
        }
    }
    /// 構造検査 (fj 独自, イベントなし): 技スロット・交代先がチームの範囲内か。jpoke は範囲外を
    /// 実行途中の IndexError にする (盤面は途中まで進む)。fj は `try_step` の実行前に弾いて盤面を守る。
    /// 選出外 (チーム内) の交代先は jpoke と同じく許す (観測由来盤面の交代補完が使う)。
    pub fn command_in_range(&self, seat: u8, cmd: Command) -> bool {
        let st = self.state(seat);
        match cmd {
            Command::Struggle | Command::Forced | Command::Gigamax(_) | Command::Zmove(_) => true,
            Command::Switch(i) => (i as usize) < st.team.len(),
            Command::Move(i) | Command::Terastal(i) | Command::Megaevol(i) => st
                .active
                .is_some_and(|a| (i as usize) < st.team[a as usize].moves.len()),
        }
    }
    /// `_can_use_megaevol(state)` (`:252-265`)。
    pub fn can_use_megaevol(&self, seat: u8) -> bool {
        let st = self.state(seat);
        self.opt.mega_evolution
            && st
                .selected
                .iter()
                .all(|&i| !st.team[i as usize].megaevolved())
            && st
                .active
                .is_some_and(|a| st.team[a as usize].can_megaevolve())
    }
    /// `_can_use_terastal(state)` (`:267-280`)。
    pub fn can_use_terastal(&self, seat: u8) -> bool {
        let st = self.state(seat);
        self.opt.terastal
            && st
                .selected
                .iter()
                .all(|&i| !st.team[i as usize].is_terastallized)
            && st
                .active
                .is_some_and(|a| st.team[a as usize].can_terastallize())
    }
}

#[cfg(test)]
mod tests {
    use super::super::turn::test_util::{mon, test_battle};
    use crate::state::{Command, CommandType, SwitchPolicy};

    #[test]
    fn validate_command_by_required_type() {
        let mut b = test_battle(vec![mon(100)], vec![mon(100)]);
        assert!(b.validate_command(0, Command::Move(0)));
        b.states[0].required_command_type = Some(CommandType::Switch);
        assert!(!b.validate_command(0, Command::Move(0)));
        assert!(b.validate_command(0, Command::Switch(1)));
        b.states[0].required_command_type = Some(CommandType::Move);
        assert!(b.validate_command(0, Command::Struggle));
    }

    /// メガシンカは 1 チーム 1 回。済みの個体がひんしで控えにいても、本体でも観測でも 2 匹目は選べない。
    #[test]
    fn mega_evolution_is_once_per_team() {
        use crate::handlers::prelude::*;
        use crate::handlers::test_util::{battle_teams, mon as build};
        let team = |a: &str, b: &str| {
            [("リザードン", a), ("ルカリオ", b)].map(|(sp, item)| {
                let mut m = build(
                    Species::from_name(sp).unwrap(),
                    Move::from_name("はねる").unwrap(),
                );
                m.item = Item::from_name(item).unwrap();
                m
            })
        };
        let t = team("リザードナイトY", "ルカリオナイト");
        let mut b = battle_teams(&t, &t);
        assert!(b.can_use_megaevol(0) && b.can_use_megaevol(1));
        b.try_step([Command::Megaevol(0); 2]).unwrap();
        b.try_step([Command::Switch(1); 2]).unwrap();
        for dead in [false, true] {
            if dead {
                b.states[0].team[0].hp = 0;
                b.states[1].team[0].hp = 0;
            }
            for me in 0..2 {
                let obs = b.build_observation(me);
                for seat in 0..2 {
                    assert!(b.state(seat).team[1].can_megaevolve());
                    assert!(!b.can_use_megaevol(seat) && !obs.can_use_megaevol(seat));
                }
            }
        }
    }

    /// 範囲外の技スロット・交代先は try_step が実行前に弾く (盤面不変)。チーム内なら選出外でも可。
    #[test]
    fn resolve_move_at_out_of_range_panics_with_typed_payload() {
        let mut b = test_battle(vec![mon(100), mon(100)], vec![mon(100)]);
        let n = b.mon(b.active(0).unwrap()).moves.len() as u8;
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            b.resolve_move_at(0, Command::Switch(n));
        }));
        let p = r.unwrap_err();
        let e = p.downcast_ref::<crate::MoveSlotOutOfRange>().unwrap();
        assert_eq!((e.seat, e.cmd, e.len), (0, Command::Switch(n), n));
        assert!(crate::panic_message(&*p).starts_with("move slot out of range"));
    }

    #[test]
    fn try_step_rejects_out_of_range_before_mutating() {
        let mut b = test_battle(vec![mon(100), mon(100)], vec![mon(100)]);
        assert!(!b.command_in_range(0, Command::Move(0))); // 技 0 個
        assert!(b.command_in_range(0, Command::Switch(1)));
        assert!(!b.command_in_range(0, Command::Switch(2)));
        assert!(b.command_in_range(0, Command::Struggle));
        let turn = b.turn;
        let e = b
            .try_step([Command::Struggle, Command::Switch(4)])
            .unwrap_err();
        assert_eq!((e.seat, e.cmd), (1, Command::Switch(4)));
        let e = b
            .try_step([Command::Megaevol(0), Command::Struggle])
            .unwrap_err();
        assert_eq!(e.seat, 0);
        assert_eq!(b.turn, turn);
    }

    #[test]
    fn policies_choose_from_last_available() {
        let mut b = test_battle(vec![mon(100)], vec![mon(100)]);
        b.states[0].last_available = [Command::Switch(1), Command::Switch(2)]
            .into_iter()
            .collect();
        assert_eq!(b.choose_by_policy(0), Command::Switch(1));
        b.policies[0] = SwitchPolicy::Scripted([Command::Switch(2)].into_iter().collect());
        assert_eq!(b.choose_by_policy(0), Command::Switch(2));
        assert_eq!(b.choose_by_policy(0), Command::Switch(1)); // 尽きたら先頭

        // FallbackCopy は decision_rng を進めない / SharedRandom は進める (同じ値を引く)
        b.policies[0] = SwitchPolicy::FallbackCopy;
        let c1 = b.choose_by_policy(0);
        let c2 = b.choose_by_policy(0);
        assert_eq!(c1, c2);
        b.policies[0] = SwitchPolicy::SharedRandom;
        let mut r = b.decision_rng().clone();
        let expect = b.states[0].last_available[r.choice_index(2)];
        assert_eq!(b.choose_by_policy(0), expect);
        assert_eq!(b.decision_rng().state(), r.state());
    }

    #[test]
    fn available_commands_uses_snapshot_for_opponent_view() {
        let mut b = test_battle(vec![mon(100)], vec![mon(100)]);
        b.use_command_snapshot = true;
        b.observer = Some(0);
        b.states[1].last_available = [Command::Move(3)].into_iter().collect();
        assert_eq!(b.available_commands(1).as_slice(), &[Command::Move(3)]);
    }
}
