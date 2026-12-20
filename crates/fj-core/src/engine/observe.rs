//! 観測構築 (DESIGN §9.2, `core/observation_builder.py`)。所有: P2-D。
//!
//! jpoke の方策 (`choose_command`) は本体ではなく `build_observation` の結果を受け取り、そこで
//! `available_commands` を計算する (`core/command_manager.py:214-218`)。相手の未公開特性
//! (ありじごく・かげふみ・じりょく) は観測ではハンドラ登録ごと消えるため、本体では交代不可でも
//! 観測では交代コマンドが合法になり、本体はそのまま交代を実行する (実行時の再検査は無い)。

use fj_data::{Ability, Event, EventKind, HandlerDecl, Nature, Side};

use crate::event::EffectRef;
use crate::log::dump::mt_crc32;
use crate::log::json::{obj, J};
use crate::rng::Random;
use crate::state::{
    AbilityState, Battle, CmdList, Command, CommandType, HpPolicy, ItemState, LazyRandom, MonRef,
    MoveSlot, Phase, Pokemon, Subject,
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

fn phase_name(p: Phase) -> &'static str {
    match p {
        Phase::None => "",
        Phase::Selection => "selection",
        Phase::Action => "action",
        Phase::Switch => "switch",
    }
}

fn cmd_names(cs: &[Command]) -> J {
    J::Arr(cs.iter().map(|c| J::Str(c.name())).collect())
}

/// RNG の状態指紋 `{index, crc32}` (`log::dump::RngFingerprint` から draws を除いたもの)。
fn rng_fp(r: &LazyRandom) -> J {
    let r = match r {
        LazyRandom::Seeded(s) => Random::new(*s as u64),
        LazyRandom::Live(b) => (**b).clone(),
    };
    obj([
        ("index", J::Int(r.state().1 as i64)),
        ("crc32", J::Int(mt_crc32(&r) as i64)),
    ])
}

