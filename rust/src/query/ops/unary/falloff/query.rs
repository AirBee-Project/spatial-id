use super::{Falloff, FalloffAxis, FalloffChain, FalloffPattern};
use crate::id::helpers::Side;
use crate::query::{Query, merge_policy::MergePolicy};
use crate::query::{QueryNode, UnaryNode};
use crate::query::{ReadMode, SafeValue};
use alloc::sync::Arc;
use alloc::vec;
use core::convert::TryFrom;
use core::ops::{Add, Div, Mul, Rem, Sub};

impl<V: SafeValue + 'static, M: ReadMode> Query<V, M> {
    fn falloff<Z: Into<u8>, P>(
        self,
        axis: FalloffAxis,
        z: Z,
        radius: u32,
        direction: Option<Side>,
        pattern: FalloffPattern,
    ) -> Self
    where
        P: MergePolicy<V> + Send + Sync,
        V: Add<Output = V>
            + Sub<Output = V>
            + Mul<Output = V>
            + Div<Output = V>
            + Rem<Output = V>
            + TryFrom<u64>
            + Clone
            + Send
            + Sync,
    {
        if matches!(self.0, QueryNode::Error(_)) {
            return self;
        }
        let step = match Falloff::<P>::new(axis, z, radius, direction, pattern) {
            Ok(step) => step,
            Err(e) => return Query::new(QueryNode::Error(e)),
        };
        // 直前も集約規則が同じ falloff なら 1 つの演算子にまとめ、段の間で木へ戻さずに求める。
        // ノードは Arc で共有されうるので、書き換えずに段を足した演算子を同じ入力の上に作る
        if let QueryNode::Unary(node) = &self.0
            && let Some(chain) = node
                .as_any()
                .downcast_ref::<UnaryNode<FalloffChain<P>, V>>()
        {
            let mut steps = chain.op.steps.clone();
            steps.push(step);
            let op = FalloffChain { steps };
            let input = chain.input.clone();
            return Query::new(QueryNode::Unary(Arc::new(UnaryNode { op, input })));
        }
        self.wrap_unary(FalloffChain { steps: vec![step] })
    }

    /// F方向へ値を減少させる。
    /// 指定した距離で0になる。
    ///
    /// 値 100 の板（左）から、F 方向へ値を減らしながら広げた例（右）。色は値の大きさを表し、赤ほど大きく、青ほど小さい。
    ///
    /// ![falloff_f の入力と出力][query_falloff_f]
    #[doc = doc_image!("query_falloff_f", "rust/docs/images/query_falloff_f.jpg")]
    pub fn falloff_f<Z: Into<u8>, P>(
        self,
        z: Z,
        radius: u32,
        direction: Option<Side>,
        pattern: FalloffPattern,
        _policy: P,
    ) -> Self
    where
        P: MergePolicy<V> + Send + Sync,
        V: Add<Output = V>
            + Sub<Output = V>
            + Mul<Output = V>
            + Div<Output = V>
            + Rem<Output = V>
            + TryFrom<u64>
            + Clone
            + Send
            + Sync,
    {
        self.falloff::<Z, P>(FalloffAxis::F, z, radius, direction, pattern)
    }

    /// X方向へ値を減少させる。
    /// 指定した距離で0になる。
    ///
    /// 値 100 の板（左）から、X 方向へ値を減らしながら広げた例（右）。色は値の大きさを表し、赤ほど大きく、青ほど小さい。
    ///
    /// ![falloff_x の入力と出力][query_falloff_x]
    #[doc = doc_image!("query_falloff_x", "rust/docs/images/query_falloff_x.jpg")]
    pub fn falloff_x<Z: Into<u8>, P>(
        self,
        z: Z,
        radius: u32,
        direction: Option<Side>,
        pattern: FalloffPattern,
        _policy: P,
    ) -> Self
    where
        P: MergePolicy<V> + Send + Sync,
        V: Add<Output = V>
            + Sub<Output = V>
            + Mul<Output = V>
            + Div<Output = V>
            + Rem<Output = V>
            + TryFrom<u64>
            + Clone
            + Send
            + Sync,
    {
        self.falloff::<Z, P>(FalloffAxis::X, z, radius, direction, pattern)
    }

    /// Y方向へ値を減少させる。
    /// 指定した距離で0になる。
    ///
    /// 値 100 の板（左）から、Y 方向へ値を減らしながら広げた例（右）。色は値の大きさを表し、赤ほど大きく、青ほど小さい。
    ///
    /// ![falloff_y の入力と出力][query_falloff_y]
    #[doc = doc_image!("query_falloff_y", "rust/docs/images/query_falloff_y.jpg")]
    pub fn falloff_y<Z: Into<u8>, P>(
        self,
        z: Z,
        radius: u32,
        direction: Option<Side>,
        pattern: FalloffPattern,
        _policy: P,
    ) -> Self
    where
        P: MergePolicy<V> + Send + Sync,
        V: Add<Output = V>
            + Sub<Output = V>
            + Mul<Output = V>
            + Div<Output = V>
            + Rem<Output = V>
            + TryFrom<u64>
            + Clone
            + Send
            + Sync,
    {
        self.falloff::<Z, P>(FalloffAxis::Y, z, radius, direction, pattern)
    }
}
