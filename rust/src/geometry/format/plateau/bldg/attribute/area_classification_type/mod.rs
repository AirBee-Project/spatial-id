#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 区域区分（`uro:areaClassificationType`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`Common_areaClassificationType.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_10/toc4_10_04/toc4_10_04_01/Common_areaClassificationType_xml/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum AreaClassificationType {
    /// `22`: 市街化区域
    UrbanizationPromotionArea,
    /// `23`: 市街化調整区域
    UrbanizationControlArea,
}

impl AreaClassificationType {
    /// `Common_areaClassificationType.xml` のコード値を返す。
    pub const fn code(self) -> i32 {
        match self {
            Self::UrbanizationPromotionArea => 22,
            Self::UrbanizationControlArea => 23,
        }
    }
}

impl TryFrom<i32> for AreaClassificationType {
    type Error = ();

    fn try_from(code: i32) -> Result<Self, Self::Error> {
        match code {
            22 => Ok(Self::UrbanizationPromotionArea),
            23 => Ok(Self::UrbanizationControlArea),
            _ => Err(()),
        }
    }
}

impl FromStr for AreaClassificationType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = s.parse::<i32>().map_err(|_| ())?;
        Self::try_from(code)
    }
}
