//! jpoke `handlers/move.py` (技ハンドラ共通関数。登録されているものは codegen が `handlers::common::<名>` で呼ぶ)
//! と、モジュールをまたぐ共通ユーティリティ。**指揮者のみ編集** (追加要望は依頼, DESIGN §8.2)。
//!
//! 移植予定 (jpoke `handlers/move.py`):
//! `modify_attacker_stats` (:52, isinstance(value,bool) 分岐 :64-67), `modify_defender_stats` (:77),
//! `apply_ailment_to_defender` (:103), `apply_volatile_to_attacker` (:117), `apply_volatile_to_defender` (:135),
//! `apply_confusion_to_defender` (:150), `get_forced_switch_commands_at` (:163), `gravity_restricted_fail` (:186),
//! `charge_into_volatile` (:201, HandlerArg::Volatile 付き = jpoke lambda), `suppress_pp_on_charge_continuation` (:228)。
//!
//! HandlerArg::Volatile 付きで登録されたハンドラは `fn(b, c, v, name: Volatile) -> HR<V>` (codegen が第 4 引数を渡す)。

#[allow(unused_imports)]
use crate::handlers::prelude::*;
