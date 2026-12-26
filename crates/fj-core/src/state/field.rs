//! 場の状態 (DESIGN §1.7, `model/field.py`, `core/field_manager.py`)。所有: P2-A (型)、P2-E (操作は engine/field.rs)。

use fj_data::{Field, FieldKind, GlobalField, SideField, Terrain, Weather};

use super::effects::Disabled;

/// `model/field.py` Field の可変部。`is_active = count > 0`。
#[derive(Clone, Copy, Debug, Default, Hash)]
pub struct FieldSlot {
    pub count: i8,
    /// ねがいごと用。
    pub heal: u16,
    /// みらいよち・はめつのねがい用。
    pub damage: u16,
    pub revealed: bool,
    pub disabled: Disabled,
}

impl FieldSlot {
    #[inline]
    pub fn is_active(&self) -> bool {
        self.count > 0
    }
}

/// 排他場 (天候・地形, `ExclusiveFieldManager` `core/field_manager.py:136-264`)。owners=(0,1)。
/// slot 添字は `Weather as usize` / `Terrain as usize` (0 = なし、未使用)。
#[derive(Clone, Debug, Hash)]
pub struct ExclusiveField<Id: Copy, const N: usize> {
    pub current: Id,
    pub slots: [FieldSlot; N],
    pub change_version: u32,
}

/// 重ね場 (全体: owners=(0,1), サイド: owners=(seat,), `StackableFieldManager` `:265-333`)。
#[derive(Clone, Debug, Hash)]
pub struct StackField<const N: usize> {
    pub slots: [FieldSlot; N],
}

pub type WeatherField = ExclusiveField<Weather, { Weather::COUNT }>;
pub type TerrainField = ExclusiveField<Terrain, { Terrain::COUNT }>;
pub type GlobalFields = StackField<{ GlobalField::COUNT }>;
pub type SideFields = StackField<{ SideField::COUNT }>;

impl<Id: Copy, const N: usize> ExclusiveField<Id, N> {
    pub fn new(none: Id) -> Self {
        ExclusiveField {
            current: none,
            slots: [FieldSlot::default(); N],
            change_version: 0,
        }
    }
}

impl<const N: usize> Default for StackField<N> {
    fn default() -> Self {
        StackField {
            slots: [FieldSlot::default(); N],
        }
    }
}

/// 統合 Field id → 種別 (fj-data `Field::kind`)。
pub fn field_kind(f: Field) -> FieldKind {
    f.kind()
}
