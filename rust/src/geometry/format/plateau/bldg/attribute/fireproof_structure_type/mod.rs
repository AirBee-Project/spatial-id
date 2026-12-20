#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 建築物の耐火構造区分（`uro:fireproofStructureType`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`BuildingDetailAttribute_fireproofStructureType.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_02/toc4_02_04/toc4_02_04_02/BuildingDetailAttribute_fireproofStructureType_xml/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum FireproofStructureType {
    /// `1001`: 耐火
    Fireproof,
    /// `1002`: 準耐火造
    SemiFireproof,
    /// `1003`: その他
    Miscellaneous,
    /// `1011`: 不明
    Unknown,
}

impl FireproofStructureType {
    /// `BuildingDetailAttribute_fireproofStructureType.xml` のコード値を返す。
    pub const fn code(self) -> i32 {
        match self {
            Self::Fireproof => 1001,
            Self::SemiFireproof => 1002,
            Self::Miscellaneous => 1003,
            Self::Unknown => 1011,
        }
    }
}

impl TryFrom<i32> for FireproofStructureType {
    type Error = ();

    fn try_from(code: i32) -> Result<Self, Self::Error> {
        match code {
            1001 => Ok(Self::Fireproof),
            1002 => Ok(Self::SemiFireproof),
            1003 => Ok(Self::Miscellaneous),
            1011 => Ok(Self::Unknown),
            _ => Err(()),
        }
    }
}

impl FromStr for FireproofStructureType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = s.parse::<i32>().map_err(|_| ())?;
        Self::try_from(code)
    }
}
