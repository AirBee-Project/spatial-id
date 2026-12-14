//! 空間IDの集合 `SpatialIdSet` と、空間IDごとに値を持つマップ `SpatialIdMap`。

#[cfg(feature = "disk")]
pub mod disk;
pub(crate) mod format;
#[cfg(feature = "http")]
pub mod http;
mod iter;
pub(crate) mod json;
pub mod mem;
pub(crate) mod time_interval;
pub(crate) mod time_reconstruct;

pub use self::format::{DiskValue, ValueType};
pub use self::iter::{SpatialIdItem, SpatialIdIter, SpatialIdStream};
pub use spatial_id_derive::DiskValue;

#[cfg(test)]
#[allow(unused_imports)]
pub(crate) use self::mem::set;
