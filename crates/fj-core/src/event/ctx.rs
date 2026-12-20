//! コンテキスト (DESIGN §1.8, `core/context.py`)。型は契約、`impl CtxRoles` 本体は P2-B。

use fj_data::{Item, Role, Side};

use crate::state::{ActiveMove, AtkRole, Battle, HpReason, MonRef, StatReason};

/// `EventContext` (`core/context.py:90-125`)。
#[derive(Clone, Debug, Default)]
pub struct EventCtx {
    pub source: Option<MonRef>,
    pub target: Option<MonRef>,
    pub hp_reason: HpReason,
    pub stat_reason: StatReason,
    pub dry_run: bool,
    pub ignore_sticky_hold: bool,
    pub is_exchange: bool,
    /// ON_BERRY_CONSUMED で消費されたきのみ (`""` = Item::None)。
    pub item_name: Item,
    pub is_self_fling: bool,
}

impl EventCtx {
    pub fn source(m: MonRef) -> Self {
        EventCtx {
            source: Some(m),
            ..Default::default()
        }
    }
    pub fn target(m: MonRef) -> Self {
        EventCtx {
            target: Some(m),
            ..Default::default()
        }
    }
    /// `is_foe_target` (`:111`)。
    pub fn is_foe_target(&self) -> bool {
        self.source != self.target
    }
}

/// `AttackContext` (`core/context.py:127-180`)。
#[derive(Clone, Debug)]
pub struct AttackCtx {
    pub attacker: MonRef,
    pub defender: Option<MonRef>,
    pub mv: ActiveMove,
    /// 既定 1。
    pub hit_index: u8,
    /// 既定 1。
    pub hit_count: u8,
    pub critical: bool,
    pub fainted: bool,
    pub substitute_damage: i32,
    pub defender_hp_before_move: i32,
    pub secondary_effect_target: AtkRole,
    pub blocked_by_protect: bool,
    pub missed_hidden_target: bool,
    pub hp_reason: HpReason,
    pub stat_reason: StatReason,
    // ハンドラが ctx に動的に生やす属性 (全数 3)。derive で失われる → derive 時は None に戻す。
    /// `_angershell_hp_before` (`handlers/ability.py` いかりのこうら)。
    pub angershell_hp_before: Option<i32>,
    /// `_berserk_hp_before` (ぎゃくじょう)。
    pub berserk_hp_before: Option<i32>,
    /// `_shell_bell_total_damage` (かいがらのすず)。
    pub shell_bell_total_damage: Option<i32>,
}

impl AttackCtx {
    /// `AttackContext(attacker, defender, move, critical=...)` の既定値で生成。
    pub fn new(attacker: MonRef, defender: Option<MonRef>, mv: ActiveMove) -> Self {
        AttackCtx {
            attacker,
            defender,
            mv,
            hit_index: 1,
            hit_count: 1,
            critical: false,
            fainted: false,
            substitute_damage: 0,
            defender_hp_before_move: 0,
            secondary_effect_target: AtkRole::Defender,
            blocked_by_protect: false,
            missed_hidden_target: false,
            hp_reason: HpReason::None,
            stat_reason: StatReason::None,
            angershell_hp_before: None,
            berserk_hp_before: None,
            shell_bell_total_damage: None,
        }
    }
    /// `derive(**kw)` (`core/context.py:29-39`): dataclass フィールドのみコピー (動的属性 3 つは None)。
    pub fn derive(&self) -> Self {
        let mut c = self.clone();
        c.angershell_hp_before = None;
        c.berserk_hp_before = None;
        c.shell_bell_total_damage = None;
        c
    }
}

/// emit が ctx に要求する操作 (DESIGN §2.4)。
pub trait CtxRoles {
    /// `resolve_role(battle, "role:side")` (`core/context.py:45-86`)。
    /// mon が Some かつ side==foe なら「mon が actives に無ければ None、あれば foe(mon)」。
    /// ctx 型に無い role は codegen が静的に排除しているので unreachable で良い。
    fn resolve_role(&self, b: &Battle, role: Role, side: Side) -> Option<MonRef>;
}

impl CtxRoles for EventCtx {
    fn resolve_role(&self, b: &Battle, role: Role, side: Side) -> Option<MonRef> {
        todo!("P2-B: core/context.py:45-86 ({role:?} {side:?} {})", b.turn)
    }
}

impl CtxRoles for AttackCtx {
    fn resolve_role(&self, b: &Battle, role: Role, side: Side) -> Option<MonRef> {
        todo!("P2-B: core/context.py:45-86 ({role:?} {side:?} {})", b.turn)
    }
}
