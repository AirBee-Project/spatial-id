#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 地域地区の区分（`uro:districtsAndZonesType`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`Common_districtsAndZonesType.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_10/toc4_10_04/toc4_10_04_01/Common_districtsAndZonesType_xml/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum DistrictsAndZonesType {
    /// `0`: 用途地域の指定をしない区域
    Undesignated,
    /// `1`: 第1種低層住居専用地域
    Category1LowRiseExclusiveResidential,
    /// `2`: 第2種低層住居専用地域
    Category2LowRiseExclusiveResidential,
    /// `3`: 第1種中高層住居専用地域
    Category1MediumHighRiseExclusiveResidential,
    /// `4`: 第2種中高層住居専用地域
    Category2MediumHighRiseExclusiveResidential,
    /// `5`: 第1種住居地域
    Category1Residential,
    /// `6`: 第2種住居地域
    Category2Residential,
    /// `7`: 準住居地域
    QuasiResidential,
    /// `8`: 田園住居地域
    RuralResidential,
    /// `9`: 近隣商業地域
    NeighborhoodCommercial,
    /// `10`: 商業地域
    Commercial,
    /// `11`: 準工業地域
    QuasiIndustrial,
    /// `12`: 工業地域
    Industrial,
    /// `13`: 工業専用地域
    ExclusiveIndustrial,
    /// `14`: 特別用途地区
    SpecialUseDistrict,
    /// `15`: 特定用途制限地域
    SpecialUseRestrictionDistrict,
    /// `16`: 特例容積率適用地区
    ExceptionalFloorAreaRatioDistrict,
    /// `17`: 高層住居誘導地区
    HighRiseResidentialAttractionDistrict,
    /// `18`: 高度地区
    HeightControlDistrict,
    /// `19`: 高度利用地区
    HighLevelUseDistrict,
    /// `20`: 特定街区
    SpecifiedBlock,
    /// `21`: 都市再生特別地区
    SpecialUrbanRenaissanceDistrict,
    /// `22`: 居住調整地域
    ResidentialAdjustmentArea,
    /// `23`: 特定用途誘導地区
    SpecifiedUseAttractionDistrict,
    /// `24`: 防火地域
    FirePreventionDistrict,
    /// `25`: 準防火地域
    QuasiFirePreventionDistrict,
    /// `26`: 特定防災街区整備地区
    SpecifiedDisasterPreventionBlockImprovementDistrict,
    /// `27`: 景観地区
    LandscapeDistrict,
    /// `28`: 風致地区
    ScenicDistrict,
    /// `29`: 駐車場整備地区
    ParkingPlaceDevelopmentDistrict,
    /// `30`: 臨港地区
    PortZone,
    /// `31`: 歴史的風土特別保存地区
    SpecialHistoricLandscapePreservationDistrict,
    /// `32`: 第1種歴史的風土保存地区
    Category1HistoricLandscapePreservationDistrict,
    /// `33`: 第2種歴史的風土保存地区
    Category2HistoricLandscapePreservationDistrict,
    /// `34`: 緑地保全地域
    GreenSpaceConservationArea,
    /// `35`: 特別緑地保全地区
    SpecialGreenSpaceConservationDistrict,
    /// `36`: 緑化地域
    GreeningArea,
    /// `37`: 流通業務地区
    DistributionBusinessDistrict,
    /// `38`: 生産緑地地区
    ProductiveGreenLandDistrict,
    /// `39`: 伝統的建造物群保存地区
    PreservationDistrictForGroupsOfTraditionalBuildings,
    /// `40`: 航空機騒音障害防止地区
    AircraftNoisePreventionDistrict,
    /// `41`: 航空機騒音障害防止特別地区
    SpecialAircraftNoisePreventionDistrict,
    /// `42`: 居住環境向上用途誘導地区
    ResidentialEnvironmentImprovementUseAttractionDistrict,
}

