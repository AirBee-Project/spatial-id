#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 建築物の主な用途（`bldg:usage`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`Building_usage.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_02/toc4_02_04/toc4_02_04_01/Building_usage_xml/)
/// （都市計画基礎調査実施要領準拠）に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum BldgUsage {
    /// `401`: 業務施設
    Business,
    /// `402`: 商業施設
    Commercial,
    /// `403`: 宿泊施設
    Hotel,
    /// `404`: 商業系複合施設
    CommercialComplex,
    /// `411`: 住宅
    Residential,
    /// `412`: 共同住宅
    Apartment,
    /// `413`: 店舗等併用住宅
    CommercialResidential,
    /// `414`: 店舗等併用共同住宅
    CommercialApartment,
    /// `415`: 作業所併用住宅
    WorkshopResidential,
    /// `421`: 官公庁施設
    Public,
    /// `422`: 文教厚生施設
    EducationAndWelfare,
    /// `431`: 運輸倉庫施設
    TransportAndWarehouse,
    /// `441`: 工場
    Factory,
    /// `451`: 農林漁業用施設
    AgricultureForestryFishery,
    /// `452`: 供給処理施設
    Utility,
    /// `453`: 防衛施設
    Defense,
    /// `454`: その他
    Miscellaneous,
    /// `461`: 不明
    Unknown,
}

impl BldgUsage {
    /// `Building_usage.xml` のコード値を返す。
    pub const fn code(self) -> i32 {
        match self {
            Self::Business => 401,
            Self::Commercial => 402,
            Self::Hotel => 403,
            Self::CommercialComplex => 404,
            Self::Residential => 411,
            Self::Apartment => 412,
            Self::CommercialResidential => 413,
            Self::CommercialApartment => 414,
            Self::WorkshopResidential => 415,
            Self::Public => 421,
            Self::EducationAndWelfare => 422,
            Self::TransportAndWarehouse => 431,
            Self::Factory => 441,
            Self::AgricultureForestryFishery => 451,
            Self::Utility => 452,
            Self::Defense => 453,
            Self::Miscellaneous => 454,
            Self::Unknown => 461,
        }
    }
}

impl TryFrom<i32> for BldgUsage {
    type Error = ();

    fn try_from(code: i32) -> Result<Self, Self::Error> {
        match code {
            401 => Ok(Self::Business),
            402 => Ok(Self::Commercial),
            403 => Ok(Self::Hotel),
            404 => Ok(Self::CommercialComplex),
            411 => Ok(Self::Residential),
            412 => Ok(Self::Apartment),
            413 => Ok(Self::CommercialResidential),
            414 => Ok(Self::CommercialApartment),
            415 => Ok(Self::WorkshopResidential),
            421 => Ok(Self::Public),
            422 => Ok(Self::EducationAndWelfare),
            431 => Ok(Self::TransportAndWarehouse),
            441 => Ok(Self::Factory),
            451 => Ok(Self::AgricultureForestryFishery),
            452 => Ok(Self::Utility),
            453 => Ok(Self::Defense),
            454 => Ok(Self::Miscellaneous),
            461 => Ok(Self::Unknown),
            _ => Err(()),
        }
    }
}

impl FromStr for BldgUsage {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = s.parse::<i32>().map_err(|_| ())?;
        Self::try_from(code)
    }
}
