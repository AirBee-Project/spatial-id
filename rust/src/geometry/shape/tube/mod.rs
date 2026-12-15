use alloc::vec::Vec;

pub mod impls;
#[cfg(test)]
mod tests;

use crate::{Coordinate, Error, GeometryError};

/// 3次元空間におけるパイプを表す型。
///
/// ![パイプ][tube]
#[doc = doc_image!("tube", "rust/docs/images/tube.jpg")]
#[derive(Debug, Clone, PartialEq)]
pub struct Tube {
    points: Vec<Coordinate>,
    radius_m: f64,
}

impl Tube {
    /// 中心線を構成する点列と半径（メートル）から [Tube] を作成する。
    ///
    /// 半径は 0 も受け付ける。半径が 0 またはほぼ 0 の場合は、中心線の折れ線として扱われる。
    ///
    /// # エラー
    /// - `points` が空の場合は [`GeometryError::TubeTooFewPoints`] を返す。
    /// - 半径が負または `NaN` の場合は [`GeometryError::RadiusNegative`] を返す。
    pub fn new(points: Vec<Coordinate>, radius_m: f64) -> Result<Self, Error> {
        if points.is_empty() {
            return Err(GeometryError::TubeTooFewPoints {
                count: points.len(),
            }
            .into());
        }
        if radius_m >= 0.0 {
            Ok(Tube { points, radius_m })
        } else {
            Err(GeometryError::RadiusNegative { radius: radius_m }.into())
        }
    }

    /// 中心線を構成する点を返す。空でないことが保証される。
    pub fn points(&self) -> &[Coordinate] {
        &self.points
    }

    /// 半径（メートル）を返す。
    pub fn radius_m(&self) -> f64 {
        self.radius_m
    }
}
