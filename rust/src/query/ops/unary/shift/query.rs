use super::{Shift, ShiftAxis};
use crate::query::{Query, QueryNode, ReadMode, SafeValue};

impl<V: SafeValue + 'static, M: ReadMode> Query<V, M> {
    fn shift<Z: Into<u8>>(self, axis: ShiftAxis, z: Z, index: i32) -> Self {
        if matches!(self.0, QueryNode::Error(_)) {
            return self;
        }
        match Shift::new_axis(axis, z, index) {
            Ok(op) => self.wrap_unary(op),
            Err(e) => Query::error(e),
        }
    }

    /// F方向のShift演算を適用する
    ///
    /// L 字形の立体（左）を F 方向へ動かした例（右。灰色は元の位置）。
    ///
    /// ![shift_f の入力と出力][query_shift_f]
    #[doc = doc_image!("query_shift_f", "rust/docs/images/query_shift_f.jpg")]
    pub fn shift_f<Z: Into<u8>>(self, z: Z, index: i32) -> Self {
        self.shift(ShiftAxis::F, z, index)
    }

    /// X方向のShift演算を適用する
    ///
    /// L 字形の立体（左）を X 方向へ動かした例（右。灰色は元の位置）。
    ///
    /// ![shift_x の入力と出力][query_shift_x]
    #[doc = doc_image!("query_shift_x", "rust/docs/images/query_shift_x.jpg")]
    pub fn shift_x<Z: Into<u8>>(self, z: Z, index: i32) -> Self {
        self.shift(ShiftAxis::X, z, index)
    }

    /// Y方向のShift演算を適用する
    ///
    /// L 字形の立体（左）を Y 方向へ動かした例（右。灰色は元の位置）。
    ///
    /// ![shift_y の入力と出力][query_shift_y]
    #[doc = doc_image!("query_shift_y", "rust/docs/images/query_shift_y.jpg")]
    pub fn shift_y<Z: Into<u8>>(self, z: Z, index: i32) -> Self {
        self.shift(ShiftAxis::Y, z, index)
    }
}
