#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 建築物の形態による区分（`bldg:class`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`Building_class.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_02/toc4_02_04/toc4_02_04_01/Building_class_xml/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum BldgClass {
    /// `3000`: 分類しない建物
    Unclassified,
    /// `3001`: 普通建物
    OrdinaryBuilding,
    /// `3002`: 堅ろう建物
    RobustBuilding,
    /// `3003`: 普通無壁舎
    OrdinaryWallLess,
    /// `3004`: 堅ろう無壁舎
    RobustWallLess,
    /// `9999`: 不明
    Unknown,
}

impl BldgClass {
    /// `Building_class.xml` のコード値を返す。
    pub const fn code(self) -> i32 {
        match self {
            Self::Unclassified => 3000,
            Self::OrdinaryBuilding => 3001,
            Self::RobustBuilding => 3002,
            Self::OrdinaryWallLess => 3003,
            Self::RobustWallLess => 3004,
            Self::Unknown => 9999,
        }
    }
}

impl TryFrom<i32> for BldgClass {
    type Error = ();

    fn try_from(code: i32) -> Result<Self, Self::Error> {
        match code {
            3000 => Ok(Self::Unclassified),
            3001 => Ok(Self::OrdinaryBuilding),
            3002 => Ok(Self::RobustBuilding),
            3003 => Ok(Self::OrdinaryWallLess),
            3004 => Ok(Self::RobustWallLess),
            9999 => Ok(Self::Unknown),
            _ => Err(()),
        }
    }
}

impl FromStr for BldgClass {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = s.parse::<i32>().map_err(|_| ())?;
        Self::try_from(code)
    }
}
