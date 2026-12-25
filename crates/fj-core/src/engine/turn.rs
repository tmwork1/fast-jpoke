//! ターン進行 (DESIGN §3.1-3.2, `core/turn_controller.py`, `core/battle.py:1195-1340`)。所有: P2-D。

use super::InvalidCommand;
use crate::event::{ev, EffectRef, EventCtx};
use crate::log::{LogCode, LogSrc, Payload, ReasonStr};
use crate::state::{Battle, Command, Interrupt, Phase, Subject};

impl Battle {
    /// `Battle.start` (`core/battle.py:1253`) → `start_battle` (`core/turn_controller.py:133-152`)。
    /// selections: 各席の選出 (team 添字)。jpoke は choose_selection、Rust は引数。
    pub fn start(&mut self, selections: [&[u8]; 2]) {
        assert!(self.turn < 0, "Battle already started.");
        self.turn = 0;

        // 選出 (`_run_selection`: phase_context("selection"))
        let old = self.phase;
        self.phase = Phase::Selection;
        for (seat, sel) in selections.iter().enumerate() {
            let st = &mut self.states[seat];
            st.selected.clear();
            st.selected.extend(sel.iter().copied());
        }
        self.phase = old;

        self.log(LogSrc::Seat(0), LogCode::GameStarted, Payload::None);
        self.run_initial_switch();
        self.run_interrupt_switch(Interrupt::EjectpackOnStart, true);
    }
    /// `Battle.step(commands)` (`core/battle.py:1260-1300`) → `TurnController.step` (`:162-204`)。
    /// 割り込み交代の交代先は `self.policies` (engine/command.rs `resolve_switch_command`)。
    /// 検証失敗は panic (`try_step` の panic 版)。
    pub fn step(&mut self, cmds: [Command; 2]) {
        if let Err(e) = self.try_step(cmds) {
            panic!("{e}");
        }
    }
    /// `Battle.step(commands)` の fallible 版: 検証 (席 0 → 1) に落ちたら盤面を変えずに
    /// `Err(InvalidCommand)` (jpoke `InvalidCommandError`, `core/battle.py:1275-1279`)。
    /// 探索 sim (Nested の入れ子交代) と PyO3 `Battle.step` が使う。開始前の呼び出しは panic のまま。
    /// 型検査に加え、範囲外の技スロット・交代先 (`command_in_range`) も実行前に `Err` にする
    /// (jpoke は実行途中の IndexError。fj は panic で盤面が壊れるため)。
    /// 割り込み交代待ちの盤面からの再開 (`!is_new_turn()`) では、先に `filter_resume_commands` で
    /// 意味を持つコマンドだけに絞り、捨てたコマンドは検証しない (jpoke `_filter_resume_commands`)。
    pub fn try_step(&mut self, cmds: [Command; 2]) -> Result<(), InvalidCommand> {
        let cmds = if self.is_new_turn() {
            cmds.map(Some)
        } else {
            self.filter_resume_commands(cmds)
        };
        for (seat, cmd) in cmds.iter().enumerate() {
            let Some(cmd) = *cmd else { continue };
            if !self.validate_command(seat as u8, cmd) || !self.command_in_range(seat as u8, cmd) {
                return Err(InvalidCommand {
                    seat: seat as u8,
                    cmd,
                });
            }
        }
        self.use_command_snapshot = false;
        self.step_inner(cmds);
        Ok(())
    }
    /// `Battle._filter_resume_commands` (`core/battle.py`): 割り込み交代待ちの盤面から再開する step の
    /// コマンドを絞る (探索 sim の入れ子探索)。`None` = その席のコマンドは捨てる (予約しない)。
    /// - 割り込みが保留中の席: 交代コマンドだけ残す (割り込みの解決で消費される)。
    /// - 保留中でない席: 予約が残っていれば捨てる。空なら残す (観測は相手の予約を隠すため)。ただし交代は
    ///   未交代かつ行動順が未決定 (`action_order` に交代以外で入った席が無い) のときだけ。
    pub fn filter_resume_commands(&self, cmds: [Command; 2]) -> [Option<Command>; 2] {
        let order_decided = self
            .tc
            .action_order
            .iter()
            .any(|&i| !self.state(i).has_switched);
        let mut out = [None; 2];
        for (seat, &c) in cmds.iter().enumerate() {
            let st = self.state(seat as u8);
            let keep = if st.has_interrupt() {
                c.is_switch()
            } else if st.command_reserved() {
                false
            } else if c.is_switch() {
                !st.has_switched && !order_decided
            } else {
                true
            };
            if keep {
                out[seat] = Some(c);
            }
        }
        out
    }
    /// `Battle.step()` (commands=None): 行動コマンドを `self.policies` で解決して 1 ターン進める
    /// (`core/battle.py:1272-1274` → `resolve_command("action")`)。
    pub fn step_auto(&mut self) {
        if !self.is_new_turn() {
            panic!("No commands provided for step().");
        }
        let cmds = self.resolve_action_commands();
        self.use_command_snapshot = false;
        self.step_inner(cmds.map(Some));
    }
    /// `play_out(max_turns)` (`core/battle.py:1302-1321`)。開始済みであること (選出は `start` の引数)。
    /// 行動・交代とも `self.policies` に従う。
    pub fn play_out(&mut self, max_turns: i32) {
        assert!(self.turn >= 0, "play_out: start() を先に呼ぶこと");
        while self.can_continue_mut(max_turns) {
            self.step_auto();
        }
    }

