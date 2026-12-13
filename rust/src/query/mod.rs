//! [`SpatialIdMap`](crate::collection::mem::SpatialIdMap) などのデータを組み合わせて変換する [`Query`]。

mod execution;
pub mod expr;
pub mod merge_policy;
pub(crate) mod ops;
mod query_iter;
mod traits;

pub use crate::error::QueryError;
pub use execution::QueryOutput;
pub use ops::unary::falloff::FalloffPattern;
pub use query_iter::{QueryIter, QueryStream};
pub(crate) use traits::{AsyncBox, BinaryOperator, DynSource, SyncBox, UnaryOperator};
pub use traits::{ReadAsync, ReadMode, ReadSync, SafeValue, Source, SyncSource};

use crate::collection::DiskValue;
use crate::{Error, RangeId};
use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::marker::PhantomData;
use expr::{CompiledExpr, IntoExpr};
use query_iter::BoxFuture;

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
    Unary(Arc<dyn UnaryOperator<V>>, Box<QueryNode<V>>),

    /// 二項演算
    Binary(
        Arc<dyn BinaryOperator<V>>,
        Box<QueryNode<V>>,
        Box<QueryNode<V>>,
    ),

    /// 値の型変換を伴う写像
    Map(Arc<dyn DynMapNode<V>>),

    /// エラー状態を保持
    Error(Error),
}

pub(crate) trait DynMapNode<O: SafeValue + 'static>: Send + Sync {
    fn validate(&self) -> Result<(), Error>;
    fn stream_within<'a>(&'a self, bounds: Vec<RangeId>) -> Result<QueryIter<'a, O>, Error>;
    fn stream_within_async<'a>(
        &'a self,
        bounds: Vec<RangeId>,
    ) -> BoxFuture<'a, Result<QueryIter<'a, O>, Error>>;
}

// Queryの構築
impl<V: SafeValue + 'static, M: ReadMode> Query<V, M> {
    fn new(node: QueryNode<V>) -> Self {
        Query(node, PhantomData)
    }

    /// `self` を単項演算子で包む。
    pub(crate) fn wrap_unary<O>(self, op: O) -> Self
    where
        O: UnaryOperator<V> + 'static,
    {
        Query::new(QueryNode::Unary(Arc::new(op), Box::new(self.0)))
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

impl<V: DiskValue + SafeValue + 'static, M: ReadMode> Query<V, M> {
    /// 式で要素を絞り込む。
    ///
    /// 式文字列（`&str`）のほか、型安全な [`expr::Expr<V, bool>`] を渡せる。
    /// 構文や型の不正は評価前（[`validate`](Self::validate) または評価開始時）に [`QueryError::InvalidExpression`] になる。
    ///
    /// ```
    /// use spatial_id::SingleId;
    /// use spatial_id::collection::mem::SpatialIdMap;
    /// use spatial_id::query::{Source, expr};
    ///
    /// let mut map = SpatialIdMap::new();
    /// let id = SingleId::new(20, 0, 100, 0)?;
    /// map.insert(id, 30_u8);
    ///
    /// let v = expr::value::<u8>();
    /// let filtered: SpatialIdMap<u8> = map
    ///     .clone()
    ///     .query()
    ///     .filter(v.ge(20))
    ///     .get(..)
    ///     .collect::<Result<_, _>>()?;
    /// assert_eq!(filtered.count(), 1);
    ///
    /// let by_str: SpatialIdMap<u8> = map
    ///     .query()
    ///     .filter("value >= 20")
    ///     .get(..)
    ///     .collect::<Result<_, _>>()?;
    /// assert_eq!(by_str.count(), 1);
    /// # Ok::<(), spatial_id::Error>(())
    /// ```
    pub fn filter(self, expr: impl IntoExpr<V, bool>) -> Self {
        if matches!(self.0, QueryNode::Error(_)) {
            return self;
        }
        match expr.into_compiled() {
            Ok(compiled) => self.wrap_unary(ExprFilter(compiled)),
            Err(e) => Query::new(QueryNode::Error(e.into())),
        }
    }

    /// 式で各要素の値を別の [`DiskValue`] 型へ変換する。
    ///
    /// 式文字列（`&str`）のほか、型安全な [`expr::Expr<V, O>`] を渡せる。
    /// 期待される出力型 `O` に合わせて型推論・検証を行い、不正な式は [`QueryError::InvalidExpression`] になる。
    pub fn map<O: DiskValue + SafeValue + 'static>(self, expr: impl IntoExpr<V, O>) -> Query<O, M> {
        if let QueryNode::Error(e) = self.0 {
            return Query::new(QueryNode::Error(e));
        }
        match expr.into_compiled() {
            Ok(compiled) => Query::new(QueryNode::Map(Arc::new(ExprMapNode::<V, O> {
                input: self.0,
                expr: compiled,
                _marker: PhantomData,
            }))),
            Err(e) => Query::new(QueryNode::Error(e.into())),
        }
    }
}

struct ExprFilter(CompiledExpr);

impl<V: DiskValue + SafeValue + 'static> UnaryOperator<V> for ExprFilter {
    fn validate(&self) -> Result<(), Error> {
        Ok(())
    }

    fn run<'a>(&'a self, input: QueryIter<'a, V>) -> Result<QueryIter<'a, V>, Error> {
        Ok(QueryIter::new(input.filter(move |item| match item {
            Ok((_, v)) => self.0.eval(&v.to_expr_value()).as_bool(),
            Err(_) => true,
        })))
    }

    fn reverse_target(&self, output_target: RangeId, out: &mut Vec<RangeId>) {
        out.push(output_target);
    }
}

struct ExprMapNode<V: SafeValue + 'static, O: SafeValue + 'static> {
    input: QueryNode<V>,
    expr: CompiledExpr,
    _marker: PhantomData<fn() -> O>,
}

impl<V: DiskValue + SafeValue + 'static, O: DiskValue + SafeValue + 'static> DynMapNode<O>
    for ExprMapNode<V, O>
{
    fn validate(&self) -> Result<(), Error> {
        self.input.validate()
    }

    fn stream_within<'a>(&'a self, bounds: Vec<RangeId>) -> Result<QueryIter<'a, O>, Error> {
        let iter = self.input.stream_within(bounds)?;
        Ok(QueryIter::new(iter.map(move |item| {
            item.map(|(id, v)| {
                let out = self.expr.eval(&v.to_expr_value());
                let converted =
                    O::from_expr_value(out).expect("コンパイル時に出力型が検証されている");
                (id, converted)
            })
        })))
    }

    fn stream_within_async<'a>(
        &'a self,
        bounds: Vec<RangeId>,
    ) -> BoxFuture<'a, Result<QueryIter<'a, O>, Error>> {
        Box::pin(async move {
            let iter = self.input.stream_within_async(bounds).await?;
            Ok(QueryIter::new(iter.map(move |item| {
                item.map(|(id, v)| {
                    let out = self.expr.eval(&v.to_expr_value());
                    let converted =
                        O::from_expr_value(out).expect("コンパイル時に出力型が検証されている");
                    (id, converted)
                })
            })))
        })
    }
}
