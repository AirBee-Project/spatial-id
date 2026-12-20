#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 交通施設の区分（`tran:class`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`TransportationComplex_class.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_03/toc4_03_04/toc4_03_04_01/TransportationComplex_class_xml/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum TranClass {
    /// `1020`: 徒歩道等
    Track,
    /// `1040`: 道路
    Road,
    /// `1060`: 鉄道
    Railway,
    /// `1070`: 水路
    Waterway,
    /// `1080`: 地下鉄
    Subway,
    /// `1090`: その他
    Miscellaneous,
}

impl TranClass {
    /// `TransportationComplex_class.xml` のコード値を返す。
    pub const fn code(self) -> i32 {
        match self {
            Self::Track => 1020,
            Self::Road => 1040,
            Self::Railway => 1060,
            Self::Waterway => 1070,
            Self::Subway => 1080,
            Self::Miscellaneous => 1090,
        }
    }
}

impl TryFrom<i32> for TranClass {
    type Error = ();

    fn try_from(code: i32) -> Result<Self, Self::Error> {
        match code {
            1020 => Ok(Self::Track),
            1040 => Ok(Self::Road),
            1060 => Ok(Self::Railway),
            1070 => Ok(Self::Waterway),
            1080 => Ok(Self::Subway),
            1090 => Ok(Self::Miscellaneous),
            _ => Err(()),
        }
    }
}

impl FromStr for TranClass {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = s.parse::<i32>().map_err(|_| ())?;
        Self::try_from(code)
    }
}
