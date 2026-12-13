//! disk 形式のファイルを HTTP の Range リクエストで読む、読み取り専用のコレクション。
//!
//! 空間IDの集合は、値を持たない [`SpatialIdMap<()>`] として扱う。
mod map;
mod tree;

pub use self::map::SpatialIdMap;
pub use crate::collection::{DiskValue, ValueType};
