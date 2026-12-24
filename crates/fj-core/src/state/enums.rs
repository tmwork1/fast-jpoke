//! jpoke の Literal / Enum の Rust 版 (`types/literals.py`, `enums/*.py`)。
//! 所有: 契約 (指揮者)。値の追加・並び替えは jpoke と合わせること。

use fj_data::Item;

/// jpoke `Stat` (`types/literals.py`, `utils/constants.py:6`)。boosts 配列の添字。
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
#[repr(u8)]
pub enum Stat {
    Hp = 0,
    Atk = 1,
    Def = 2,
    Spa = 3,
    Spd = 4,
    Spe = 5,
    Accuracy = 6,
    Evasion = 7,
}

impl Stat {
    pub const ALL: [Stat; 8] = [
        Stat::Hp,
        Stat::Atk,
        Stat::Def,
        Stat::Spa,
        Stat::Spd,
        Stat::Spe,
        Stat::Accuracy,
        Stat::Evasion,
    ];
    /// jpoke のキー (`"hp"` 等)。
    pub const fn name(self) -> &'static str {
        [
            "hp", "atk", "def", "spa", "spd", "spe", "accuracy", "evasion",
        ][self as usize]
    }
    pub fn from_name(s: &str) -> Option<Stat> {
        Stat::ALL.iter().copied().find(|x| x.name() == s)
    }
    #[inline]
    pub const fn idx(self) -> usize {
        self as usize
    }
}

/// jpoke `Gender`。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Gender {
    /// `""`
    #[default]
    None,
    Male,
    Female,
}

/// jpoke `HPChangeReason` (`types/literals.py`)。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum HpReason {
    /// `""`
    #[default]
    None,
    MoveDamage,
    Sandstorm,
    Poison,
    Burn,
    Recoil,
    SelfAttack,
    PainSplit,
    SelfCost,
    FixedRecoil,
    BenchHeal,
    Drain,
    Perish,
    /// `"ability"` (jpoke の Literal 外。ゆうばく・うのミサイル)
    Ability,
}

/// jpoke `StatChangeReason`。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum StatReason {
    /// `""`
    #[default]
    None,
    /// `いかく`
    Intimidate,
    /// `ミラーアーマー`
    MirrorArmor,
    /// `たこがため` (ミラーアーマーで跳ね返せない)
    Octolock,
    /// `びんじょう`
    Opportunist,
    /// `ものまねハーブ`
    MirrorHerb,
    /// `ムラっけ` (jpoke の Literal 外)
    Moody,
    /// `ぎゃくじょう` (jpoke の Literal 外)
    Berserk,
    /// `あめまみれ` (jpoke の Literal 外)
    SyrupBomb,
}

/// jpoke `AbilityState` (`model/ability.py` の `state`)。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum AbilityStateKind {
    /// `""`
    #[default]
    None,
    Idle,
    Charged,
    Active,
    Inactive,
    CanAct,
    SkipNext,
}

/// jpoke `BoostSource`。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum BoostSource {
    #[default]
    None,
    Item,
    Field,
}

/// jpoke `BattlePhase`。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Phase {
    /// `""`
    #[default]
    None,
    Selection,
    Action,
    Switch,
}

/// jpoke `CommandType`。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CommandType {
    Any,
    Move,
    Switch,
}

/// jpoke `CriticalMode`。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum CriticalMode {
    #[default]
    Normal,
    Always,
    /// 確定急所 (急所率 1) 以外は急所にしない。探索専用 (jpoke に無い)。乱数の消費は `Normal` と同じ。
    GuaranteedOnly,
}

/// jpoke `DamageRollMode`。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum DamageRoll {
    #[default]
    Normal,
    Average,
    Max,
    Min,
}

/// jpoke `HpPolicy`。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum HpPolicy {
    #[default]
    KeepAbsolute,
    KeepRatio,
    Reset,
}

/// `AttackContext.secondary_effect_target` / `resolve_secondary_chance(target=)`。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum AtkRole {
    Attacker,
    #[default]
    Defender,
}

/// jpoke `Interrupt` (`enums/interrupt.py`)。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Interrupt {
    #[default]
    None,
    Pivot,
    Emergency,
    Fainted,
    EjectButton,
    EjectpackRequested,
    EjectpackOnAfterSwitch,
    EjectpackOnStart,
    EjectpackOnSwitch0,
    EjectpackOnSwitch1,
    EjectpackOnAfterMegaevolve,
    EjectpackOnAfterMove0,
    EjectpackOnAfterMove1,
    EjectpackOnTurnEnd,
}

