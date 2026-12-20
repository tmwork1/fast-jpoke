//! `handlers/item.py`: 英字始まりのハンドラと、行をまたぐ共通ヘルパ (H-it 所有。初期版は指揮者, docs/PHASE3.md)。

use crate::handlers::prelude::*;

/// `announce_item_triggered` (`handlers/item.py:50`)。
pub fn announce_item_triggered(b: &mut Battle, c: &mut EventCtx, v: ()) -> HR<()> {
    _announce_item_triggered(b, c.source.expect("announce_item_triggered: source が無い"));
    HR::cont(v)
}

/// `_announce_item_triggered` (`:54`): `item.revealed = True` + ITEM_TRIGGERED (`item.name`)。
pub fn _announce_item_triggered(b: &mut Battle, mon: MonRef) {
    let m = b.mon_mut(mon);
    m.item.revealed = true;
    let item = m.item.name();
    b.log(
        LogSrc::Mon(mon),
        LogCode::ItemTriggered,
        Payload::Item {
            item,
            reason: ReasonStr::Empty,
        },
    );
}
