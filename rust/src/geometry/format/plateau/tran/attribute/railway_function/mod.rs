#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 鉄道の種別（`tran:Railway` の `tran:function`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`Railway_function.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_04/toc4_04_04/toc4_04_04_01/Railway_function_xml/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum RailwayFunction {
    /// `01`: 普通鉄道
    OrdinaryRailway,
    /// `02`: 地下鉄
    Subway,
    /// `03`: 路面鉄道
    Tramway,
    /// `04`: モノレール
    Monorail,
    /// `05`: 特殊鉄道
    SpecialRailway,
    /// `06`: 索道
    Ropeway,
}

impl RailwayFunction {
    /// `Railway_function.xml` のコード値を返す。
    pub const fn code(self) -> &'static str {
        match self {
            Self::OrdinaryRailway => "01",
            Self::Subway => "02",
            Self::Tramway => "03",
            Self::Monorail => "04",
            Self::SpecialRailway => "05",
            Self::Ropeway => "06",
        }
    }
}

impl FromStr for RailwayFunction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "01" => Ok(Self::OrdinaryRailway),
            "02" => Ok(Self::Subway),
            "03" => Ok(Self::Tramway),
            "04" => Ok(Self::Monorail),
            "05" => Ok(Self::SpecialRailway),
            "06" => Ok(Self::Ropeway),
            _ => Err(()),
        }
    }
}