fn obs_mon_dump(m: &Pokemon) -> J {
    let six = |v: &[u8; 6]| J::Arr(v.iter().map(|&x| J::Int(x as i64)).collect());
    let slots = |ms: &[MoveSlot]| {
        J::Arr(
            ms.iter()
                .map(|s| {
                    J::Arr(vec![
                        s.id.name().into(),
                        J::Int(s.pp as i64),
                        s.revealed.into(),
                    ])
                })
                .collect(),
        )
    };
    let ail = m.ailment.name();
    obj([
        ("species", m.name().name().into()),
        ("revealed", m.revealed.into()),
        ("hp", J::Int(m.hp as i64)),
        ("max_hp", J::Int(m.max_hp() as i64)),
        (
            "stats",
            J::Arr(m.stats.iter().map(|&x| J::Int(x as i64)).collect()),
        ),
        ("nature", m.nature.name().into()),
        ("evs", six(&m.evs)),
        ("ivs", six(&m.ivs)),
        ("tera_type", m.tera_type.name().into()),
        ("tera", m.is_terastallized.into()),
        (
            "ailment",
            (ail != fj_data::Ailment::None)
                .then(|| J::from(ail.name()))
                .into(),
        ),
        (
            "boosts",
            J::Arr(m.boosts.iter().map(|&x| J::Int(x as i64)).collect()),
        ),
        (
            "volatiles",
            J::Arr(m.volatiles.iter().map(|v| J::from(v.id.name())).collect()),
        ),
        ("ability", m.ability.id.name().into()),
        ("ability_enabled", m.ability.enabled().into()),
        ("ability_revealed", m.ability.revealed.into()),
        ("base_ability", m.base_ability.name().into()),
        ("item", m.item.id.name().into()),
        ("item_revealed", m.item.revealed.into()),
        ("moves", slots(&m.moves)),
        (
            "pre_transform_moves",
            m.mem_switch
                .pre_transform_moves
                .as_ref()
                .map(|p| slots(p))
                .into(),
        ),
    ])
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

    /// 観測差分テスト用の状態ダンプ (`tests/diff/test_observe.py` の `obs_dump_jpoke` と同形)。
    /// 観測固有の情報 (性格・努力値・実数値・テラタイプ・本来の特性・公開フラグ・選出・予約・
    /// required・last_available・両 RNG) を含め、最後に両席の `available_commands` を計算する
    /// (自席はライブ計算 = ハンドラ登録の検証、相手席は snapshot)。
    #[doc(hidden)]
    pub fn obs_diff_dump(&mut self) -> J {
        let sides = J::Arr((0..2u8).map(|s| self.obs_side_dump(s)).collect());
        let avail = J::Arr(
            (0..2u8)
                .map(|s| cmd_names(&self.available_commands(s)))
                .collect(),
        );
        obj([
            ("turn", J::Int(self.turn as i64)),
            ("phase", phase_name(self.phase).into()),
            ("observer", self.observer.map(|o| J::Int(o as i64)).into()),
            ("from_observation", self.from_observation.into()),
            ("use_command_snapshot", self.use_command_snapshot.into()),
            ("seed", J::Int(self.seed as i64)),
            ("reseed_count", J::Int(self.reseed_count as i64)),
            ("rng", rng_fp(&self.rng)),
            ("decision_rng", rng_fp(&self.decision_rng)),
            ("sides", sides),
            ("available", avail),
        ])
    }

    fn obs_side_dump(&self, seat: u8) -> J {
        let st = self.state(seat);
        let ints = |v: &[u8]| J::Arr(v.iter().map(|&x| J::Int(x as i64)).collect());
        obj([
            ("active", st.active.map(|a| J::Int(a as i64)).into()),
            ("selected", ints(&st.selected)),
            ("reserved", cmd_names(&st.reserved)),
            (
                "required",
                st.required_command_type
                    .map(|t| {
                        J::from(match t {
                            CommandType::Any => "any",
                            CommandType::Move => "move",
                            CommandType::Switch => "switch",
                        })
                    })
                    .into(),
            ),
            ("last_available", cmd_names(&st.last_available)),
            ("team", J::Arr(st.team.iter().map(obs_mon_dump).collect())),
        ])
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
    use crate::state::{Command, CommandType, Phase, PokemonBuild, SwitchPolicy};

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

    /// 相手 3 技 (2 番目だけ公開) の盤面。相手の last_available に全種のコマンドを置く。
    fn remap_battle() -> Battle {
        let mut p1 = PokemonBuild::new(Species::Pikachu);
        p1.moves = [Move::Tackle, Move::Thunderbolt, Move::QuickAttack]
            .into_iter()
            .collect();
        let t1 = [p1, mon(Species::Magikarp, Move::Tackle)];
        let mut b = battle_teams(&[mon(Species::Pikachu, Move::Tackle)], &t1);
        let o = active(&b, 1);
        b.mon_mut(o).moves[1].revealed = true;
        b.states[1].last_available = [
            Command::Move(0),
            Command::Move(1),
            Command::Terastal(1),
            Command::Move(2),
            Command::Switch(1),
        ]
        .into_iter()
        .collect();
        b.states[1].reserved.push(Command::Move(1));
        b
    }

    /// `_mask_command`: 技添字の再マップ・未公開技/未公開控えの除去・予約クリア・required=Any。
    #[test]
    fn mask_command_remaps_move_indexes() {
        let mut b = remap_battle();
        b.phase = Phase::Action;
        let obs = b.build_observation(0);
        let st = obs.state(1);
        assert_eq!(
            st.last_available.as_slice(),
            &[Command::Move(0), Command::Terastal(0)]
        );
        assert!(st.reserved.is_empty());
        assert_eq!(st.required_command_type, Some(CommandType::Any));
        assert_eq!(obs.mon(active(&obs, 1)).moves.len(), 1);
        // 控えが公開済みなら交代は残る
        let mut b = remap_battle();
        b.phase = Phase::Action;
        b.states[1].team[1].revealed = true;
        let obs = b.build_observation(0);
        assert!(obs.state(1).last_available.contains(&Command::Switch(1)));
    }

    /// switch フェーズ: 後攻かつ生存なら required=Move で技だけに絞る。先攻なら None (絞らない)。
    #[test]
    fn mask_command_switch_phase_required() {
        let mut b = remap_battle();
        b.phase = Phase::Switch;
        b.states[1].team[1].revealed = true;
        b.tc.action_order = [0u8, 1].into_iter().collect();
        let obs = b.build_observation(0);
        let st = obs.state(1);
        assert_eq!(st.required_command_type, Some(CommandType::Move));
        assert!(st
            .last_available
            .iter()
            .all(|c| c.is_type(Some(CommandType::Move))));
        b.tc.action_order = [1u8, 0].into_iter().collect();
        let obs = b.build_observation(0);
        assert_eq!(obs.state(1).required_command_type, None);
        assert!(obs.state(1).last_available.contains(&Command::Switch(1)));
    }

    /// 代役: 観測の相手席は `obs_stub[seat]`。観測由来の盤面からの観測は素の複製 (再 mask・代役差し替えなし)。
    #[test]
    fn stub_and_observation_of_observation() {
        let mut b = remap_battle();
        b.phase = Phase::Action;
        b.policies = [SwitchPolicy::SharedRandom, SwitchPolicy::SharedRandom];
        b.obs_stub[0] = SwitchPolicy::FallbackCopy;
        let mut obs = b.build_observation(0);
        assert!(matches!(obs.policies[1], SwitchPolicy::FallbackCopy));
        assert!(matches!(obs.policies[0], SwitchPolicy::SharedRandom));
        obs.policies[1] = SwitchPolicy::FirstLegal;
        let mut o2 = obs.build_observation(1);
        assert_eq!(o2.observer, Some(0));
        assert!(matches!(o2.policies[1], SwitchPolicy::FirstLegal));
        // 自席 (席 0) は mask されない、ダンプも一致
        assert_eq!(o2.obs_diff_dump(), obs.clone().obs_diff_dump());
    }
}