    /// `TurnController.step` (`core/turn_controller.py:162-204`)。
    fn step_inner(&mut self, cmds: [Option<Command>; 2]) {
        assert!(
            self.turn >= 0,
            "Battle is not started. Call battle.start() before step()."
        );
        crate::prof!("step.begin_turn", self.begin_turn());
        for (seat, c) in cmds.into_iter().enumerate() {
            if let Some(c) = c {
                self.states[seat].reserve_command(c);
            }
        }
        crate::prof!("step.switch_phase", self.run_switch_phase());
        crate::prof!("step.action_order", self.resolve_action_order_phase());
        self.run_terastal_phase();
        crate::prof!("step.megaevolve", self.run_megaevolve_phase());
        crate::prof!("step.before_move", self.run_before_move_phase());
        crate::prof!("step.move_phase", self.run_move_phase());
        crate::prof!("step.end_phase", self.run_end_phase());
        self.discard_stale_commands();
        // ターンを終えた時点で残る予約は使われなかったもの (再開 step の交代が交代せずに残った等)。
        // 次ターンへ持ち越さない (jpoke `TurnController.step` 末尾)。
        if self.is_new_turn() {
            for st in self.states.iter_mut() {
                st.clear_reserved_commands();
            }
        }
    }

    /// `can_continue(max_turns)` (`core/battle.py:1323`)。
    pub fn can_continue(&self, max_turns: i32) -> bool {
        !self.finished() && self.turn < max_turns
    }
    /// jpoke `can_continue` と同じ副作用 (`finished` → `judge_winner`) 付き。play_out / 差分ランナー用。
    pub fn can_continue_mut(&mut self, max_turns: i32) -> bool {
        !self.finished_mut() && self.turn < max_turns
    }
    /// jpoke `finished` と同じ副作用付き: `judge_winner()` を呼び、TOD 決着なら winner と保留ログを設定する。
    pub fn finished_mut(&mut self) -> bool {
        self.judge_winner().is_some()
    }
    /// `finished` (`core/battle.py:2084`) の判定のみ版 (`&self`)。
    /// jpoke は `judge_winner()` を呼ぶ (TOD 決着なら winner と保留ログを設定する)。副作用が要る経路は `finished_mut`。
    /// HP 変化は modify_hp 内で judge_winner 済みなので通常は同値。
    pub fn finished(&self) -> bool {
        self.winner.is_some() || (0..2).any(|s| self.seat_wiped_out(s))
    }
    /// `tod_score() == 0` (`core/player_state.py:119-135`): 選出が全員 HP 0。
    fn seat_wiped_out(&self, seat: u8) -> bool {
        let st = self.state(seat);
        !st.selected.is_empty() && st.selected.iter().all(|&i| st.team[i as usize].hp == 0)
    }
    /// `judge_winner` (`core/turn_controller.py:68-91`)。
    pub fn judge_winner(&mut self) -> Option<u8> {
        if self.winner.is_some() {
            return self.winner;
        }
        if let Some(loser) = (0..2u8).find(|&s| self.seat_wiped_out(s)) {
            let w = 1 - loser;
            self.winner = Some(w);
            self.tc.pending_winner_log = Some((w, loser));
            return Some(w);
        }
        None
    }
    /// `flush_winner_log` (`:93-110`): deferred_flush_depth==0 のときのみ GAME_WON→GAME_LOST。
    pub fn flush_winner_log(&mut self) {
        if self.tc.deferred_flush_depth > 0 {
            return;
        }
        let Some((w, l)) = self.tc.pending_winner_log else {
            return;
        };
        self.log(LogSrc::Seat(w), LogCode::GameWon, Payload::None);
        self.log(LogSrc::Seat(l), LogCode::GameLost, Payload::None);
        self.tc.pending_winner_log = None;
    }
    /// `:111`。
    pub fn begin_deferred_winner_log(&mut self) {
        self.tc.deferred_flush_depth += 1;
    }
    /// `:124`。
    pub fn end_deferred_winner_log(&mut self) {
        if self.tc.deferred_flush_depth > 0 {
            self.tc.deferred_flush_depth -= 1;
        }
        self.flush_winner_log();
    }
    /// `has_interrupt` (`core/battle.py:1835`)。
    pub fn has_interrupt(&self) -> bool {
        self.states.iter().any(|s| s.has_interrupt())
    }
    /// `is_new_turn` (`core/battle.py:1843`) = どの席も interrupt なし。
    pub fn is_new_turn(&self) -> bool {
        !self.has_interrupt()
    }
    /// `_begin_turn` (`:206`)。
    pub fn begin_turn(&mut self) {
        self.turn += 1;
        if self.is_new_turn() {
            self.tc.action_order.clear();
            for st in self.states.iter_mut() {
                st.reset_turn_state();
            }
        }
    }
    /// `_discard_stale_commands` (`:214`)。
    pub fn discard_stale_commands(&mut self) {
        if !self.is_new_turn() {
            return;
        }
        for st in self.states.iter_mut() {
            if st.has_switched && st.command_reserved() {
                st.pop_command();
            }
        }
    }
    /// `_run_switch_phase` (`:242-297`)。
    pub fn run_switch_phase(&mut self) {
        let order: arrayvec::ArrayVec<u8, 2> = self
            .resolve_speed_order()
            .iter()
            .map(|m| m.seat())
            .collect();
        for &idx in order.iter() {
            if self.winner.is_some() {
                break;
            }
            let ip = Interrupt::ejectpack_on_switch(idx);
            if self.is_new_turn() {
                let st = self.state(idx);
                if !st.has_switched && st.next_command().is_some_and(|c| c.is_switch()) {
                    self.tc.action_order.push(idx);
                    let cmd = self.state_mut(idx).pop_command().unwrap();
                    self.run_switch_at(idx, cmd.index(), true);
                }
                self.override_ejectpack_interrupt(ip);
            }
            self.run_interrupt_switch(ip, true);
        }
        // 割り込み交代待ちの盤面から再開した step では、割り込みの解決前に順番が過ぎた席の予約済み交代が
        // 未消費で残る。残すと行動順決定が技スロットとして解決するので、ここで実行する (通常のターンでは空振り)。
        if self.is_new_turn() {
            for &idx in order.iter() {
                if self.winner.is_some() {
                    break;
                }
                let st = self.state(idx);
                if !st.has_switched && st.next_command().is_some_and(|c| c.is_switch()) {
                    self.tc.action_order.push(idx);
                    let cmd = self.state_mut(idx).pop_command().unwrap();
                    self.run_switch_at(idx, cmd.index(), true);
                }
            }
        }
        self.discard_stale_commands();
    }
    /// `_resolve_action_order` (`:299-307`)。
    pub fn resolve_action_order_phase(&mut self) {
        if !self.is_new_turn() {
            return;
        }
        let order = self.resolve_action_order();
        for mon in order {
            let actives = self.actives();
            let index = actives
                .iter()
                .position(|&m| m == mon)
                .expect("resolve_action_order: 場に居ない") as u8;
            self.tc.action_order.push(index);
        }
    }
    /// `_run_terastal_phase` (`:309-328`)。
    pub fn run_terastal_phase(&mut self) {
        if !self.is_new_turn() {
            return;
        }
        for i in 0..self.tc.action_order.len() {
            let index = self.tc.action_order[i];
            let Some(cmd) = self.state(index).next_command() else {
                continue;
            };
            let mon = self.active(index).expect("terastal: active なし");
            if cmd.is_terastal() && self.mon(mon).can_terastallize() {
                self.mon_mut(mon).terastallize();
                let ty = self.mon(mon).tera_type;
                self.log(
                    LogSrc::Mon(mon),
                    LogCode::Terasallized,
                    Payload::Terastal {
                        ty: Some(ty),
                        reason: ReasonStr::Empty,
                    },
                );
                self.emit::<ev::OnTerastallize>(&mut EventCtx::source(mon), ());
            }
        }
    }
    /// `_run_megaevolve_phase` (`:330-367`)。
    pub fn run_megaevolve_phase(&mut self) {
        if !self.is_new_turn() {
            return;
        }
        for i in 0..self.tc.action_order.len() {
            let index = self.tc.action_order[i];
            let Some(cmd) = self.state(index).next_command() else {
                continue;
            };
            let mon = self.active(index).expect("megaevolve: active なし");
            if cmd.is_megaevol() && self.mon(mon).can_megaevolve() {
                let ab = self.mon(mon).ability.id;
                self.unregister_effect(EffectRef::Ability(ab), Subject::Mon(mon));
                self.mon_mut(mon).megaevolve();
                let (ab, en) = {
                    let a = &self.mon(mon).ability;
                    (a.id, a.enabled())
                };
                self.register_effect(EffectRef::Ability(ab), en, Subject::Mon(mon));
                self.log(LogSrc::Mon(mon), LogCode::MegaEvolved, Payload::None);
                self.emit::<ev::OnAbilityEnabled>(&mut EventCtx::source(mon), ());
            }
        }
        self.resolve_pending_interrupts(Interrupt::EjectpackOnAfterMegaevolve);
        self.discard_stale_commands();
    }
    /// `_run_before_move_phase` (`:369-395`)。
    pub fn run_before_move_phase(&mut self) {
        if !self.is_new_turn() {
            return;
        }
        for i in 0..self.tc.action_order.len() {
            let index = self.tc.action_order[i];
            let Some(cmd) = self.state(index).next_command() else {
                continue;
            };
            let mon = self.active(index).expect("before_move: active なし");
            if !cmd.is_move() || self.mon(mon).fainted() {
                continue;
            }
            let mv = self.resolve_move_at(index, cmd);
            self.register_effect(EffectRef::Move(mv.id), true, Subject::Mon(mon));
            self.emit::<ev::OnBeforeMove>(&mut EventCtx::source(mon), ());
            self.unregister_effect(EffectRef::Move(mv.id), Subject::Mon(mon));
        }
    }
    /// `_resolve_action_interrupts(index)` (`:397-424`)。
    pub fn resolve_action_interrupts(&mut self, seat: u8) {
        self.run_interrupt_switch(Interrupt::EjectButton, true);
        self.run_interrupt_switch(Interrupt::Emergency, true);
        self.run_interrupt_switch(Interrupt::Pivot, true);
        let ip = Interrupt::ejectpack_on_after_move(seat);
        self.override_ejectpack_interrupt(ip);
        self.run_interrupt_switch(ip, true);
    }
    /// `_run_move_phase` (`:426-501`)。
    pub fn run_move_phase(&mut self) {
        // jpoke はリストを直接反復する (ループ中の追記は無い)。
        let order = self.tc.action_order.clone();
        for index in order {
            if self.winner.is_some() {
                break;
            }
            if self.state(index).has_switched {
                continue;
            }
            let mut acted = None;
            if self.is_new_turn() {
                if self.from_observation && !self.state(index).command_reserved() {
                    // 観測は相手の予約を隠すので、再開 step では行動枠が残る席の予約が空のことがある
                    // (再開 step の交代は `filter_resume_commands` が捨てる)。行動しない (割り込み解決もしない)。
                    continue;
                }
                let cmd = self
                    .state_mut(index)
                    .pop_command()
                    .expect("move_phase: コマンド未予約");
                let attacker = self.active(index).expect("move_phase: active なし");
                if self.mon(attacker).fainted() {
                    continue;
                }
                let mv = self.resolve_move_at(index, cmd);
                self.run_move(attacker, mv);
                acted = Some(attacker);
                if self.winner.is_some() {
                    break;
                }
            }
            self.resolve_action_interrupts(index);

            if let Some(attacker) = acted {
                if self.winner.is_none() {
                    self.emit::<ev::OnAfterActionResolved>(&mut EventCtx::source(attacker), ());
                    if self.winner.is_none() {
                        self.resolve_action_interrupts(index);
                    }
                }
            }
        }
        self.discard_stale_commands();
    }
    /// `_run_end_phase` (`:503-552`)。
    pub fn run_end_phase(&mut self) {
        if self.is_new_turn() && self.winner.is_none() {
            self.begin_deferred_winner_log();
            self.emit_noctx::<ev::OnTurnEnd>((), true);
            self.end_deferred_winner_log();
            self.override_ejectpack_interrupt(Interrupt::EjectpackOnTurnEnd);
        }
        self.late_field_activation = true;
        self.run_interrupt_switch(Interrupt::Emergency, true);
        self.run_interrupt_switch(Interrupt::EjectpackOnTurnEnd, true);
        self.run_faint_switch();
        self.late_field_activation = false;
    }
}

