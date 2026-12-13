//! PLATEAU の交通（`tran`）。道路、鉄道、広場、徒歩道。
//!
//! [`TranFile`] で交通の XML ファイル（`*_tran_*.gml`）を読み込み、[`CoverSingleIds`] で
//! 空間IDに変換する。値には地物ごとの [`TranAttribute`] の参照が渡る。
//!
//! 地物は面として覆う。面を持つ LOD のうち最も高いものを使い、`TrafficArea` などの子地物の面は
//! 親の地物に含める。
//!
//! # 動作例
//! ```no_run
//! use spatial_id::geometry::CoverSingleIds;
//! use spatial_id::geometry::format::plateau::tran::{TranClass, TranFile};
//! use std::{fs::File, io::BufReader};
//!
//! let file = File::open("53394598_tran_6697_op.gml").unwrap();
//! let tran = TranFile::from_reader(BufReader::new(file)).unwrap();
//!
//! // 道路かどうかを値として付ける。
//! let roads = tran
//!     .cover_map_with(24, |attribute| attribute.class() == Some(TranClass::Road))
//!     .unwrap();
//! ```

mod attribute;
#[cfg(all(test, feature = "std"))]
mod sample_test;
#[cfg(test)]
pub(super) mod test;

use alloc::vec::Vec;
use core::str::FromStr;

pub use attribute::{
    RailwayFunction, RoadLodType, RoadSectionType, RoadWidthType, SquareFunction, TrackFunction,
    TranAttribute, TranClass, TranFunction, TranUsage,
};

use super::Feature;
use super::geometry::{LodSurfaces, Surfaces};
use crate::geometry::format::HoledPolygon;
use crate::{CoverSingleIds, Error, SingleId, SpatialIdMap};

/// 交通の XML ファイル（`*_tran_*.gml`）全体。
///
/// 複数の地物が同じ ID を覆う場合、[`CoverSingleIds::cover_map_with`] では後の地物の値が残る。
#[derive(Debug, Clone, Default)]
pub struct TranFile {
    pub transportations: Vec<Transportation>,
}

impl TranFile {
    /// XML を読み込む。全体を文字列に読んでから [`str::parse`] と同じように読む。
    #[cfg(feature = "std")]
    pub fn from_reader(mut reader: impl std::io::Read) -> Result<Self, Error> {
        use alloc::string::ToString;
        let mut xml = alloc::string::String::new();
        reader
            .read_to_string(&mut xml)
            .map_err(|err| crate::GeometryError::InvalidXml {
                message: err.to_string(),
            })?;
        xml.parse()
    }
}

impl FromStr for TranFile {
    type Err = Error;

    /// XML を読み込む。XML として読めない場合だけエラーを返す。
    ///
    /// 形状は面を持つ LOD のうち最も高いものを使い、`TrafficArea` などの子地物の面は親の地物に含める。
    /// 子地物の属性は、親の [`TranAttribute::element`] の子要素として残る。
    fn from_str(xml: &str) -> Result<Self, Error> {
        Ok(Self {
            transportations: Transportation::read_all(xml)?,
        })
    }
}

/// PLATEAU の交通の地物 1 件（`Road`、`Railway`、`Square`、`Track`）。
#[derive(Debug, Clone)]
pub struct Transportation {
    pub attribute: TranAttribute,
    pub surfaces: Vec<HoledPolygon>,
}

impl Feature for Transportation {
    type Attribute = TranAttribute;
    type Id = SingleId;

    /// 面を持つ LOD のうち、最も高いものを使う。
    fn new(attribute: TranAttribute, lods: LodSurfaces) -> Self {
        Self {
            attribute,
            surfaces: lods.highest_first().next().unwrap_or_default(),
        }
    }

    fn attribute(&self) -> &TranAttribute {
        &self.attribute
    }

    fn single_ids(&self, z: u8) -> Result<impl Iterator<Item = SingleId>, Error> {
        Ok(Surfaces(&self.surfaces).cover(z)?.into_iter())
    }

    fn map_ids(&self, z: u8) -> Result<impl Iterator<Item = SingleId>, Error> {
        self.single_ids(z)
    }
}

impl CoverSingleIds for TranFile {
    type Value<'a> = &'a TranAttribute;

    fn cover_single_ids_with<'a, V, F>(
        &'a self,
        z: impl Into<u8>,
        f: F,
    ) -> Result<impl Iterator<Item = (SingleId, V)> + 'a, Error>
    where
        V: Clone + 'a,
        F: FnMut(Self::Value<'a>) -> V + 'a,
    {
        let z = z.into();
        Transportation::cover_all(&self.transportations, f, move |t| {
            Ok(t.single_ids(z)?.collect())
        })
    }

    fn cover_map_with<'a, V, F>(&'a self, z: impl Into<u8>, f: F) -> Result<SpatialIdMap<V>, Error>
    where
        V: PartialEq + Clone + Send + Sync + 'a,
        F: FnMut(Self::Value<'a>) -> V + 'a,
    {
        Transportation::cover_map_all(&self.transportations, z.into(), f)
    }
}
