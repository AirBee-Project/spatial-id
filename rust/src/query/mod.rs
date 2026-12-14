//! [`SpatialIdMap`](crate::collection::mem::SpatialIdMap) などのデータを組み合わせて変換する [`Query`]。

mod execution;
pub mod merge_policy;
pub(crate) mod ops;
mod plan;
mod query_iter;
mod traits;

pub use crate::error::QueryError;
pub use execution::QueryOutput;
pub use ops::unary::falloff::FalloffPattern;
pub(crate) use plan::PlanNode;
pub use plan::{QueryBinder, QueryValue};
pub(crate) use query_iter::{QueryIter, QueryStream};
pub(crate) use traits::sealed::{SourceSealed, SyncSourceSealed};
pub(crate) use traits::{
    AsyncBox, BinaryOperator, DynSource, DynUnary, SyncBox, UnaryNode, UnaryOperator,
};
pub use traits::{
    BoundMode, ReadAsync, ReadMode, ReadSync, SafeValue, Source, SyncSource, Template,
};

use crate::Error;
use crate::collection::{DiskValue, ValueType};
use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use core::marker::PhantomData;

/// 空間IDのデータを組み合わせて変換するクエリ。
///
/// `M` は評価の仕方を表す。[`ReadAsync`] の入力源を含むと `M` も [`ReadAsync`] になり、非同期でしか評価できない。
/// [`Query::input`] で作った未バインドの入力を含むと `M` は [`Template`] になり、評価するには [`Query::<V, Template>::bind`](Query::bind) などで入力を結びつける。
pub struct Query<V: SafeValue + 'static, M: ReadMode = ReadSync>(
    pub(crate) QueryNode<V>,
    PhantomData<fn() -> M>,
);

/// 子の読み方は親の `M` に含まれるので、子は読み方を区別せずに持つ。
///
/// 演算子と入力源は [`Arc`] で持ち、木を複製しても中身を写さずに済むようにする。
#[derive(Clone)]
pub(crate) enum QueryNode<V: SafeValue + 'static> {
    /// 演算の起点。`name` が `Some` なら JSON 化できる。
    Source {
        source: Arc<dyn DynSource<V>>,
        name: Option<(String, ValueType)>,
    },

    /// 未バインドの入力または JSON 復元木（パラメーター検証と JSON 書き出し・バインドを行える）
    Template(PlanNode),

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

impl<V: SafeValue + 'static> QueryNode<V> {
    pub(crate) fn to_plan_node(&self) -> Option<PlanNode> {
        match self {
            QueryNode::Source {
                name: Some((name, vt)),
                ..
            } => Some(PlanNode::Input {
                name: name.clone(),
                value_type: Some(vt.clone()),
            }),
            QueryNode::Source { name: None, .. } | QueryNode::Error(_) => None,
            QueryNode::Template(node) => Some(node.clone()),
            QueryNode::Unary(node) => node.to_plan_node(),
            QueryNode::Binary(op, lhs, rhs) => {
                let lhs = lhs.to_plan_node()?;
                let rhs = rhs.to_plan_node()?;
                op.to_plan_node(lhs, rhs)
            }
        }
    }
}

// 木の節は Arc で共有されるので、Clone は参照カウントの増加だけで済む
impl<V: SafeValue + 'static, M: ReadMode> Clone for Query<V, M> {
    fn clone(&self) -> Self {
        Query(self.0.clone(), PhantomData)
    }
}