#[cfg(test)]
mod tests {
    use super::test_util::{mon, test_battle};
    use crate::state::{Command, Interrupt};

    #[test]
    fn judge_winner_sets_pending_once() {
        let mut b = test_battle(vec![mon(100)], vec![mon(100)]);
        assert_eq!(b.judge_winner(), None);
        assert!(!b.finished());
        b.states[1].team[0].hp = 0;
        assert!(b.finished());
        assert_eq!(b.judge_winner(), Some(0));
        assert_eq!(b.tc.pending_winner_log, Some((0, 1)));
        // 決着済みなら保留ログを触らない
        b.tc.pending_winner_log = None;
        assert_eq!(b.judge_winner(), Some(0));
        assert_eq!(b.tc.pending_winner_log, None);
        assert!(!b.can_continue(100));
    }

    #[test]
    fn deferred_depth_counter() {
        let mut b = test_battle(vec![mon(100)], vec![mon(100)]);
        b.begin_deferred_winner_log();
        b.begin_deferred_winner_log();
        b.end_deferred_winner_log();
        assert_eq!(b.tc.deferred_flush_depth, 1);
        b.end_deferred_winner_log();
        b.end_deferred_winner_log(); // 0 未満にならない
        assert_eq!(b.tc.deferred_flush_depth, 0);
        // 保留中でも depth>0 なら flush しない (log を呼ばない)
        b.tc.pending_winner_log = Some((0, 1));
        b.begin_deferred_winner_log();
        b.flush_winner_log();
        assert_eq!(b.tc.pending_winner_log, Some((0, 1)));
    }

