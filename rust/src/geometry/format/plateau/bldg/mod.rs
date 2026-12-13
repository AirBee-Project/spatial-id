//! PLATEAU の建築物（`bldg`）。
//!
//! [`BldgFile`] で建築物の XML ファイル（`*_bldg_*.gml`）を読み込み、[`CoverSingleIds`] や
//! [`CoverRangeIds`] で空間IDに変換する。値には建築物ごとの [`BldgAttribute`] の参照が渡る。
//!
//! 建築物は LOD の高い順に、閉じた立体になる形状を使い、内部まで覆う。
//! どの LOD でも閉じなければ、面だけを覆う（[`BldgShape::Surfaces`]）。
//!
//! # 動作例
//! ```no_run
//! use spatial_id::geometry::CoverSingleIds;
//! use spatial_id::geometry::format::plateau::bldg::{BldgFile, BldgUsage};
//! use std::{fs::File, io::BufReader};
//!
//! let file = File::open("53394598_bldg_6697_op.gml").unwrap();
//! let bldg = BldgFile::from_reader(BufReader::new(file)).unwrap();
//!
//! // 空間ごとの建築物の用途。商業施設が占める空間だけを取り出す。
//! let usages = bldg.cover_map_with(24, |attribute| attribute.usage()).unwrap();
//! let commercial = usages.filter_values(&[Some(BldgUsage::Commercial)].into());
//! ```

mod attribute;
#[cfg(all(test, feature = "std"))]
mod sample_test;
#[cfg(test)]
mod test;

use alloc::vec::Vec;
use core::str::FromStr;

pub use attribute::{
    AreaClassificationType, BldgAttribute, BldgClass, BldgUsage, BuildingStructureType,
    DistrictsAndZonesType, FireproofStructureType, LandUseType, Lod1HeightType, LodType, RoofType,
    UrbanPlanType,
};

use super::Feature;
use super::geometry::{LodSurfaces, Surfaces};
use crate::geometry::format::HoledPolygon;
use crate::{CoverRangeIds, CoverSingleIds, Error, RangeId, SingleId, Solid, SpatialIdMap};

/// 建築物の XML ファイル（`*_bldg_*.gml`）全体。
///
/// 複数の建築物が同じ ID を覆う場合、[`CoverSingleIds::cover_map_with`] では後の建築物の値が残る。
#[derive(Debug, Clone, Default)]
pub struct BldgFile {
    pub buildings: Vec<Building>,
}

impl BldgFile {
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

impl FromStr for BldgFile {
    type Err = Error;

    /// XML を読み込む。XML として読めない場合だけエラーを返す。
    fn from_str(xml: &str) -> Result<Self, Error> {
        Ok(Self {
            buildings: Building::read_all(xml)?,
        })
    }
}

/// PLATEAU の建築物 1 件。
#[derive(Debug, Clone)]
pub struct Building {
    pub attribute: BldgAttribute,
    pub shape: BldgShape,
}

/// 建築物の形状。
#[derive(Debug, Clone)]
pub enum BldgShape {
    /// 閉じた立体。内部まで覆う。
    Solid(Solid),
    /// どの LOD でも閉じた立体にならなかった建築物の、最も高い LOD の面。
    Surfaces(Vec<HoledPolygon>),
}

impl BldgShape {
    /// LOD の高い順に、閉じた立体になるものを使う。
    fn from_lods(lods: LodSurfaces) -> Self {
        let mut highest = None;
        for polygons in lods.highest_first() {
            // Solid::new は面を消費するので、立体にならなかったときに使う最も高い LOD の面を残す。
            if highest.is_none() {
                highest = Some(polygons.clone());
            }
            if let Ok(solid) =
                Solid::new(polygons.into_iter().map(|p| p.exterior().clone()).collect())
            {
                return Self::Solid(solid);
            }
        }
        Self::Surfaces(highest.unwrap_or_default())
    }
}

impl CoverSingleIds for BldgShape {
    type Value<'a> = ();

    fn cover_single_ids_with<'a, V, F>(
        &'a self,
        z: impl Into<u8>,
        mut f: F,
    ) -> Result<impl Iterator<Item = (SingleId, V)> + 'a, Error>
    where
        V: Clone + 'a,
        F: FnMut(Self::Value<'a>) -> V + 'a,
    {
        let value = f(());
        let z: u8 = z.into();
        let (solid, surfaces) = match self {
            Self::Solid(solid) => (Some(solid.cover_single_ids(z)?), None),
            Self::Surfaces(polygons) => (None, Some(Surfaces(polygons).cover(z)?)),
        };
        Ok(solid
            .into_iter()
            .flatten()
            .chain(surfaces.into_iter().flatten())
            .map(move |id| (id, value.clone())))
    }
}

impl CoverRangeIds for BldgShape {
    fn cover_range_ids_with<'a, V, F>(
        &'a self,
        z: impl Into<u8>,
        mut f: F,
    ) -> Result<impl Iterator<Item = (RangeId, V)> + 'a, Error>
    where
        V: Clone + 'a,
        F: FnMut(Self::Value<'a>) -> V + 'a,
    {
        let value = f(());
        let z: u8 = z.into();
        let (solid, surfaces) = match self {
            Self::Solid(solid) => (Some(solid.cover_range_ids(z)?), None),
            Self::Surfaces(polygons) => (None, Some(Surfaces(polygons).cover(z)?)),
        };
        Ok(solid
            .into_iter()
            .flatten()
            .chain(surfaces.into_iter().flatten().map(RangeId::from))
            .map(move |id| (id, value.clone())))
    }
}

impl Feature for Building {
    type Attribute = BldgAttribute;
    type Id = RangeId;

    fn new(attribute: BldgAttribute, lods: LodSurfaces) -> Self {
        Self {
            attribute,
            shape: BldgShape::from_lods(lods),
        }
    }

    fn attribute(&self) -> &BldgAttribute {
        &self.attribute
    }

    fn single_ids(&self, z: u8) -> Result<impl Iterator<Item = SingleId>, Error> {
        self.shape.cover_single_ids(z)
    }

    fn map_ids(&self, z: u8) -> Result<impl Iterator<Item = RangeId>, Error> {
        self.shape.cover_range_ids(z)
    }
}

impl CoverSingleIds for BldgFile {
    type Value<'a> = &'a BldgAttribute;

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
        Building::cover_all(&self.buildings, f, move |b| Ok(b.single_ids(z)?.collect()))
    }

    fn cover_map_with<'a, V, F>(&'a self, z: impl Into<u8>, f: F) -> Result<SpatialIdMap<V>, Error>
    where
        V: PartialEq + Clone + Send + Sync + 'a,
        F: FnMut(Self::Value<'a>) -> V + 'a,
    {
        Building::cover_map_all(&self.buildings, z.into(), f)
    }
}

impl CoverRangeIds for BldgFile {
    fn cover_range_ids_with<'a, V, F>(
        &'a self,
        z: impl Into<u8>,
        f: F,
    ) -> Result<impl Iterator<Item = (RangeId, V)> + 'a, Error>
    where
        V: Clone + 'a,
        F: FnMut(Self::Value<'a>) -> V + 'a,
    {
        let z = z.into();
        Building::cover_all(&self.buildings, f, move |b| Ok(b.map_ids(z)?.collect()))
    }
}
