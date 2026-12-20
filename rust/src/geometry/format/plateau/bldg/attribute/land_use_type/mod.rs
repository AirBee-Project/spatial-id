#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 土地利用区分（`uro:landUseType`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`Common_landUseType.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_08/toc4_08_04/toc4_08_04_01/Common_landUseType_xml/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum LandUseType {
    /// `201`: 田（水田）
    RiceField,
    /// `202`: 畑（畑、樹園地、採草地、養鶏（牛・豚）場）
    OtherAgriculturalLand,
    /// `203`: 山林（樹林地）
    Forest,
    /// `204`: 水面（河川水面、湖沼、ため池、用水路、濠、運河水面）
    Water,
    /// `205`: その他自然地（原野・牧野、荒れ地、低湿地、河川敷・河原、海浜、湖岸）
    OtherNaturalLand,
    /// `211`: 住宅用地（住宅、共同住宅、店舗等併用住宅、店舗等併用共同住宅、作業所併用住宅）
    ResidentialLand,
    /// `212`: 商業用地（業務施設、商業施設、宿泊施設、商業系複合施設）
    CommercialLand,
    /// `213`: 工業用地（工場）
    IndustrialLand,
    /// `214`: 公益施設用地（官公庁施設、文教厚生施設、供給処理施設）
    PublicFacilityLand,
    /// `215`: 道路用地（道路、駅前広場、私道等）
    RoadLand,
    /// `216`: 交通施設用地（運輸倉庫施設）
    TransportFacilityLand,
    /// `217`: 公共空地（公園・緑地、広場、運動場、墓園）
    PublicOpenSpace,
    /// `218`: その他公的施設用地（防衛施設用地）
    OtherPublicFacilityLand,
    /// `219`: 農林漁業施設用地（農林漁業用施設）
    AgricultureForestryFisheryLand,
    /// `220`: その他①（ゴルフ場）
    GolfCourse,
    /// `221`: その他②（太陽光発電のシステムを直接整備している土地）
    SolarPowerPlant,
    /// `222`: その他③（平面駐車場）
    SurfaceParking,
    /// `223`: その他④（その他①～③以外の用途に供されている都市的土地利用、法面）
    OtherUrbanLand,
    /// `224`: 低未利用土地（用途に供されていない空地、空家・空き店舗・空施設の存する土地等）
    UnderutilizedLand,
    /// `231`: 不明
    Unknown,
    /// `251`: 可住地
    HabitableLand,
    /// `252`: 非可住地
    NonHabitableLand,
    /// `260`: 農地（田、畑の区分がない）
    AgriculturalLand,
    /// `261`: 宅地（住宅用地、商業用地等の区分が無い）
    BuildingLand,
    /// `262`: 道路・鉄軌道敷（道路と交通施設用地が混在）
    RoadAndRailwayLand,
    /// `263`: 空地（その他①～④の区分が無い）
    OpenSpace,
}

impl LandUseType {
    /// `Common_landUseType.xml` のコード値を返す。
    pub const fn code(self) -> i32 {
        match self {
            Self::RiceField => 201,
            Self::OtherAgriculturalLand => 202,
            Self::Forest => 203,
            Self::Water => 204,
            Self::OtherNaturalLand => 205,
            Self::ResidentialLand => 211,
            Self::CommercialLand => 212,
            Self::IndustrialLand => 213,
            Self::PublicFacilityLand => 214,
            Self::RoadLand => 215,
            Self::TransportFacilityLand => 216,
            Self::PublicOpenSpace => 217,
            Self::OtherPublicFacilityLand => 218,
            Self::AgricultureForestryFisheryLand => 219,
            Self::GolfCourse => 220,
            Self::SolarPowerPlant => 221,
            Self::SurfaceParking => 222,
            Self::OtherUrbanLand => 223,
            Self::UnderutilizedLand => 224,
            Self::Unknown => 231,
            Self::HabitableLand => 251,
            Self::NonHabitableLand => 252,
            Self::AgriculturalLand => 260,
            Self::BuildingLand => 261,
            Self::RoadAndRailwayLand => 262,
            Self::OpenSpace => 263,
        }
    }
}

impl TryFrom<i32> for LandUseType {
    type Error = ();

    fn try_from(code: i32) -> Result<Self, Self::Error> {
        match code {
            201 => Ok(Self::RiceField),
            202 => Ok(Self::OtherAgriculturalLand),
            203 => Ok(Self::Forest),
            204 => Ok(Self::Water),
            205 => Ok(Self::OtherNaturalLand),
            211 => Ok(Self::ResidentialLand),
            212 => Ok(Self::CommercialLand),
            213 => Ok(Self::IndustrialLand),
            214 => Ok(Self::PublicFacilityLand),
            215 => Ok(Self::RoadLand),
            216 => Ok(Self::TransportFacilityLand),
            217 => Ok(Self::PublicOpenSpace),
            218 => Ok(Self::OtherPublicFacilityLand),
            219 => Ok(Self::AgricultureForestryFisheryLand),
            220 => Ok(Self::GolfCourse),
            221 => Ok(Self::SolarPowerPlant),
            222 => Ok(Self::SurfaceParking),
            223 => Ok(Self::OtherUrbanLand),
            224 => Ok(Self::UnderutilizedLand),
            231 => Ok(Self::Unknown),
            251 => Ok(Self::HabitableLand),
            252 => Ok(Self::NonHabitableLand),
            260 => Ok(Self::AgriculturalLand),
            261 => Ok(Self::BuildingLand),
            262 => Ok(Self::RoadAndRailwayLand),
            263 => Ok(Self::OpenSpace),
            _ => Err(()),
        }
    }
}

impl FromStr for LandUseType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = s.parse::<i32>().map_err(|_| ())?;
        Self::try_from(code)
    }
}
