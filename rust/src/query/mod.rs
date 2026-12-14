//! [`SpatialIdMap`](crate::collection::mem::SpatialIdMap) などのデータを組み合わせて変換する [`Query`]。

mod execution;
pub mod merge_policy;
pub(crate) mod ops;
#[cfg(any(test, feature = "unstable"))]
mod plan;
mod query_iter;
mod traits;

pub use crate::error::QueryError;
pub use execution::QueryOutput;
pub use ops::unary::falloff::FalloffPattern;
#[cfg(feature = "unstable")]
pub use plan::{Axis, MergePolicyKind, QueryPlan, QueryValue};
pub(crate) use query_iter::{QueryIter, QueryStream};
pub(crate) use traits::sealed::{SourceSealed, SyncSourceSealed};
pub(crate) use traits::{
    AsyncBox, BinaryOperator, DynSource, DynUnary, SyncBox, UnaryNode, UnaryOperator,
};
pub use traits::{ReadAsync, ReadMode, ReadSync, SafeValue, Source, SyncSource};

use crate::Error;
use alloc::boxed::Box;
use alloc::sync::Arc;
use core::marker::PhantomData;

/// 空間IDのデータを組み合わせて変換するクエリ。
///
/// `M` は評価の仕方を表す。[`ReadAsync`] の入力源を含むと `M` も [`ReadAsync`] になり、非同期でしか評価できない。
pub struct Query<V: SafeValue + 'static, M: ReadMode = ReadSync>(
    QueryNode<V>,
    PhantomData<fn() -> M>,
);

/// 子の読み方は親の `M` に含まれるので、子は読み方を区別せずに持つ。
///
/// 演算子と入力源は [`Arc`] で持ち、木を複製しても中身を写さずに済むようにする。
#[derive(Clone)]
pub(crate) enum QueryNode<V: SafeValue + 'static> {
    /// 演算の起点
    Source(Arc<dyn DynSource<V>>),

    /// 単項演算
    Unary(Arc<dyn DynUnary<V>>),

    /// 二項演算
    Binary(
        Arc<dyn BinaryOperator<V>>,
        Box<QueryNode<V>>,
        Box<QueryNode<V>>,
    ),

    /// エラー状態を保持
    Error(Error),
}

// Queryの構築
impl<V: SafeValue + 'static, M: ReadMode> Query<V, M> {
    fn new(node: QueryNode<V>) -> Self {
        Query(node, PhantomData)
    }

    /// `self` を単項演算子で包む。エラー状態ならそのエラーを引き継ぐ。
    pub(crate) fn wrap_unary<W, O>(self, op: O) -> Query<W, M>
    where
        W: SafeValue + 'static,
        O: UnaryOperator<V, W> + 'static,
    {
        match self.0 {
            QueryNode::Error(e) => Query::new(QueryNode::Error(e)),
            input => Query::new(QueryNode::Unary(Arc::new(UnaryNode { op, input }))),
        }
    }

    /// `self` と `other` を二項演算 `op` で組み合わせる。どちらかがエラー状態なら、そのエラーを返す。
    pub(crate) fn wrap_binary<M2: ReadMode>(
        self,
        other: Query<V, M2>,
        op: impl BinaryOperator<V> + 'static,
    ) -> Query<V, M::Join<M2>> {
        let node = match (self.0, other.0) {
            (QueryNode::Error(e), _) | (_, QueryNode::Error(e)) => QueryNode::Error(e),
            (lhs, rhs) => QueryNode::Binary(Arc::new(op), Box::new(lhs), Box::new(rhs)),
        };
        Query::new(node)
    }

    /// Wasm 内部ブリッジ用。各要素の値だけを変換する。
    #[doc(hidden)]
    pub fn __try_map<W: SafeValue + 'static>(
        self,
        f: impl Fn(V) -> Result<W, Error> + Send + Sync + 'static,
    ) -> Query<W, M> {
        struct TryMap<V, W, F>(F, PhantomData<fn(V) -> W>);

        impl<V, W, F> UnaryOperator<V, W> for TryMap<V, W, F>
        where
            V: SafeValue + 'static,
            W: SafeValue + 'static,
            F: Fn(V) -> Result<W, Error> + Send + Sync + 'static,
        {
            fn validate(&self) -> Result<(), Error> {
                Ok(())
            }

            fn reverse_target(
                &self,
                output_target: crate::RangeId,
                out: &mut alloc::vec::Vec<crate::RangeId>,
            ) {
                out.push(output_target);
            }

            fn run<'a>(&'a self, input: QueryIter<'a, V>) -> Result<QueryIter<'a, W>, Error> {
                Ok(QueryIter::new(input.map(move |item| {
                    item.and_then(|(id, value)| Ok((id, (self.0)(value)?)))
                })))
            }
        }

        self.wrap_unary(TryMap(f, PhantomData))
    }
}

impl<V: SafeValue + 'static> Query<V, ReadSync> {
    /// 同期で評価できる [`Query`] を、非同期の評価経路へ渡せる [`ReadAsync`] へ変換する。
    pub fn into_async(self) -> Query<V, ReadAsync> {
        Query::new(self.0)
    }
}

impl<S: SyncSource + 'static> From<S> for Query<S::Value, ReadSync> {
    fn from(source: S) -> Self {
        Query::new(QueryNode::Source(Arc::new(SyncBox(source))))
    }
}

impl<S: Source<Mode = ReadAsync> + 'static> From<S> for Query<S::Value, ReadAsync> {
    fn from(source: S) -> Self {
        Query::new(QueryNode::Source(Arc::new(AsyncBox(source))))
    }
}
