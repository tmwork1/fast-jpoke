//! Registry = EventManager.handlers (DESIGN §2.3, `core/event_manager.py:96-129`)。
//! 型は契約、本体は P2-B。

use arrayvec::ArrayVec;
use fj_data::{Ability, Ailment, Field, Item, Move, Volatile};

use super::gen_events::EventId;
use super::gen_handlers::HandlerKey;
use crate::state::{Battle, Subject};

/// 登録エントリ。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entry {
    pub ev: EventId,
    pub key: HandlerKey,
    pub subject: Subject,
}

/// 全イベント共通の登録順リスト (on = push, off = retain)。
/// jpoke のイベント別リストの順序 = 全体の登録順をイベントで絞ったもの なので単一リストで同値。
#[derive(Clone, Debug)]
pub struct Registry {
    pub entries: ArrayVec<Entry, 128>,
    /// 空振り判定用 (イベント別の登録数)。
    pub ev_count: [u8; EventId::COUNT],
}

impl Default for Registry {
    fn default() -> Self {
        Registry {
            entries: ArrayVec::new(),
            ev_count: [0; EventId::COUNT],
        }
    }
}

impl Registry {
    /// `EventManager.on` (`core/event_manager.py:96`)。重複登録も保持する。
    pub fn on(&mut self, ev: EventId, key: HandlerKey, subject: Subject) {
        todo!("P2-B: core/event_manager.py:96 ({ev:?} {key:?} {subject:?})")
    }
    /// `EventManager.off` (`:111-129`): `(handler == h and subject == s)` の**全エントリ**を消す。
    pub fn off(&mut self, ev: EventId, key: HandlerKey, subject: Subject) {
        todo!("P2-B: core/event_manager.py:111 ({ev:?} {key:?} {subject:?})")
    }
    #[inline]
    pub fn has_any(&self, ev: EventId) -> bool {
        self.ev_count[ev as usize] != 0
    }
}

/// ハンドラを持つ効果 (`GameEffect` サブクラス)。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EffectRef {
    Ability(Ability),
    Item(Item),
    Move(Move),
    Ailment(Ailment),
    Volatile(Volatile),
    Field(Field),
}

impl Battle {
    /// `GameEffect.register_handlers` (`model/effect.py:147-166`):
    /// **効果が `enabled()` でなければ何もしない** (ability/item は subject の現在の状態の disabled を見る。
    /// 呼び出し側が効果状態を渡す: `enabled`)。有効なら `gen_handlers::effect_handlers(eff)` を順に on。
    pub fn register_effect(&mut self, eff: EffectRef, enabled: bool, subject: Subject) {
        todo!("P2-B: model/effect.py:147 ({eff:?} {enabled} {subject:?})")
    }
    /// `GameEffect.unregister_handlers` (`model/effect.py:168`): 有効/無効に関係なく各 (ev,key) を off。
    pub fn unregister_effect(&mut self, eff: EffectRef, subject: Subject) {
        todo!("P2-B: model/effect.py:168 ({eff:?} {subject:?})")
    }
}
