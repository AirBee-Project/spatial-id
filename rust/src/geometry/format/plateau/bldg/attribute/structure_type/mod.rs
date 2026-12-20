#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 建築物の構造種別（`uro:buildingStructureType`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`BuildingDetailAttribute_buildingStructureType.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_02/toc4_02_04/toc4_02_04_02/BuildingDetailAttribute_buildingStructureType_xml/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum BuildingStructureType {
    /// `601`: 木造・土蔵造
    WoodOrEarthen,
    /// `602`: 鉄骨鉄筋コンクリート造
    SteelReinforcedConcrete,
    /// `603`: 鉄筋コンクリート造
    ReinforcedConcrete,
    /// `604`: 鉄骨造
    Steel,
    /// `605`: 軽量鉄骨造
    LightGaugeSteel,
    /// `606`: レンガ造・コンクリートブロック造・石造
    Masonry,
    /// `610`: 非木造
    NonWood,
    /// `611`: 不明
    Unknown,
}

impl BuildingStructureType {
    /// `BuildingDetailAttribute_buildingStructureType.xml` のコード値を返す。
    pub const fn code(self) -> i32 {
        match self {
            Self::WoodOrEarthen => 601,
            Self::SteelReinforcedConcrete => 602,
            Self::ReinforcedConcrete => 603,
            Self::Steel => 604,
            Self::LightGaugeSteel => 605,
            Self::Masonry => 606,
            Self::NonWood => 610,
            Self::Unknown => 611,
        }
    }
}

impl TryFrom<i32> for BuildingStructureType {
    type Error = ();

    fn try_from(code: i32) -> Result<Self, Self::Error> {
        match code {
            601 => Ok(Self::WoodOrEarthen),
            602 => Ok(Self::SteelReinforcedConcrete),
            603 => Ok(Self::ReinforcedConcrete),
            604 => Ok(Self::Steel),
            605 => Ok(Self::LightGaugeSteel),
            606 => Ok(Self::Masonry),
            610 => Ok(Self::NonWood),
            611 => Ok(Self::Unknown),
            _ => Err(()),
        }
    }
}

impl FromStr for BuildingStructureType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = s.parse::<i32>().map_err(|_| ())?;
        Self::try_from(code)
    }
}
