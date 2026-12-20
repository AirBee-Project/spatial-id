#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 都市計画区域の区分（`uro:urbanPlanType`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`Common_urbanPlanType.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_10/toc4_10_04/toc4_10_04_01/Common_urbanPlanType_xml/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum UrbanPlanType {
    /// `21`: 都市計画区域
    UrbanPlanningArea,
    /// `26`: 準都市計画区域
    QuasiUrbanPlanningArea,
    /// `27`: 都市計画区域外
    OutsideUrbanPlanningArea,
}

impl UrbanPlanType {
    /// `Common_urbanPlanType.xml` のコード値を返す。
    pub const fn code(self) -> i32 {
        match self {
            Self::UrbanPlanningArea => 21,
            Self::QuasiUrbanPlanningArea => 26,
            Self::OutsideUrbanPlanningArea => 27,
        }
    }
}

impl TryFrom<i32> for UrbanPlanType {
    type Error = ();

    fn try_from(code: i32) -> Result<Self, Self::Error> {
        match code {
            21 => Ok(Self::UrbanPlanningArea),
            26 => Ok(Self::QuasiUrbanPlanningArea),
            27 => Ok(Self::OutsideUrbanPlanningArea),
            _ => Err(()),
        }
    }
}

impl FromStr for UrbanPlanType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = s.parse::<i32>().map_err(|_| ())?;
        Self::try_from(code)
    }
}
