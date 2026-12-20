#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// LOD1 の高さの取得方法（`uro:lod1HeightType`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`DataQualityAttribute_lod1HeightType.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_02/toc4_02_04/toc4_02_04_02/DataQualityAttribute_lod1HeightType_xml_bldg/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum Lod1HeightType {
    /// `0`: 取得不可のため一律値（3m）
    DefaultValue,
    /// `1`: 点群から取得_最高高さ
    PointCloudMax,
    /// `2`: 点群から取得_中央値
    PointCloudMedian,
    /// `3`: 点群から取得_平均値
    PointCloudMean,
    /// `4`: 点群から取得_最頻値
    PointCloudMode,
    /// `5`: 点群から取得_最低値
    PointCloudMin,
    /// `6`: 航空写真図化_最高高さ
    AerialPhotoMax,
    /// `7`: 建築確認申請書類等に記載された「建築物の高さ」
    BuildingCertification,
    /// `8`: 都市計画基礎調査（建物利用現況）の「高さ（m）」
    UrbanPlanSurveyHeight,
    /// `9`: 階高3m×都市計画基礎調査（建物利用現況）の「階数・地上（階）」による推定値
    EstimatedFromStoreys,
    /// `10`: 図面から取得した高さ
    Drawing,
}

impl Lod1HeightType {
    /// `DataQualityAttribute_lod1HeightType.xml` のコード値を返す。
    pub const fn code(self) -> i32 {
        match self {
            Self::DefaultValue => 0,
            Self::PointCloudMax => 1,
            Self::PointCloudMedian => 2,
            Self::PointCloudMean => 3,
            Self::PointCloudMode => 4,
            Self::PointCloudMin => 5,
            Self::AerialPhotoMax => 6,
            Self::BuildingCertification => 7,
            Self::UrbanPlanSurveyHeight => 8,
            Self::EstimatedFromStoreys => 9,
            Self::Drawing => 10,
        }
    }
}

impl TryFrom<i32> for Lod1HeightType {
    type Error = ();

    fn try_from(code: i32) -> Result<Self, Self::Error> {
        match code {
            0 => Ok(Self::DefaultValue),
            1 => Ok(Self::PointCloudMax),
            2 => Ok(Self::PointCloudMedian),
            3 => Ok(Self::PointCloudMean),
            4 => Ok(Self::PointCloudMode),
            5 => Ok(Self::PointCloudMin),
            6 => Ok(Self::AerialPhotoMax),
            7 => Ok(Self::BuildingCertification),
            8 => Ok(Self::UrbanPlanSurveyHeight),
            9 => Ok(Self::EstimatedFromStoreys),
            10 => Ok(Self::Drawing),
            _ => Err(()),
        }
    }
}

impl FromStr for Lod1HeightType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = s.parse::<i32>().map_err(|_| ())?;
        Self::try_from(code)
    }
}
