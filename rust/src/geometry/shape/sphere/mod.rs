use crate::{Coordinate, Error, GeometryError};
pub mod impls;
#[cfg(test)]
mod tests;

/// 球体を表す型。
///
/// ![球][sphere]
#[doc = doc_image!("sphere", "rust/docs/images/sphere.jpg")]
pub struct Sphere {
    center: Coordinate,
    radius_m: f64,
}

impl Sphere {
    /// 中心と半径（メートル）から [Sphere] を作成する。
    ///
    /// 半径は 0 も受け付ける。半径が 0 の場合は、中心の点が属する空間IDを覆う。
    ///
    /// # エラー
    /// - 半径が負または `NaN` の場合は [`GeometryError::RadiusNegative`] を返す。
    pub fn new(center: Coordinate, radius_m: f64) -> Result<Self, Error> {
        if radius_m >= 0.0 {
            Ok(Sphere { center, radius_m })
        } else {
            Err(GeometryError::RadiusNegative { radius: radius_m }.into())
        }
    }
}
