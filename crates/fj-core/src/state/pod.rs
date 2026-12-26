//! ヒープを持たない状態型 (Pokemon / PlayerState 等) の `Clone` = ビット複製。
//!
//! 探索は分岐ごとに Battle を複製する (1 分岐 1 回)。derive の Clone は ArrayVec を要素ごとに複製し、
//! 小さな memcpy 呼び出しが積み重なって探索時間の 2 割強を占めていた (S5-BENCH のプロファイル)。
//! これらの型は `Copy` な値と、`Copy` 要素の `ArrayVec` だけから成る (ヒープ・Drop を持つ値なし) ので、
//! `ptr::read` (= 1 回の memcpy) で複製して等価。
//!
//! 健全性は下の `check_*` が保証する: 構造体を `..` なしで分解して全フィールドの型を検査するので、
//! フィールドを追加すると (その型が `Copy` / `Pod` でなければ) コンパイルエラーになる。

use arrayvec::ArrayVec;

use super::memory::SwitchMem;
use super::player::{BatonData, PlayerState};
use super::pokemon::Pokemon;

/// ビット複製で clone してよい型 (ヒープ・Drop を持つ値を含まない)。`check_*` で検査した型にだけ実装する。
///
/// # Safety
/// 実装する型の全フィールドが `Copy` か `Pod`、またはそれらを要素とする `ArrayVec` / `Option` であること。
pub(crate) unsafe trait Pod: Sized {
    #[inline(always)]
    fn pod_clone(&self) -> Self {
        // SAFETY: trait の契約 (ヒープ・Drop を持つ値を含まない) により、ビット複製は独立した等価な値。
        // ArrayVec の未初期化領域は MaybeUninit のまま複製される。
        unsafe { std::ptr::read(self) }
    }
}

#[inline(always)]
fn c<T: Copy>(_: &T) {}
#[inline(always)]
fn v<T: Copy, const N: usize>(_: &ArrayVec<T, N>) {}
#[inline(always)]
fn ov<T: Copy, const N: usize>(_: &Option<ArrayVec<T, N>>) {}
#[inline(always)]
fn p<T: Pod>(_: &T) {}
#[inline(always)]
fn vp<T: Pod, const N: usize>(_: &ArrayVec<T, N>) {}
#[inline(always)]
fn op<T: Pod>(_: &Option<T>) {}

unsafe impl Pod for SwitchMem {}
#[allow(dead_code)]
fn check_switch_mem(x: &SwitchMem) {
    let SwitchMem {
        failed_or_immobile,
        acted,
        pp_consumed_moves,
        ability_override_type,
        volatile_override_type,
        move_override_types,
        added_types,
        removed_types,
        transform_types,
        transform_weight,
        pre_transform_moves,
        pre_transform_gender,
        paradox_boost_stat,
        paradox_boost_source,
        times_hit,
    } = x;
    c(failed_or_immobile);
    c(acted);
    v(pp_consumed_moves);
    c(ability_override_type);
    c(volatile_override_type);
    ov(move_override_types);
    v(added_types);
    v(removed_types);
    ov(transform_types);
    c(transform_weight);
    ov(pre_transform_moves);
    c(pre_transform_gender);
    c(paradox_boost_stat);
    c(paradox_boost_source);
    c(times_hit);
}

unsafe impl Pod for Pokemon {}
#[allow(dead_code)]
fn check_pokemon(x: &Pokemon) {
    let Pokemon {
        species,
        base,
        gender,
        nature,
        level,
        ivs,
        evs,
        stats,
        tera_type,
        is_terastallized,
        ability,
        base_ability,
        item,
        moves,
        revealed,
        hp,
        ailment,
        volatiles,
        boosts,
        last_move,
        selected_move,
        pp_consumed_move,
        mem_turn,
        mem_switch,
        mem_battle,
    } = x;
    c(species);
    c(base);
    c(gender);
    c(nature);
    c(level);
    c(ivs);
    c(evs);
    c(stats);
    c(tera_type);
    c(is_terastallized);
    c(ability);
    c(base_ability);
    c(item);
    v(moves);
    c(revealed);
    c(hp);
    c(ailment);
    v(volatiles);
    c(boosts);
    c(last_move);
    c(selected_move);
    c(pp_consumed_move);
    c(mem_turn);
    p(mem_switch);
    c(mem_battle);
}

unsafe impl Pod for BatonData {}
#[allow(dead_code)]
fn check_baton(x: &BatonData) {
    let BatonData { boosts, volatiles } = x;
    c(boosts);
    v(volatiles);
}

unsafe impl Pod for PlayerState {}
#[allow(dead_code)]
fn check_player(x: &PlayerState) {
    let PlayerState {
        team,
        selected,
        active,
        reserved,
        last_available,
        required_command_type,
        interrupt,
        has_switched,
        switched_in_by_faint,
        baton_pass,
        last_move_succeeded,
        ally_fainted_turn,
        total_fainted_count,
    } = x;
    vp(team);
    v(selected);
    c(active);
    v(reserved);
    v(last_available);
    c(required_command_type);
    c(interrupt);
    c(has_switched);
    c(switched_in_by_faint);
    op(baton_pass);
    c(last_move_succeeded);
    c(ally_fainted_turn);
    c(total_fainted_count);
}

macro_rules! pod_clone_impl {
    ($($t:ty),*) => {$(
        impl Clone for $t {
            #[inline]
            fn clone(&self) -> Self {
                self.pod_clone()
            }
        }
    )*};
}
pod_clone_impl!(SwitchMem, Pokemon, BatonData, PlayerState);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{MoveSlot, PokemonBuild};
    use fj_data::{Move, Species};

    /// ビット複製は独立した値 (片方の変更が他方に及ばない) で、全フィールドが等しい。
    #[test]
    fn pod_clone_is_independent_copy() {
        let mut b = PokemonBuild::new(Species::from_index(0).unwrap());
        b.moves = [Move::from_index(1).unwrap()].into_iter().collect();
        let mut m = Pokemon::new(&b);
        m.mem_switch.pre_transform_moves = Some(
            [MoveSlot::new(Move::from_index(2).unwrap())]
                .into_iter()
                .collect(),
        );
        let mut st = PlayerState::new([m.clone(), m].into_iter().collect());
        st.selected.push(1);
        let c = st.clone();
        st.team[0].hp = 1;
        st.team[1]
            .moves
            .push(MoveSlot::new(Move::from_index(3).unwrap()));
        st.selected.clear();
        assert_ne!(c.team[0].hp, 1);
        assert_eq!(c.team[1].moves.len(), 1);
        assert_eq!(c.selected.as_slice(), &[1]);
        assert_eq!(
            format!("{:?}", c.team[0].mem_switch),
            format!("{:?}", st.team[1].mem_switch)
        );
    }
}