impl Interrupt {
    /// `enums/interrupt.py` `requires_item_consumption`。
    pub fn requires_item_consumption(self) -> bool {
        self.required_item().is_some()
    }
    /// `required_item_name` (不要なら None)。EJECTPACK_REQUESTED も だっしゅつパック を返す (jpoke と同じ)。
    pub fn required_item(self) -> Option<Item> {
        match self {
            Interrupt::EjectButton => Some(Item::EjectButton),
            Interrupt::EjectpackOnAfterSwitch
            | Interrupt::EjectpackOnStart
            | Interrupt::EjectpackOnSwitch0
            | Interrupt::EjectpackOnSwitch1
            | Interrupt::EjectpackOnAfterMegaevolve
            | Interrupt::EjectpackOnAfterMove0
            | Interrupt::EjectpackOnAfterMove1
            | Interrupt::EjectpackOnTurnEnd => Some(Item::EjectPack),
            _ => None,
        }
    }
    /// `required_item_name` そのもの (EJECTPACK_REQUESTED は "だっしゅつパック")。
    pub fn required_item_name(self) -> Option<Item> {
        match self {
            Interrupt::EjectpackRequested => Some(Item::EjectPack),
            x => x.required_item(),
        }
    }
    pub fn ejectpack_on_switch(seat: u8) -> Interrupt {
        [Interrupt::EjectpackOnSwitch0, Interrupt::EjectpackOnSwitch1][seat as usize]
    }
    pub fn ejectpack_on_after_move(seat: u8) -> Interrupt {
        [
            Interrupt::EjectpackOnAfterMove0,
            Interrupt::EjectpackOnAfterMove1,
        ][seat as usize]
    }
}

/// jpoke `Command` (`enums/command.py`, 72 値)。添字は 0..=9。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Command {
    Struggle,
    Forced,
    Switch(u8),
    Move(u8),
    Terastal(u8),
    Megaevol(u8),
    Gigamax(u8),
    Zmove(u8),
}

impl Command {
    /// `Command.index` (特殊コマンドは 0)。
    pub fn index(self) -> u8 {
        use Command::*;
        match self {
            Struggle | Forced => 0,
            Switch(i) | Move(i) | Terastal(i) | Megaevol(i) | Gigamax(i) | Zmove(i) => i,
        }
    }
    /// `change_index`。
    pub fn change_index(self, i: u8) -> Command {
        use Command::*;
        match self {
            Struggle | Forced => self,
            Switch(_) => Switch(i),
            Move(_) => Move(i),
            Terastal(_) => Terastal(i),
            Megaevol(_) => Megaevol(i),
            Gigamax(_) => Gigamax(i),
            Zmove(_) => Zmove(i),
        }
    }
    /// `is_type`。None は jpoke の `None` (常に偽)。
    pub fn is_type(self, t: Option<CommandType>) -> bool {
        match t {
            None => false,
            Some(CommandType::Any) => true,
            Some(CommandType::Move) => !matches!(self, Command::Switch(_)),
            Some(CommandType::Switch) => matches!(self, Command::Switch(_)),
        }
    }
    /// STRUGGLE / FORCED も真 (jpoke `name[:-2] not in {SELECT, SWITCH}`)。
    pub fn is_move(self) -> bool {
        !matches!(self, Command::Switch(_))
    }
    pub fn is_switch(self) -> bool {
        matches!(self, Command::Switch(_))
    }
    pub fn is_regular_move(self) -> bool {
        matches!(self, Command::Move(_))
    }
    pub fn is_terastal(self) -> bool {
        matches!(self, Command::Terastal(_))
    }
    pub fn is_megaevol(self) -> bool {
        matches!(self, Command::Megaevol(_))
    }
    /// jpoke の `Command.name` (`"MOVE_0"` 等)。
    pub fn name(self) -> String {
        use Command::*;
        match self {
            Struggle => "STRUGGLE".into(),
            Forced => "FORCED".into(),
            Switch(i) => format!("SWITCH_{i}"),
            Move(i) => format!("MOVE_{i}"),
            Terastal(i) => format!("TERASTAL_{i}"),
            Megaevol(i) => format!("MEGAEVOL_{i}"),
            Gigamax(i) => format!("GIGAMAX_{i}"),
            Zmove(i) => format!("ZMOVE_{i}"),
        }
    }
    pub fn from_name(s: &str) -> Option<Command> {
        use Command::*;
        match s {
            "STRUGGLE" => return Some(Struggle),
            "FORCED" => return Some(Forced),
            _ => {}
        }
        let (p, i) = s.rsplit_once('_')?;
        let i: u8 = i.parse().ok().filter(|i| *i <= 9)?;
        Some(match p {
            "SWITCH" => Switch(i),
            "MOVE" => Move(i),
            "TERASTAL" => Terastal(i),
            "MEGAEVOL" => Megaevol(i),
            "GIGAMAX" => Gigamax(i),
            "ZMOVE" => Zmove(i),
            _ => return None,
        })
    }
}
