//! ハンドラ値 (DESIGN §1.9, `core/handler.py:19-26`)。所有: 契約 (P2-B は追加メソッドのみ可)。

use arrayvec::ArrayVec;

use crate::state::Stat;

/// `HandlerReturn(value, stop_event)`。
#[derive(Clone, Debug, PartialEq)]
pub struct HR<V> {
    pub value: V,
    pub stop: bool,
}

impl<V> HR<V> {
    /// `HandlerReturn(value=v)`。
    #[inline]
    pub fn cont(value: V) -> Self {
        HR { value, stop: false }
    }
    /// `HandlerReturn(value=v, stop_event=True)`。
    #[inline]
    pub fn stop(value: V) -> Self {
        HR { value, stop: true }
    }
}

/// ランク変化 dict (挿入順を保持: ログ payload・適用順に影響)。空 = Python の偽。
pub type StatDelta = ArrayVec<(Stat, i8), 8>;

/// 同じ emit チェーンで bool/int/dict が混在するイベント (ON_HIT/ON_DAMAGE_HIT/ON_STATUS_HIT/ON_MOVE_KO) の値。
#[derive(Clone, Debug, PartialEq, Default)]
pub enum PyVal {
    #[default]
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Stats(StatDelta),
}

impl PyVal {
    /// Python の truthiness。
    pub fn truthy(&self) -> bool {
        match self {
            PyVal::None => false,
            PyVal::Bool(b) => *b,
            PyVal::Int(i) => *i != 0,
            PyVal::Float(f) => *f != 0.0,
            PyVal::Stats(s) => !s.is_empty(),
        }
    }
    /// `isinstance(v, bool)`。
    pub fn is_bool(&self) -> bool {
        matches!(self, PyVal::Bool(_))
    }
    /// int として読む (bool は 0/1、Python と同じ)。
    pub fn as_int(&self) -> Option<i64> {
        match self {
            PyVal::Bool(b) => Some(*b as i64),
            PyVal::Int(i) => Some(*i),
            _ => None,
        }
    }
}
