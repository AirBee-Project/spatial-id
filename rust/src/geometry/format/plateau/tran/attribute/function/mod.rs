#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 道路の種別（`tran:function`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`Road_function.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_03/toc4_03_04/toc4_03_04_01/Road_function_xml/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum TranFunction {
    /// `1`: 高速自動車国道
    Expressway,
    /// `2`: 一般国道
    NationalHighway,
    /// `3`: 都道府県道
    PrefecturalRoad,
    /// `4`: 市町村道
    MunicipalRoad,
    /// `10`: 建築基準法第42条1項2号道路
    BuildingStandardsAct42_1_2,
    /// `11`: 建築基準法第42条1項3号道路
    BuildingStandardsAct42_1_3,
    /// `12`: 建築基準法第42条1項4号道路
    BuildingStandardsAct42_1_4,
    /// `13`: 建築基準法第42条1項5号道路
    BuildingStandardsAct42_1_5,
    /// `14`: 建築基準法第42条2項道路
    BuildingStandardsAct42_2,
    /// `15`: 建築基準法第43条2項ただし書きの適用を受けたことがある道
    BuildingStandardsAct43_2Proviso,
    /// `9000`: 未調査
    Unsurveyed,
    /// `9010`: 対象外
    NotApplicable,
    /// `9020`: 不明
    Unknown,
}

impl TranFunction {
    /// `Road_function.xml` のコード値を返す。
    pub const fn code(self) -> i32 {
        match self {
            Self::Expressway => 1,
            Self::NationalHighway => 2,
            Self::PrefecturalRoad => 3,
            Self::MunicipalRoad => 4,
            Self::BuildingStandardsAct42_1_2 => 10,
            Self::BuildingStandardsAct42_1_3 => 11,
            Self::BuildingStandardsAct42_1_4 => 12,
            Self::BuildingStandardsAct42_1_5 => 13,
            Self::BuildingStandardsAct42_2 => 14,
            Self::BuildingStandardsAct43_2Proviso => 15,
            Self::Unsurveyed => 9000,
            Self::NotApplicable => 9010,
            Self::Unknown => 9020,
        }
    }
}

impl TryFrom<i32> for TranFunction {
    type Error = ();

    fn try_from(code: i32) -> Result<Self, Self::Error> {
        match code {
            1 => Ok(Self::Expressway),
            2 => Ok(Self::NationalHighway),
            3 => Ok(Self::PrefecturalRoad),
            4 => Ok(Self::MunicipalRoad),
            10 => Ok(Self::BuildingStandardsAct42_1_2),
            11 => Ok(Self::BuildingStandardsAct42_1_3),
            12 => Ok(Self::BuildingStandardsAct42_1_4),
            13 => Ok(Self::BuildingStandardsAct42_1_5),
            14 => Ok(Self::BuildingStandardsAct42_2),
            15 => Ok(Self::BuildingStandardsAct43_2Proviso),
            9000 => Ok(Self::Unsurveyed),
            9010 => Ok(Self::NotApplicable),
            9020 => Ok(Self::Unknown),
            _ => Err(()),
        }
    }
}

impl FromStr for TranFunction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = s.parse::<i32>().map_err(|_| ())?;
        Self::try_from(code)
    }
}