    /// `_filter_resume_commands`: 保留中の席は交代だけ、保留中でない席は予約が空のときだけ (交代は行動順の決定前のみ)。
    #[test]
    fn filter_resume_commands_rules() {
        let mut b = test_battle(vec![mon(100), mon(100)], vec![mon(100), mon(100)]);
        b.states[0].interrupt = Interrupt::Pivot;
        let f = |b: &crate::state::Battle, c0, c1| b.filter_resume_commands([c0, c1]);
        assert_eq!(
            f(&b, Command::Move(0), Command::Move(0)),
            [None, Some(Command::Move(0))]
        );
        assert_eq!(
            f(&b, Command::Switch(1), Command::Switch(1)),
            [Some(Command::Switch(1)), Some(Command::Switch(1))]
        );
        // 行動順が決定済み (交代以外で行動枠に入った席がある) なら交代は捨てる
        b.tc.action_order.push(1);
        assert_eq!(
            f(&b, Command::Switch(1), Command::Switch(1)),
            [Some(Command::Switch(1)), None]
        );
        // 予約が残っている席は捨てる
        b.states[1].reserve_command(Command::Move(0));
        assert_eq!(
            f(&b, Command::Switch(1), Command::Move(0)),
            [Some(Command::Switch(1)), None]
        );
    }