impl DistrictsAndZonesType {
    /// `Common_districtsAndZonesType.xml` のコード値を返す。
    pub const fn code(self) -> i32 {
        match self {
            Self::Undesignated => 0,
            Self::Category1LowRiseExclusiveResidential => 1,
            Self::Category2LowRiseExclusiveResidential => 2,
            Self::Category1MediumHighRiseExclusiveResidential => 3,
            Self::Category2MediumHighRiseExclusiveResidential => 4,
            Self::Category1Residential => 5,
            Self::Category2Residential => 6,
            Self::QuasiResidential => 7,
            Self::RuralResidential => 8,
            Self::NeighborhoodCommercial => 9,
            Self::Commercial => 10,
            Self::QuasiIndustrial => 11,
            Self::Industrial => 12,
            Self::ExclusiveIndustrial => 13,
            Self::SpecialUseDistrict => 14,
            Self::SpecialUseRestrictionDistrict => 15,
            Self::ExceptionalFloorAreaRatioDistrict => 16,
            Self::HighRiseResidentialAttractionDistrict => 17,
            Self::HeightControlDistrict => 18,
            Self::HighLevelUseDistrict => 19,
            Self::SpecifiedBlock => 20,
            Self::SpecialUrbanRenaissanceDistrict => 21,
            Self::ResidentialAdjustmentArea => 22,
            Self::SpecifiedUseAttractionDistrict => 23,
            Self::FirePreventionDistrict => 24,
            Self::QuasiFirePreventionDistrict => 25,
            Self::SpecifiedDisasterPreventionBlockImprovementDistrict => 26,
            Self::LandscapeDistrict => 27,
            Self::ScenicDistrict => 28,
            Self::ParkingPlaceDevelopmentDistrict => 29,
            Self::PortZone => 30,
            Self::SpecialHistoricLandscapePreservationDistrict => 31,
            Self::Category1HistoricLandscapePreservationDistrict => 32,
            Self::Category2HistoricLandscapePreservationDistrict => 33,
            Self::GreenSpaceConservationArea => 34,
            Self::SpecialGreenSpaceConservationDistrict => 35,
            Self::GreeningArea => 36,
            Self::DistributionBusinessDistrict => 37,
            Self::ProductiveGreenLandDistrict => 38,
            Self::PreservationDistrictForGroupsOfTraditionalBuildings => 39,
            Self::AircraftNoisePreventionDistrict => 40,
            Self::SpecialAircraftNoisePreventionDistrict => 41,
            Self::ResidentialEnvironmentImprovementUseAttractionDistrict => 42,
        }
    }
}

impl TryFrom<i32> for DistrictsAndZonesType {
    type Error = ();

    fn try_from(code: i32) -> Result<Self, Self::Error> {
        match code {
            0 => Ok(Self::Undesignated),
            1 => Ok(Self::Category1LowRiseExclusiveResidential),
            2 => Ok(Self::Category2LowRiseExclusiveResidential),
            3 => Ok(Self::Category1MediumHighRiseExclusiveResidential),
            4 => Ok(Self::Category2MediumHighRiseExclusiveResidential),
            5 => Ok(Self::Category1Residential),
            6 => Ok(Self::Category2Residential),
            7 => Ok(Self::QuasiResidential),
            8 => Ok(Self::RuralResidential),
            9 => Ok(Self::NeighborhoodCommercial),
            10 => Ok(Self::Commercial),
            11 => Ok(Self::QuasiIndustrial),
            12 => Ok(Self::Industrial),
            13 => Ok(Self::ExclusiveIndustrial),
            14 => Ok(Self::SpecialUseDistrict),
            15 => Ok(Self::SpecialUseRestrictionDistrict),
            16 => Ok(Self::ExceptionalFloorAreaRatioDistrict),
            17 => Ok(Self::HighRiseResidentialAttractionDistrict),
            18 => Ok(Self::HeightControlDistrict),
            19 => Ok(Self::HighLevelUseDistrict),
            20 => Ok(Self::SpecifiedBlock),
            21 => Ok(Self::SpecialUrbanRenaissanceDistrict),
            22 => Ok(Self::ResidentialAdjustmentArea),
            23 => Ok(Self::SpecifiedUseAttractionDistrict),
            24 => Ok(Self::FirePreventionDistrict),
            25 => Ok(Self::QuasiFirePreventionDistrict),
            26 => Ok(Self::SpecifiedDisasterPreventionBlockImprovementDistrict),
            27 => Ok(Self::LandscapeDistrict),
            28 => Ok(Self::ScenicDistrict),
            29 => Ok(Self::ParkingPlaceDevelopmentDistrict),
            30 => Ok(Self::PortZone),
            31 => Ok(Self::SpecialHistoricLandscapePreservationDistrict),
            32 => Ok(Self::Category1HistoricLandscapePreservationDistrict),
            33 => Ok(Self::Category2HistoricLandscapePreservationDistrict),
            34 => Ok(Self::GreenSpaceConservationArea),
            35 => Ok(Self::SpecialGreenSpaceConservationDistrict),
            36 => Ok(Self::GreeningArea),
            37 => Ok(Self::DistributionBusinessDistrict),
            38 => Ok(Self::ProductiveGreenLandDistrict),
            39 => Ok(Self::PreservationDistrictForGroupsOfTraditionalBuildings),
            40 => Ok(Self::AircraftNoisePreventionDistrict),
            41 => Ok(Self::SpecialAircraftNoisePreventionDistrict),
            42 => Ok(Self::ResidentialEnvironmentImprovementUseAttractionDistrict),
            _ => Err(()),
        }
    }
}

impl FromStr for DistrictsAndZonesType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = s.parse::<i32>().map_err(|_| ())?;
        Self::try_from(code)
    }
}
