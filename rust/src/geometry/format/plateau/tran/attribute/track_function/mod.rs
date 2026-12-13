#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 徒歩道の種別（`tran:Track` の `tran:function`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`Track_function.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_05/toc4_05_04/toc4_05_04_01/Track_function_xml/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum TrackFunction {
    /// `1`: 徒歩道
    Footpath,
    /// `2`: 庭園路
    GardenPath,
}

impl TrackFunction {
    /// `Track_function.xml` のコード値を返す。
    pub const fn code(self) -> i32 {
        match self {
            Self::Footpath => 1,
            Self::GardenPath => 2,
        }
    }
}

impl TryFrom<i32> for TrackFunction {
    type Error = ();

    fn try_from(code: i32) -> Result<Self, Self::Error> {
        match code {
            1 => Ok(Self::Footpath),
            2 => Ok(Self::GardenPath),
            _ => Err(()),
        }
    }
}

impl FromStr for TrackFunction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = s.parse::<i32>().map_err(|_| ())?;
        Self::try_from(code)
    }
}
