//! 参照型 (DESIGN §1.2)。所有: 契約。
//!
//! jpoke はポケモンの同一性 (`is` / 既定 `__eq__`) で比較する箇所が多い
//! (`core/event_manager.py:230` 等)。Rust では `MonRef` の等値で置換する。

/// ポケモンの同一性 = (席, team 添字)。bit4 = 席 (0/1)、bit3..0 = team index (0..5)。
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct MonRef(pub u8);

impl MonRef {
    #[inline]
    pub const fn new(seat: u8, team_idx: u8) -> MonRef {
        MonRef((seat << 4) | team_idx)
    }
    #[inline]
    pub const fn seat(self) -> u8 {
        self.0 >> 4
    }
    #[inline]
    pub const fn idx(self) -> u8 {
        self.0 & 0x0f
    }
    /// `Battle::computing_speed` 等のビット集合用 (0..12)。
    #[inline]
    pub const fn bit(self) -> u16 {
        1 << (self.seat() * 6 + self.idx())
    }
}

/// ハンドラの主体 (`RegisteredHandler.registered_subject`, `core/handler.py:72-126`)。
/// `Seat(i)` は「その席の現在の active」。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Subject {
    Mon(MonRef),
    Seat(u8),
}