// Queryの構築
impl<V: SafeValue + 'static, M: ReadMode> Query<V, M> {
    pub(crate) fn new(node: QueryNode<V>) -> Self {
        Query(node, PhantomData)
    }

    pub(crate) fn error(err: Error) -> Self {
        Query::new(QueryNode::Error(err))
    }

    /// `self` を単項演算子で包む。エラー状態ならそのエラーを引き継ぐ。
    pub(crate) fn wrap_unary<W, O>(self, op: O) -> Query<W, M>
    where
        W: SafeValue + 'static,
        O: UnaryOperator<V, W> + 'static,
    {
        match self.0 {
            QueryNode::Error(e) => Query::error(e),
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

    /// このクエリの宣言的なノードを取り出す。
    ///
    /// [`Query::input`] や [`Query::named`] など、名前付き入力だけで組み立てたクエリでのみ成功する。
    pub(crate) fn to_plan_node(&self) -> Result<PlanNode, Error> {
        if let QueryNode::Error(e) = &self.0 {
            return Err(e.clone());
        }
        self.validate()?;
        let node = self.0.to_plan_node().ok_or_else(|| {
            QueryError::InvalidPlan(String::from(
                "query contains unnamed sources or non-serializable operations",
            ))
        })?;
        node.validate_types()?;
        Ok(node)
    }

    /// このクエリを JSON 文字列へ変換する。
    ///
    /// [`Query::input`] や [`Query::named`] など、名前付き入力だけで組み立てたクエリでのみ成功する。
    pub fn to_json(&self) -> Result<String, Error> {
        self.to_plan_node()?.to_json()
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

impl Query<(), Template> {
    /// 名前と型だけを持つ未バインドの入力から [`Query`] を作る。
    ///
    /// 通常の演算メソッドで組み立てたあと、[`to_json`](Query::to_json) で取り出せる。
    /// 評価するには [`Query::<V, Template>::bind`](Query::bind) で入力源を結びつける。
    pub fn input<V: DiskValue + SafeValue + 'static>(
        name: impl Into<String>,
    ) -> Query<V, Template> {
        Query::new(QueryNode::Template(PlanNode::Input {
            name: name.into(),
            value_type: Some(V::value_type()),
        }))
    }

    /// 名前を付けた同期入力源から [`Query`] を作る。そのまま評価でき、[`to_json`](Query::to_json) もできる。
    pub fn named<S>(name: impl Into<String>, source: S) -> Query<S::Value, ReadSync>
    where
        S: SyncSource + 'static,
        S::Value: DiskValue,
    {
        Query::new(QueryNode::Source {
            source: Arc::new(SyncBox(source)),
            name: Some((name.into(), S::Value::value_type())),
        })
    }

    /// 名前を付けた非同期入力源から [`Query`] を作る。そのまま非同期に評価でき、[`to_json`](Query::to_json) もできる。
    pub fn named_async<S>(name: impl Into<String>, source: S) -> Query<S::Value, ReadAsync>
    where
        S: Source<Mode = ReadAsync> + 'static,
        S::Value: DiskValue,
    {
        Query::new(QueryNode::Source {
            source: Arc::new(AsyncBox(source)),
            name: Some((name.into(), S::Value::value_type())),
        })
    }
}

impl<V: DiskValue + SafeValue + 'static> Query<V, Template> {
    /// [`to_json`](Query::to_json) で書き出した JSON 文字列から未バインドの [`Query`] を復元する。
    ///
    /// JSON の出力型が `V` と一致しなければエラーを返す。
    /// 復元後は [`Query::<V, Template>::bind`](Query::bind) で入力源を結びつけて評価する。
    pub fn from_json(json: &str) -> Result<Self, Error> {
        let node = PlanNode::from_json(json)?;
        if node.output_type()? != V::value_type() {
            return Err(QueryError::TypeMismatch("query plan output type does not match V").into());
        }
        Ok(Query::new(QueryNode::Template(node)))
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
        Query::new(QueryNode::Source {
            source: Arc::new(SyncBox(source)),
            name: None,
        })
    }
}

impl<S: Source<Mode = ReadAsync> + 'static> From<S> for Query<S::Value, ReadAsync> {
    fn from(source: S) -> Self {
        Query::new(QueryNode::Source {
            source: Arc::new(AsyncBox(source)),
            name: None,
        })
    }
}
