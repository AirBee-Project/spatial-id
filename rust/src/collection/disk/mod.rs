//! ファイル上で空間IDを保持・操作するコレクション。
//!
//! 空間IDの集合は、値を持たない [`SpatialIdMap<()>`] として扱う。

mod core;
mod io;
mod map;

pub use self::map::SpatialIdMap;
pub use self::{core::Iter, io::IoStats};
pub use crate::collection::{DiskValue, ValueType};
