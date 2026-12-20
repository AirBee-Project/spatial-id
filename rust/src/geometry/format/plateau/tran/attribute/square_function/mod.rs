#[cfg(test)]
mod tests;

use crate::collection::DiskValue;
use core::str::FromStr;

/// 広場の種別（`tran:Square` の `tran:function`）。
///
/// 国土交通省「3D都市モデル標準製品仕様書」のコードリスト
/// [`Square_function.xml`](https://www.mlit.go.jp/plateaudocument/toc4/toc4_06/toc4_06_04/toc4_06_04_01/Square_function_xml/)
/// に基づく。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, DiskValue)]
pub enum SquareFunction {
    /// `1`: 駅前広場
    StationSquare,
    /// `2`: 自動車ターミナル
    VehicleTerminal,
    /// `3`: 交通広場
    TrafficSquare,
}

impl SquareFunction {
    /// `Square_function.xml` のコード値を返す。
    pub const fn code(self) -> i32 {
        match self {
            Self::StationSquare => 1,
            Self::VehicleTerminal => 2,
            Self::TrafficSquare => 3,
        }
    }
}

impl TryFrom<i32> for SquareFunction {
    type Error = ();

    fn try_from(code: i32) -> Result<Self, Self::Error> {
        match code {
            1 => Ok(Self::StationSquare),
            2 => Ok(Self::VehicleTerminal),
            3 => Ok(Self::TrafficSquare),
            _ => Err(()),
        }
    }
}

impl FromStr for SquareFunction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let code = s.parse::<i32>().map_err(|_| ())?;
        Self::try_from(code)
    }
}
