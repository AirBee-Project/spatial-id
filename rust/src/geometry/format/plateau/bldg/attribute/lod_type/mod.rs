#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 建築物モデルの LOD 詳細区分（`uro:lodType`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`Building_lodType.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_02/toc4_02_04/toc4_02_04_02/Building_lodType_xml/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum LodType {
    /// `2.0`: LOD2.0
    Lod2_0,
    /// `2.1`: LOD2.1
    Lod2_1,
    /// `2.2`: LOD2.2
    Lod2_2,
    /// `3.0`: LOD3.0
    Lod3_0,
    /// `3.1`: LOD3.1
    Lod3_1,
    /// `3.2`: LOD3.2
    Lod3_2,
    /// `3.3`: LOD3.3
    Lod3_3,
    /// `4.0`: LOD4.0
    Lod4_0,
    /// `4.1`: LOD4.1
    Lod4_1,
    /// `4.2`: LOD4.2
    Lod4_2,
}

impl LodType {
    /// `Building_lodType.xml` のコード値を返す。
    pub const fn code(self) -> &'static str {
        match self {
            Self::Lod2_0 => "2.0",
            Self::Lod2_1 => "2.1",
            Self::Lod2_2 => "2.2",
            Self::Lod3_0 => "3.0",
            Self::Lod3_1 => "3.1",
            Self::Lod3_2 => "3.2",
            Self::Lod3_3 => "3.3",
            Self::Lod4_0 => "4.0",
            Self::Lod4_1 => "4.1",
            Self::Lod4_2 => "4.2",
        }
    }
}

impl FromStr for LodType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "2.0" => Ok(Self::Lod2_0),
            "2.1" => Ok(Self::Lod2_1),
            "2.2" => Ok(Self::Lod2_2),
            "3.0" => Ok(Self::Lod3_0),
            "3.1" => Ok(Self::Lod3_1),
            "3.2" => Ok(Self::Lod3_2),
            "3.3" => Ok(Self::Lod3_3),
            "4.0" => Ok(Self::Lod4_0),
            "4.1" => Ok(Self::Lod4_1),
            "4.2" => Ok(Self::Lod4_2),
            _ => Err(()),
        }
    }
}
