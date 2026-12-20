#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 道路の用途（`tran:usage`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`Road_usage.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_03/toc4_03_04/toc4_03_04_01/Road_usage_xml/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum TranUsage {
    /// `1`: 緊急輸送道路（第一次緊急輸送道路）
    PrimaryEmergencyTransportRoad,
    /// `2`: 緊急輸送道路（第二次緊急輸送道路）
    SecondaryEmergencyTransportRoad,
    /// `3`: 緊急輸送道路（第三次緊急輸送道路）
    TertiaryEmergencyTransportRoad,
    /// `4`: 緊急輸送道路（未指定）
    UnspecifiedEmergencyTransportRoad,
    /// `5`: 避難路／避難道路
    EvacuationRoute,
}

impl TranUsage {
    /// `Road_usage.xml` のコード値を返す。
    pub const fn code(self) -> i32 {
        match self {
            Self::PrimaryEmergencyTransportRoad => 1,
            Self::SecondaryEmergencyTransportRoad => 2,
            Self::TertiaryEmergencyTransportRoad => 3,
            Self::UnspecifiedEmergencyTransportRoad => 4,
            Self::EvacuationRoute => 5,
        }
    }
}

impl TryFrom<i32> for TranUsage {
    type Error = ();

    fn try_from(code: i32) -> Result<Self, Self::Error> {
        match code {
            1 => Ok(Self::PrimaryEmergencyTransportRoad),
            2 => Ok(Self::SecondaryEmergencyTransportRoad),
            3 => Ok(Self::TertiaryEmergencyTransportRoad),
            4 => Ok(Self::UnspecifiedEmergencyTransportRoad),
            5 => Ok(Self::EvacuationRoute),
            _ => Err(()),
        }
    }
}

impl FromStr for TranUsage {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = s.parse::<i32>().map_err(|_| ())?;
        Self::try_from(code)
    }
}