    #[test]
    fn interrupts_and_stale_commands() {
        let mut b = test_battle(vec![mon(100), mon(100)], vec![mon(100)]);
        assert!(b.is_new_turn());
        b.states[1].interrupt = Interrupt::Pivot;
        assert!(b.has_interrupt() && !b.is_new_turn());
        // 割り込み解決途中は破棄しない
        b.states[0].has_switched = true;
        b.states[0].reserve_command(Command::Move(0));
        b.discard_stale_commands();
        assert!(b.states[0].command_reserved());
        b.states[1].interrupt = Interrupt::None;
        b.discard_stale_commands();
        assert!(!b.states[0].command_reserved());
    }
}

/// P2-D 単体テスト用: 他ストリームの構築関数 (`Battle::new` 等) を使わず状態を直接組み立てる。
#[cfg(test)]
pub(crate) mod test_util {
    use arrayvec::ArrayVec;
    use fj_data::{Nature, Species, Type, Weather};

    use crate::event::Registry;
    use crate::log::LogSink;
    use crate::state::*;

    /// HP だけ指定した最小のポケモン (技なし)。
    pub fn mon(hp: u16) -> Pokemon {
        Pokemon {
            species: Species::from_index(0).unwrap(),
            base: [100; 6],
            gender: Gender::None,
            nature: Nature::from_index(0).unwrap(),
            level: 50,
            ivs: [31; 6],
            evs: [0; 6],
            stats: [hp, 100, 100, 100, 100, 100],
            tera_type: Type::None,
            is_terastallized: false,
            ability: Default::default(),
            base_ability: Default::default(),
            item: Default::default(),
            moves: ArrayVec::new(),
            revealed: false,
            hp,
            ailment: Default::default(),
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

    fn player(team: Vec<Pokemon>) -> PlayerState {
        let n = team.len() as u8;
        PlayerState {
            team: team.into_iter().collect(),
            selected: (0..n).collect(),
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

    /// 開始済み (turn=0, 先頭が場) の Battle。
    pub fn test_battle(t0: Vec<Pokemon>, t1: Vec<Pokemon>) -> Battle {
        Battle {
            seed: 0,
            reseed_count: 0,
            rng: LazyRandom::Seeded(0),
            decision_rng: LazyRandom::Seeded(0x9E3779B9),
            turn: 0,
            phase: Phase::None,
            winner: None,
            n_selected: 3,
            states: [player(t0), player(t1)],
            weather: ExclusiveField::new(Weather::None),
            terrain: ExclusiveField::new(fj_data::Terrain::None),
            global: Default::default(),
            sides: Default::default(),
            reg: Registry::default(),
            opt: BattleOption {
                mega_evolution: false,
                terastal: false,
                critical_mode: CriticalMode::Normal,
                damage_roll: DamageRoll::Normal,
                accuracy_fix_threshold: None,
                effect_chance_threshold: None,
                double_battle: false,
                open_sheet: false,
                likely_events: false,
            },
            test: Default::default(),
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
}

/// 統合後に有効化: 他ストリーム (状態構築・emit・ダメージ・HP 操作・ログ) が揃うと通る。
/// 期待値は jpoke (seed=1, ガブリアス ドラゴンクロー vs カイリュー しんそく, 特性・道具なし)。
#[cfg(test)]
mod integration_tests {
    use arrayvec::ArrayVec;
    use fj_data::{Move, Species};

    use crate::state::*;

    fn build(sp: Species, mv: Move) -> ArrayVec<Pokemon, 6> {
        let mut b = PokemonBuild::new(sp);
        b.moves = [mv].into_iter().collect();
        [Pokemon::new(&b)].into_iter().collect()
    }

    #[test]
    fn plain_attack_battle_matches_jpoke_seed1() {
        let teams = [
            build(Species::Garchomp, Move::DragonClaw),
            build(Species::Dragonite, Move::ExtremeSpeed),
        ];
        let mut b = Battle::new(teams, 1, 1, BattleOption::default());
        b.start([&[0], &[0]]);
        assert_eq!(b.turn, 0);
        let hp = |b: &Battle| (b.states[0].team[0].hp, b.states[1].team[0].hp);
        assert_eq!(hp(&b), (183, 166));
        b.step_auto();
        assert_eq!(hp(&b), (136, 38));
        assert!(b.can_continue(30));
        b.play_out(30);
        assert_eq!(b.turn, 2);
        assert_eq!(b.winner, Some(0));
        assert_eq!(hp(&b), (94, 0));
        assert_eq!(b.states[0].team[0].moves[0].pp, 14);
    }
}
