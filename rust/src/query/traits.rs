use crate::query::query_iter::{BoxFuture, QueryIter, QueryStream};
use crate::query::{PlanNode, Query, QueryNode};
use crate::{Error, RangeId};
use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;

/// [`Query`] が扱える値。条件を満たす型には自動で実装される。
pub trait SafeValue: PartialEq + Clone + Send + Sync {}

impl<T: PartialEq + Clone + Send + Sync> SafeValue for T {}

/// クエリの入力源となるコレクションを表すトレイト。
///
/// 実装はこのクレートのコレクションに限り、外部の型には実装できない。
pub trait Source: sealed::SourceSealed<Self::Value> + Send + Sync {
    type Value: SafeValue;

    /// 同期で読めるなら [`ReadSync`]、非同期でしか読めないなら [`ReadAsync`]。
    type Mode: ReadMode;

    fn query(self) -> Query<Self::Value, Self::Mode>
    where
        Self: Sized + 'static + Into<Query<Self::Value, Self::Mode>>,
    {
        self.into()
    }
}

/// 同期でも読める [`Source`]。
///
/// 実装はこのクレートのコレクションに限り、外部の型には実装できない。
pub trait SyncSource: Source<Mode = ReadSync> + sealed::SyncSourceSealed<Self::Value> {}

impl<S: Source> sealed::SourceSealed<S::Value> for Arc<S> {
    fn read_async<'a>(&'a self, targets: &'a [RangeId]) -> QueryStream<'a, S::Value> {
        (**self).read_async(targets)
    }
}

impl<S: Source> Source for Arc<S> {
    type Value = S::Value;
    type Mode = S::Mode;
}

impl<S: SyncSource> sealed::SyncSourceSealed<S::Value> for Arc<S> {
    fn read<'a>(&'a self, targets: &[RangeId]) -> Result<QueryIter<'a, S::Value>, Error> {
        (**self).read(targets)
    }
}

impl<S: SyncSource> SyncSource for Arc<S> {}

/// [`Query`] の評価の仕方を表す型。[`ReadSync`]・[`ReadAsync`]・[`Template`] だけが実装する。
pub trait ReadMode: sealed::Sealed + Send + Sync + 'static {
    /// この読み方と [`ReadAsync`] を組み合わせた読み方。[`Template`] なら [`Template`]、それ以外は [`ReadAsync`]。
    type JoinAsync: ReadMode;

    /// この読み方と `M` の入力源を組み合わせた [`Query`] の読み方。
    /// どちらかが [`Template`] なら [`Template`]、そうでなくどちらかが [`ReadAsync`] なら [`ReadAsync`]。
    type Join<M: ReadMode>: ReadMode;
}

/// 入力源が結びついており、評価できる [`ReadMode`]。[`ReadSync`] と [`ReadAsync`] だけが実装する。
pub trait BoundMode: ReadMode {}

/// 同期でも非同期でも評価できる。
pub enum ReadSync {}

/// 非同期でしか評価できない。
pub enum ReadAsync {}

/// 入力源がまだ結びついていない。評価するには [`Query::bind`](crate::query::Query::bind) や [`Query::bind_async`](crate::query::Query::bind_async) で入力を結びつける。
pub enum Template {}

impl ReadMode for ReadSync {
    type JoinAsync = ReadAsync;
    type Join<M: ReadMode> = M;
}

impl ReadMode for ReadAsync {
    type JoinAsync = ReadAsync;
    type Join<M: ReadMode> = M::JoinAsync;
}

impl ReadMode for Template {
    type JoinAsync = Template;
    type Join<M: ReadMode> = Template;
}

impl BoundMode for ReadSync {}
impl BoundMode for ReadAsync {}

pub(crate) mod sealed {
    use crate::query::query_iter::{QueryIter, QueryStream};
    use crate::{Error, RangeId};

    pub trait Sealed {}
    impl Sealed for super::ReadSync {}
    impl Sealed for super::ReadAsync {}
    impl Sealed for super::Template {}

    pub trait SourceSealed<V> {
        /// `targets` のどれかと重なる要素を、それぞれ1回ずつ、[`QueryIter`] の制約を満たす順に非同期に返す。
        fn read_async<'a>(&'a self, targets: &'a [RangeId]) -> QueryStream<'a, V>;
    }

    pub trait SyncSourceSealed<V>: SourceSealed<V> {
        /// [`SourceSealed::read_async`] と同じ要素を、[`QueryIter`] で同期に返す。
        fn read<'a>(&'a self, targets: &[RangeId]) -> Result<QueryIter<'a, V>, Error>;
    }
}

/// [`Query`] の木に置く、読み方を消した入力源。
pub(crate) trait DynSource<V>: Send + Sync {
    /// 同期の評価は [`ReadSync`] の [`Query`] からしか始まらないので、[`ReadAsync`] の入力源では呼ばれない。
    fn read<'a>(&'a self, targets: &[RangeId]) -> Result<QueryIter<'a, V>, Error>;

    fn read_async<'a>(&'a self, targets: &'a [RangeId]) -> QueryStream<'a, V>;
}

/// [`ReadSync`] の入力源を [`DynSource`] にする包み。
pub(crate) struct SyncBox<S>(pub(crate) S);

