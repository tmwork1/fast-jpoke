//! `BattleOption` / `TestOption` (`core/battle.py:55-112`)。所有: P2-A。

use super::enums::{CriticalMode, DamageRoll};

/// `core/battle.py:81-112` BattleOption。
#[derive(Clone, Debug)]
pub struct BattleOption {
    pub mega_evolution: bool,
    pub terastal: bool,
    pub critical_mode: CriticalMode,
    pub damage_roll: DamageRoll,
    pub accuracy_fix_threshold: Option<i32>,
    pub effect_chance_threshold: Option<f64>,
    pub double_battle: bool,
    pub open_sheet: bool,
    /// 探索専用 (jpoke に無い): 行動判定・特性・持続ターンなどを、抽選せず最も起こりやすい結果にする (`state/event_rng.rs`)。
    pub likely_events: bool,
}

impl Default for BattleOption {
    /// jpoke の既定値 (`core/battle.py:81-112` を確認して合わせること)。
    fn default() -> Self {
        BattleOption {
            mega_evolution: true,
            terastal: true,
            critical_mode: CriticalMode::Normal,
            damage_roll: DamageRoll::Normal,
            accuracy_fix_threshold: None,
            effect_chance_threshold: None,
            double_battle: false,
            open_sheet: false,
            likely_events: false,
        }
    }
}

/// `core/battle.py:55-78` TestOption (jpoke テスト移植用)。
#[derive(Clone, Debug, Default)]
pub struct TestOption {
    pub accuracy: Option<i32>,
    pub trigger_ailment: Option<bool>,
    pub trigger_volatile: Option<bool>,
    pub secondary_chance: Option<f64>,
}
