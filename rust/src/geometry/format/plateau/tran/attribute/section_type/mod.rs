#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 道路の区間区分（`uro:sectionType`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`RoadStructureAttribute_sectionType.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_03/toc4_03_04/toc4_03_04_02/RoadStructureAttribute_sectionType_xml/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum RoadSectionType {
    /// `1`: 土工区間・通常区間
    EarthworkOrNormal,
    /// `2`: 高架橋
    Viaduct,
    /// `3`: 橋梁
    Bridge,
    /// `4`: 交差部
    Intersection,
    /// `5`: アンダーパス
    Underpass,
    /// `6`: トンネル
    Tunnel,
}

impl RoadSectionType {
    /// `RoadStructureAttribute_sectionType.xml` のコード値を返す。
    pub const fn code(self) -> i32 {
        match self {
            Self::EarthworkOrNormal => 1,
            Self::Viaduct => 2,
            Self::Bridge => 3,
            Self::Intersection => 4,
            Self::Underpass => 5,
            Self::Tunnel => 6,
        }
    }
}

impl TryFrom<i32> for RoadSectionType {
    type Error = ();

    fn try_from(code: i32) -> Result<Self, Self::Error> {
        match code {
            1 => Ok(Self::EarthworkOrNormal),
            2 => Ok(Self::Viaduct),
            3 => Ok(Self::Bridge),
            4 => Ok(Self::Intersection),
            5 => Ok(Self::Underpass),
            6 => Ok(Self::Tunnel),
            _ => Err(()),
        }
    }
}

impl FromStr for RoadSectionType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = s.parse::<i32>().map_err(|_| ())?;
        Self::try_from(code)
    }
}
