//! ファイル上で空間IDを保持・操作するコレクション。
//!
//! 空間IDの集合は、値を持たない [`SpatialIdMap<()>`] として扱う。

mod io;
mod map;

pub use self::io::IoStats;
pub use self::map::{Iter, SpatialIdMap};