/// [`ReadAsync`] の入力源を [`DynSource`] にする包み。
pub(crate) struct AsyncBox<S>(pub(crate) S);

impl<S: SyncSource> DynSource<S::Value> for SyncBox<S> {
    fn read<'a>(&'a self, targets: &[RangeId]) -> Result<QueryIter<'a, S::Value>, Error> {
        self.0.read(targets)
    }

    fn read_async<'a>(&'a self, targets: &'a [RangeId]) -> QueryStream<'a, S::Value> {
        self.0.read_async(targets)
    }
}

impl<S: Source<Mode = ReadAsync>> DynSource<S::Value> for AsyncBox<S> {
    fn read<'a>(&'a self, _targets: &[RangeId]) -> Result<QueryIter<'a, S::Value>, Error> {
        unreachable!("ReadAsync の入力源を同期で評価した")
    }

    fn read_async<'a>(&'a self, targets: &'a [RangeId]) -> QueryStream<'a, S::Value> {
        self.0.read_async(targets)
    }
}

/// 二項演算子の定義。
pub(crate) trait BinaryOperator<V: SafeValue + 'static>: Send + Sync {
    /// パラメーターの事前検証
    fn validate(&self) -> Result<(), Error> {
        Ok(())
    }

    /// [`QueryIter`] の制約を満たす `lhs` と `rhs` を受け取り、二項演算した結果を同じ制約を満たす列で返す。
    fn run<'a>(
        &'a self,
        lhs: QueryIter<'a, V>,
        rhs: QueryIter<'a, V>,
    ) -> Result<QueryIter<'a, V>, Error>;

    /// JSON 書き出し用のノードへ変換する。シリアライズできない演算子は `None` を返す。
    fn to_plan_node(&self, _lhs: PlanNode, _rhs: PlanNode) -> Option<PlanNode> {
        None
    }
}

/// 単項演算子の定義。`Out` を省くと入力と同じ型 `In` を出力する。
pub(crate) trait UnaryOperator<In: SafeValue + 'static, Out: SafeValue + 'static = In>:
    Send + Sync
{
    /// パラメーターの事前検証
    fn validate(&self) -> Result<(), Error>;

    /// [`QueryIter`] の制約を満たす `input` を受け取り、単項演算した結果を同じ制約を満たす列で返す。
    fn run<'a>(&'a self, input: QueryIter<'a, In>) -> Result<QueryIter<'a, Out>, Error>;

    /// 与えられた出力領域を計算するために必要な入力領域を `out` へ追加する。
    fn reverse_target(&self, output_target: RangeId, out: &mut Vec<RangeId>);

    /// 出力領域 `bounds` を得るのに必要な入力領域を、重複なく返す。
    fn input_bounds(&self, bounds: Vec<RangeId>) -> Vec<RangeId> {
        let mut req = Vec::with_capacity(bounds.len());
        for r in bounds {
            self.reverse_target(r, &mut req);
        }
        req.sort_unstable();
        req.dedup();
        req
    }

    /// JSON 書き出し用のノードへ変換する。シリアライズできない演算子は `None` を返す。
    fn to_plan_node(&self, _input: PlanNode) -> Option<PlanNode> {
        None
    }
}

/// [`Query`] の木に置く、入力の値の型を消した単項演算ノード。
pub(crate) trait DynUnary<Out: SafeValue + 'static>: Send + Sync {
    fn validate(&self) -> Result<(), Error>;

    fn stream_within<'a>(&'a self, bounds: Vec<RangeId>) -> Result<QueryIter<'a, Out>, Error>;

    fn stream_within_async<'a>(
        &'a self,
        bounds: Vec<RangeId>,
    ) -> BoxFuture<'a, Result<QueryIter<'a, Out>, Error>>;

    fn to_plan_node(&self) -> Option<PlanNode>;
}

/// [`UnaryOperator`] とその入力 [`QueryNode`] を [`DynUnary`] にする包み。
pub(crate) struct UnaryNode<O, In: SafeValue + 'static> {
    pub(crate) op: O,
    pub(crate) input: QueryNode<In>,
}

impl<In, Out, O> DynUnary<Out> for UnaryNode<O, In>
where
    In: SafeValue + 'static,
    Out: SafeValue + 'static,
    O: UnaryOperator<In, Out>,
{
    fn validate(&self) -> Result<(), Error> {
        self.input.validate()?;
        self.op.validate()
    }

    fn stream_within<'a>(&'a self, bounds: Vec<RangeId>) -> Result<QueryIter<'a, Out>, Error> {
        self.op
            .run(self.input.stream_within(self.op.input_bounds(bounds))?)
    }

    fn stream_within_async<'a>(
        &'a self,
        bounds: Vec<RangeId>,
    ) -> BoxFuture<'a, Result<QueryIter<'a, Out>, Error>> {
        Box::pin(async move {
            let input = self
                .input
                .stream_within_async(self.op.input_bounds(bounds))
                .await?;
            self.op.run(input)
        })
    }

    fn to_plan_node(&self) -> Option<PlanNode> {
        let input = self.input.to_plan_node()?;
        self.op.to_plan_node(input)
    }
}
