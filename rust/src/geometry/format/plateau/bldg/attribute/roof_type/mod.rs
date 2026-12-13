#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 建築物の屋根の種別（`bldg:roofType`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`Building_roofType.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_02/toc4_02_04/toc4_02_04_01/Building_roofType_xml/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum RoofType {
    /// `1`: 切妻屋根
    Gable,
    /// `2`: 寄棟屋根
    Hip,
    /// `3`: 方形屋根
    Pyramidal,
    /// `4`: 陸屋根
    Flat,
    /// `5`: 片流れ屋根
    Shed,
    /// `6`: 袴腰屋根/半切妻屋根
    HalfHip,
    /// `7`: 入母屋屋根
    Irimoya,
    /// `8`: 錣（しころ）屋根
    Shikoro,
    /// `9`: マンサード屋根
    Mansard,
    /// `10`: 越屋根
    Clerestory,
    /// `11`: 招き屋根
    Maneki,
    /// `12`: 差し掛け屋根
    LeanTo,
    /// `13`: バタフライ屋根
    Butterfly,
    /// `14`: 鋸屋根
    Sawtooth,
    /// `15`: 六柱屋根
    Hexagonal,
    /// `16`: 八柱屋根
    Octagonal,
    /// `17`: M型屋根
    MShaped,
    /// `18`: 下屋付招き屋根
    ManekiWithPentRoof,
    /// `19`: 棟違い屋根
    SplitGable,
    /// `20`: 乗り越し屋根
    Overhanging,
    /// `21`: 腰折れ屋根
    Gambrel,
    /// `22`: 隅切屋根
    ClippedCorner,
    /// `23`: アーチ屋根
    Arch,
    /// `24`: ドーム屋根
    Dome,
    /// `25`: シェル屋根
    Shell,
    /// `26`: カテナリー屋根
    Catenary,
    /// `27`: 膜構造
    Membrane,
    /// `28`: その他
    Miscellaneous,
    /// `9020`: 不明
    Unknown,
}

impl RoofType {
    /// `Building_roofType.xml` のコード値を返す。
    pub const fn code(self) -> i32 {
        match self {
            Self::Gable => 1,
            Self::Hip => 2,
            Self::Pyramidal => 3,
            Self::Flat => 4,
            Self::Shed => 5,
            Self::HalfHip => 6,
            Self::Irimoya => 7,
            Self::Shikoro => 8,
            Self::Mansard => 9,
            Self::Clerestory => 10,
            Self::Maneki => 11,
            Self::LeanTo => 12,
            Self::Butterfly => 13,
            Self::Sawtooth => 14,
            Self::Hexagonal => 15,
            Self::Octagonal => 16,
            Self::MShaped => 17,
            Self::ManekiWithPentRoof => 18,
            Self::SplitGable => 19,
            Self::Overhanging => 20,
            Self::Gambrel => 21,
            Self::ClippedCorner => 22,
            Self::Arch => 23,
            Self::Dome => 24,
            Self::Shell => 25,
            Self::Catenary => 26,
            Self::Membrane => 27,
            Self::Miscellaneous => 28,
            Self::Unknown => 9020,
        }
    }
}

impl TryFrom<i32> for RoofType {
    type Error = ();

    fn try_from(code: i32) -> Result<Self, Self::Error> {
        match code {
            1 => Ok(Self::Gable),
            2 => Ok(Self::Hip),
            3 => Ok(Self::Pyramidal),
            4 => Ok(Self::Flat),
            5 => Ok(Self::Shed),
            6 => Ok(Self::HalfHip),
            7 => Ok(Self::Irimoya),
            8 => Ok(Self::Shikoro),
            9 => Ok(Self::Mansard),
            10 => Ok(Self::Clerestory),
            11 => Ok(Self::Maneki),
            12 => Ok(Self::LeanTo),
            13 => Ok(Self::Butterfly),
            14 => Ok(Self::Sawtooth),
            15 => Ok(Self::Hexagonal),
            16 => Ok(Self::Octagonal),
            17 => Ok(Self::MShaped),
            18 => Ok(Self::ManekiWithPentRoof),
            19 => Ok(Self::SplitGable),
            20 => Ok(Self::Overhanging),
            21 => Ok(Self::Gambrel),
            22 => Ok(Self::ClippedCorner),
            23 => Ok(Self::Arch),
            24 => Ok(Self::Dome),
            25 => Ok(Self::Shell),
            26 => Ok(Self::Catenary),
            27 => Ok(Self::Membrane),
            28 => Ok(Self::Miscellaneous),
            9020 => Ok(Self::Unknown),
            _ => Err(()),
        }
    }
}

impl FromStr for RoofType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = s.parse::<i32>().map_err(|_| ())?;
        Self::try_from(code)
    }
}
