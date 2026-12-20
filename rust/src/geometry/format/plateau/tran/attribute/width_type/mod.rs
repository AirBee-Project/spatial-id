#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 道路の幅員区分（`uro:widthType`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`RoadStructureAttribute_widthType.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_03/toc4_03_04/toc4_03_04_02/RoadStructureAttribute_widthType_xml/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum RoadWidthType {
    /// `1`: 15m以上
    AtLeast15m,
    /// `2`: 6m以上15m未満
    From6mTo15m,
    /// `3`: 4m以上6m未満
    From4mTo6m,
    /// `4`: 4m未満
    Under4m,
}

impl RoadWidthType {
    /// `RoadStructureAttribute_widthType.xml` のコード値を返す。
    pub const fn code(self) -> i32 {
        match self {
            Self::AtLeast15m => 1,
            Self::From6mTo15m => 2,
            Self::From4mTo6m => 3,
            Self::Under4m => 4,
        }
    }
}

impl TryFrom<i32> for RoadWidthType {
    type Error = ();

    fn try_from(code: i32) -> Result<Self, Self::Error> {
        match code {
            1 => Ok(Self::AtLeast15m),
            2 => Ok(Self::From6mTo15m),
            3 => Ok(Self::From4mTo6m),
            4 => Ok(Self::Under4m),
            _ => Err(()),
        }
    }
}

impl FromStr for RoadWidthType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = s.parse::<i32>().map_err(|_| ())?;
        Self::try_from(code)
    }
}
