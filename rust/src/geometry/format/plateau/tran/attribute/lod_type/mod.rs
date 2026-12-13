#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 道路モデルの LOD 詳細区分（`uro:lodType`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`Road_lodType.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_03/toc4_03_04/toc4_03_04_02/Road_lodType_xml/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum RoadLodType {
    /// `3.0`: 車道、車道交差部、分離帯及び歩道を区分（横断方向の高さは一律）
    Lod3_0,
    /// `3.1`: LOD3.0 に加え、車道を車線に区分
    Lod3_1,
    /// `3.2`: 15cm 以上の高さの差を取得し、歩道上の植栽を区分
    Lod3_2,
    /// `3.3`: 2cm 以上の高さの差を取得し、歩道上の植栽を区分
    Lod3_3,
    /// `3.4`: 2cm 以上の高さの差を取得し、車道・分離帯・歩道をさらに細分
    Lod3_4,
}

impl RoadLodType {
    /// `Road_lodType.xml` のコード値を返す。
    pub const fn code(self) -> &'static str {
        match self {
            Self::Lod3_0 => "3.0",
            Self::Lod3_1 => "3.1",
            Self::Lod3_2 => "3.2",
            Self::Lod3_3 => "3.3",
            Self::Lod3_4 => "3.4",
        }
    }
}

impl FromStr for RoadLodType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "3.0" => Ok(Self::Lod3_0),
            "3.1" => Ok(Self::Lod3_1),
            "3.2" => Ok(Self::Lod3_2),
            "3.3" => Ok(Self::Lod3_3),
            "3.4" => Ok(Self::Lod3_4),
            _ => Err(()),
        }
    }
}
