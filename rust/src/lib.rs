#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(not(feature = "std"), no_std)]
#![deny(clippy::disallowed_methods)]
#![deny(clippy::perf)]
#![deny(clippy::needless_collect)]
#[macro_use]
extern crate alloc;

#[cfg(test)]
extern crate std;

// rustdoc 用の画像は crate に同梱せず、同じバージョンのタグを指す GitHub 上の URL を参照する。
// `![代替テキスト][ラベル]` から参照する、参照リンク定義を生成する。
#[cfg(local_doc_images)]
macro_rules! doc_image {
    ($label:literal, $path:literal) => {
        concat!("\n\n[", $label, "]: ", env!("DOC_BASE_URL"), "/", $path)
    };
}

#[cfg(not(local_doc_images))]
macro_rules! doc_image {
    ($label:literal, $path:literal) => {
        concat!(
            "\n\n[",
            $label,
            "]: https://raw.githubusercontent.com/AirBee-Project/spatial-id/v",
            env!("CARGO_PKG_VERSION"),
            "/",
            $path
        )
    };
}

/// 発生し得るすべてのエラーを`enum` 型として定義・集約。
mod error;

pub mod collection;
pub mod geometry;
mod id;
pub mod query;
pub mod time;

#[cfg(any(doc, doctest))]
pub mod _tutorial;

// derive マクロが生成するコードから参照する。公開 API ではない
#[doc(hidden)]
pub mod __private {
    pub use crate::collection::format::sealed::Sealed;
    pub use crate::query::expr::ExprValue;
    pub use alloc::{string::String, vec};
}

// derive マクロが生成する ::spatial_id のパスを、このクレートの内部でも解決させる
extern crate self as spatial_id;

pub use error::Error;
pub use error::StorageError;
pub use id::{
    FlexId, IntoRange, IntoSpatialIds, RangeId, Side, SingleId, SpatialId, SpatialIdError, Zoom,
    ZoomLevel,
};

#[allow(unused_imports)]
pub(crate) use error::{GeometryError, QueryError};

// クレート内部では、公開パスを書かずに短く参照する
#[allow(unused_imports)]
pub(crate) use collection::mem::{SpatialIdMap, SpatialIdSet};
#[allow(unused_imports)]
pub(crate) use geometry::constants::{WGS84_A, WGS84_E2, WGS84_F};
#[allow(unused_imports)]
pub(crate) use geometry::vec3::{
    traits::Vec3, vec3_ecef::Vec3Ecef, vec3_fractionalid::Vec3FractionalId,
};
#[allow(unused_imports)]
pub(crate) use geometry::*;
#[allow(unused_imports)]
pub(crate) use id::relative_flex_id::RelativeFlexId;
#[allow(unused_imports)]
pub(crate) use id::*;
#[allow(unused_imports)]
pub(crate) use query::{
    Query, QueryOutput, SafeValue, Source, merge_policy, merge_policy::MergePolicy,
};
#[allow(unused_imports)]
pub(crate) use time::{AllowedIntervals, Interval};
