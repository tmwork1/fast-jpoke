//! ハンドラ (DESIGN §6, §8.2-8.3)。Python `jpoke/handlers/<mod>.py` の関数 → 同名の Rust 関数 (日本語識別子のまま)。
//!
//! - シグネチャ: `pub fn <name>(b: &mut Battle, c: &mut <Ctx>, v: <Val>) -> HR<<Val>>`
//!   (`<Ctx>/<Val>` は登録イベントの型 = `event::ev::<Event>` の `EventSig::Ctx/Val`、一覧は gen_events.rs)。
//! - 同じ Python 関数が値型の異なる複数イベントに登録されている場合は `<name>__<EVENT名>` (例 `foo__ON_HIT`) を別に定義する。
//!   codegen はまず `<name>__<EVENT>` を、無ければ `<name>` を探す。
//! - `HandlerArg::Volatile(x)` 付き (jpoke lambda) は第 4 引数 `name: Volatile` を取る。
//! - 関数を足したら `tools/codegen/gen_core.py` を再実行 (gen_dispatch.rs が更新される)。
//! - jpoke `handlers/move.py` は Rust の予約語回避のため `handlers::common`。
//! - 未移植ハンドラは `unported` (§8.3)。

pub mod ability;
pub mod ability_paradox;
pub mod ailment;
pub mod common;
pub mod field;
pub mod item;
pub mod lethal;
pub mod move_attack;
pub mod move_status;
#[cfg(test)]
pub mod test_util;
pub mod volatile;

use crate::event::{HandlerKey, HR};
use crate::state::Battle;

/// ハンドラ実装で使う名前一式。
pub mod prelude {
    pub use crate::engine::{AilmentOpts, DamageRolls, HpDelta};
    pub use crate::event::{ev, AttackCtx, EventCtx, PyVal, StatDelta, HR};
    pub use crate::handlers::common::*;
    pub use crate::log::{LogCode, LogSrc, Payload, ReasonStr};
    pub use crate::py::*;
    pub use crate::state::{
        ActiveMove, AtkRole, Battle, CmdList, Command, HpReason, MonRef, Stat, StatReason,
        VolatileInit,
    };
    pub use fj_data::{
        Ability, AbilityFlag, Ailment, DisableReason, Field, GlobalField, Item, Move, MoveCategory,
        MoveFlag, MoveTarget, SideField, Species, Terrain, Type, Volatile, Weather,
    };
}

/// 未移植ハンドラ (DESIGN §8.3): `b.unsupported = true` を立てて値を素通しする。
/// feature `panic-unported` で panic (移植漏れの検出用)。
#[cold]
pub fn unported<V>(b: &mut Battle, key: HandlerKey, v: V) -> HR<V> {
    if cfg!(feature = "panic-unported") {
        let m = key.meta();
        panic!("unported handler: key={} {:?} {:?}", key.0, m.event, m.func);
    }
    b.unsupported = true;
    HR::cont(v)
}

impl Battle {
    /// チーム構築時に「チーム内の効果 (特性・道具・技) のハンドラが全て移植済みか」を静的判定 (DESIGN §8.3)。
    /// gen_dispatch の移植状況表 (codegen 追加予定) を引く。
    pub fn check_supported(&self, seat: u8) -> bool {
        use crate::event::gen_dispatch::is_ported;
        use crate::event::{effect_handlers, EffectRef};
        let all = |e: EffectRef| effect_handlers(e).iter().all(|&(_, k)| is_ported(k));
        self.states[seat as usize].team.iter().all(|p| {
            all(EffectRef::Ability(p.ability.id))
                && all(EffectRef::Item(p.item.id))
                && p.moves.iter().all(|m| all(EffectRef::Move(m.id)))
        })
    }
}
