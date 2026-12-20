//! jpoke `handlers/move_status.py` のハンドラ。関数名の先頭文字の五十音行でファイルを分ける (DESIGN §6.1)。
//! 英字・記号始まりと行をまたぐ共通ヘルパは `common.rs`。パスは `handlers::move_status::<fn>` で平坦。
// 空の行ファイルの glob 再エクスポートは unused 警告になるため許容。
#![allow(unused_imports)]

pub mod a;
pub mod common;
pub mod ha;
pub mod ka;
pub mod ma;
pub mod na;
pub mod ra;
pub mod sa;
pub mod ta;
pub mod wa;
pub mod ya;

pub use a::*;
pub use common::*;
pub use ha::*;
pub use ka::*;
pub use ma::*;
pub use na::*;
pub use ra::*;
pub use sa::*;
pub use ta::*;
pub use wa::*;
pub use ya::*;
