use crate::collection::time_interval::{Coalescer, Step};
use crate::query::query_iter::{BoxFuture, QueryIter};
use crate::query::{QueryNode, ReadMode, ReadSync, SafeValue};
use crate::{AllowedIntervals, Error, FlexId, RangeId, SingleId, SpatialIdSet, ZoomLevel};
use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use core::marker::PhantomData;
use core::pin::Pin;
use core::task::{Context, Poll, ready};
use futures_util::{FutureExt, Stream};

/// [`Query::get`](crate::query::Query::get) などの結果を順に返す列。
///
/// どの読み方でも [`Stream`] として読め、入力源を [`Source::read_async`](crate::query::Source::read_async) で読む。
/// `M` が [`ReadSync`] のときは [`Iterator`] としても読め、入力源を [`SyncSource::read`](crate::query::SyncSource::read) で読む。
/// [`flex_ids`](Self::flex_ids) などで切り替えた列も同じように読めるので、同期か非同期かで使うメソッドは変わらない。
/// 結果をまとめて受け取るには、[`Iterator::collect`] や `TryStreamExt::try_collect` で受け取るコレクションに集める。
///
/// ```
/// # use spatial_id::collection::mem::SpatialIdMap;
/// # use spatial_id::query::Source;
/// # let table = SpatialIdMap::<u32>::new();
/// let map: SpatialIdMap<u32> = table.query().get(..).collect::<Result<_, _>>()?;
/// # Ok::<(), spatial_id::Error>(())
/// ```
///
/// 検証や評価の開始に失敗すると、最初の要素として [`Err`] を返して終わる。
/// 読み出しや演算に失敗すると、その位置で [`Err`] を返す。
///
/// 要素は [`RangeId`] で返す。木が保持する [`FlexId`] のまま受け取るには [`flex_ids`](Self::flex_ids)、
/// 各要素を [`SingleId`] へ展開するには [`single_ids`](Self::single_ids) と [`single_ids_at_zoom`](Self::single_ids_at_zoom)、
/// 時間方向に隣り合う同じ値を結合するには [`time_interval`](Self::time_interval) を使う。
/// 結合した列の要素は木が保持する [`FlexId`] ではないので、`flex_ids` は使えない。
///
/// ```compile_fail
/// # use spatial_id::collection::mem::SpatialIdMap;
/// # use spatial_id::query::Source;
/// # use spatial_id::time::AllowedIntervals;
/// let query = SpatialIdMap::<u32>::new().query();
/// query.get(..).time_interval(AllowedIntervals::calendar()).flex_ids();
/// ```
///
/// 返す要素は互いに素である。全体を評価したときと [`Query::get_overlapping`](crate::query::Query::get_overlapping) の結果は FlexId の Z-order 列になるが、
/// [`Query::get`](crate::query::Query::get) で `targets` に切り取った結果は、`targets` の形によって順序が前後することがある。
///
/// `T` は返す ID の型（[`RangeId`]・[`FlexId`]・[`SingleId`]）。`P` は時間方向に結合する前なら [`FlexId`]、結合したあとなら [`RangeId`]。
pub struct QueryOutput<'a, V: SafeValue + 'static, M: ReadMode = ReadSync, T = RangeId, P = FlexId>
{
    ranges: Ranges<'a, V>,
    singles: Singles<'a, V>,
    form: PhantomData<fn(T, P) -> M>,
}

/// 評価した要素を [`RangeId`] で取り出す。時間方向に結合するなら、結合してから取り出す。
struct Ranges<'a, V: SafeValue + 'static> {
    eval: Evaluation<'a, V>,
    merge: Option<Coalescer<'a, V, Error>>,
    // Stream として読むときに、結合のために引き直している部分評価
    lookup: Option<BoxFuture<'a, Result<QueryIter<'a, V>, Error>>>,
}

type ExpandedSingles<'a, V> = Box<dyn Iterator<Item = Result<(SingleId, V), Error>> + Send + 'a>;

/// [`Ranges`] が返す要素を [`SingleId`] へ展開する。
struct Singles<'a, V> {
    zoom: Option<ZoomLevel>,
    // 範囲外のズームレベルを渡されたときの失敗。要素を読む前に返す
    invalid: Option<Error>,
    front: Option<ExpandedSingles<'a, V>>,
    done: bool,
}

struct Evaluation<'a, V: SafeValue + 'static> {
    query: &'a QueryNode<V>,
    targets: Vec<RangeId>,
    filter: Filter,
    // 切り取った断片を、返す順の逆に積んでおく
    pending: Vec<(FlexId, V)>,
    state: State<'a, V>,
}

/// 評価した要素を `targets` でどう絞るか。
enum Filter {
    /// 全体を評価するので、範囲との交差も切り取りも要らない
    Whole,
    /// `targets` と交差する要素をそのまま返す
    Overlapping,
    /// `targets` の和。要素との共通部分を、互いに素な FlexId の Z-order 列で取り出すのに使う
    Clip(SpatialIdSet),
}

impl Filter {
    /// 評価した要素のうち、`targets` の中にある部分を `out` に渡す。
    fn apply<V: Clone>(
        &self,
        targets: &[RangeId],
        id: FlexId,
        value: V,
        mut out: impl FnMut((FlexId, V)),
    ) {
        match self {
            Filter::Whole => out((id, value)),
            Filter::Overlapping => {
                if targets.iter().any(|t| id.intersects_range(t)) {
                    out((id, value));
                }
            }
            Filter::Clip(clipper) => {
                for piece in clipper.get(id).flex_ids() {
                    out((piece, value.clone()));
                }
            }
        }
    }
}

enum State<'a, V> {
    Idle,
    /// Stream として読むときの、評価を始めている途中
    Starting(BoxFuture<'a, Result<QueryIter<'a, V>, Error>>),
    Running(QueryIter<'a, V>),
    Done,
}

impl<'a, V: SafeValue + 'static, M: ReadMode> QueryOutput<'a, V, M> {
    pub(super) fn new(query: &'a QueryNode<V>, targets: Vec<RangeId>, clip: bool) -> Self {
        let filter = if targets == [RangeId::WHOLE] {
            Filter::Whole
        } else if clip {
            Filter::Clip(targets.iter().copied().collect())
        } else {
            Filter::Overlapping
        };
        Self {
            ranges: Ranges {
                eval: Evaluation {
                    query,
                    targets,
                    filter,
                    pending: Vec::new(),
                    state: State::Idle,
                },
                merge: None,
                lookup: None,
            },
            singles: Singles {
                zoom: None,
                invalid: None,
                front: None,
                done: false,
            },
            form: PhantomData,
        }
    }

    /// 結果を [`FlexId`] で順に返す列にする。
    ///
    /// 要素の順序や評価の進み方、エラーの返し方は、この [`QueryOutput`] 自身を読む場合と同じ。
    pub fn flex_ids(self) -> QueryOutput<'a, V, M, FlexId> {
        self.into_form()
    }

    /// 時間方向に隣り合う同じ値の要素を最長まで結合し、`allowed` のうち区間を割り切る最も粗い単位で表した
    /// [`RangeId`] と値を返す列に切り替える。**ズームレベルは変えない**。
    ///
    /// 全件を集めずに、読んだ分だけ結合を進める。結合のために、要素の空間の直前と直後の1秒を部分評価で引き直すので、
    /// 演算が重い Query では、結合しない場合より時間がかかる。
    ///
    /// [`get_overlapping`](crate::query::Query::get_overlapping) のあとに付けても、
    /// [`get`](crate::query::Query::get) と同じく `targets` で切り取った結果を結合する。
    /// 切り取らない要素の形は評価の仕方によって変わり、時間方向のつながりを値だけで判定できないからである。
    ///
    /// ```
    /// # use spatial_id::collection::mem::SpatialIdMap;
    /// # use spatial_id::query::Source;
    /// # use spatial_id::{SingleId, time::{AllowedIntervals, Interval}};
    /// let base = SingleId::new(12, 0, 3638, 1614)?;
    /// let mut map = SpatialIdMap::new();
    /// map.insert(base.time_with(Interval::HOUR, 0)?, 7u32);
    /// map.insert(base.time_with(Interval::HOUR, 1)?, 7u32);
    ///
    /// let query = map.query();
    /// let (id, value) = query.get(..).time_interval(AllowedIntervals::calendar()).next().unwrap()?;
    /// assert_eq!((id.to_string(), value), ("12/0/3638/1614_3600/0:1".to_string(), 7));
    /// # Ok::<(), spatial_id::Error>(())
    /// ```
    pub fn time_interval(
        mut self,
        allowed: &'a AllowedIntervals,
    ) -> QueryOutput<'a, V, M, RangeId, RangeId> {
        let eval = &mut self.ranges.eval;
        if let Filter::Overlapping = eval.filter {
            eval.filter = Filter::Clip(eval.targets.iter().copied().collect());
        }
        self.ranges.merge = Some(Coalescer::new(allowed));
        self.into_form()
    }
}

impl<'a, V: SafeValue + 'static, M: ReadMode, P> QueryOutput<'a, V, M, RangeId, P> {
    /// 各要素を [`SingleId`] へ展開して順に返す列にする。
    ///
    /// 評価の進み方やエラーの返し方は、この [`QueryOutput`] 自身を読む場合と同じ。
    pub fn single_ids(self) -> QueryOutput<'a, V, M, SingleId, P> {
        self.into_form()
    }

    /// 各要素の空間をズームレベル `z` にそろえ、[`SingleId`] へ展開して順に返す列にする。
    ///
    /// `z` には数値も [`ZoomLevel`] も渡せる。`z` が範囲外なら最初に、`z` より細かい要素に来たらその位置で、
    /// [`Err`] を返して終わる。
    pub fn single_ids_at_zoom(
        mut self,
        z: impl TryInto<ZoomLevel, Error: Into<Error>>,
    ) -> QueryOutput<'a, V, M, SingleId, P> {
        match z.try_into() {
            Ok(zoom) => self.singles.zoom = Some(zoom),
            Err(e) => self.singles.invalid = Some(e.into()),
        }
        self.into_form()
    }
}

impl<'a, V: SafeValue + 'static, M: ReadMode, T, P> QueryOutput<'a, V, M, T, P> {
    fn into_form<T2, P2>(self) -> QueryOutput<'a, V, M, T2, P2> {
        QueryOutput {
            ranges: self.ranges,
            singles: self.singles,
            form: PhantomData,
        }
    }
}

impl<V: SafeValue + 'static, P> Iterator for QueryOutput<'_, V, ReadSync, RangeId, P> {
    type Item = Result<(RangeId, V), Error>;

    fn next(&mut self) -> Option<Self::Item> {
        self.ranges.next()
    }
}

impl<V: SafeValue + 'static> Iterator for QueryOutput<'_, V, ReadSync, FlexId> {
    type Item = Result<(FlexId, V), Error>;

    fn next(&mut self) -> Option<Self::Item> {
        self.ranges.eval.next_flex()
    }
}

impl<V: SafeValue + 'static, P> Iterator for QueryOutput<'_, V, ReadSync, SingleId, P> {
    type Item = Result<(SingleId, V), Error>;

    fn next(&mut self) -> Option<Self::Item> {
        let ranges = &mut self.ranges;
        match self.singles.next(|| Poll::Ready(ranges.next())) {
            Poll::Ready(item) => item,
            Poll::Pending => unreachable!("同期の読み出しは待たない"),
        }
    }
}

// 中身を pin したまま参照することはないので、`V` によらず動かしてよい
impl<V: SafeValue + 'static, M: ReadMode, T, P> Unpin for QueryOutput<'_, V, M, T, P> {}

/// [`Iterator::next`] と同じ要素を返す。最初の要素を読むときに、全ての入力源から評価に要る範囲を非同期に読み、
/// そのあとの演算と 2 件目からの要素は同期で返す。
impl<V: SafeValue + 'static, M: ReadMode, P> Stream for QueryOutput<'_, V, M, RangeId, P> {
    type Item = Result<(RangeId, V), Error>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.get_mut().ranges.poll_next(cx)
    }
}

impl<V: SafeValue + 'static, M: ReadMode> Stream for QueryOutput<'_, V, M, FlexId> {
    type Item = Result<(FlexId, V), Error>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.get_mut().ranges.eval.poll_next_flex(cx)
    }
}

impl<V: SafeValue + 'static, M: ReadMode, P> Stream for QueryOutput<'_, V, M, SingleId, P> {
    type Item = Result<(SingleId, V), Error>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        let ranges = &mut this.ranges;
        this.singles.next(|| ranges.poll_next(cx))
    }
}

impl<V: SafeValue + 'static> Ranges<'_, V> {
    fn next(&mut self) -> Option<Result<(RangeId, V), Error>> {
        let Some(merge) = &mut self.merge else {
            return Some(
                self.eval
                    .next_flex()?
                    .map(|(id, value)| (RangeId::from(id), value)),
            );
        };
        loop {
            match merge.step() {
                Step::Yield(item) => return item,
                Step::Lookup(probe) => merge.answer(self.eval.lookup(probe)),
                Step::Pull => merge.push(self.eval.next_flex()),
            }
        }
    }

    fn poll_next(&mut self, cx: &mut Context<'_>) -> Poll<Option<Result<(RangeId, V), Error>>> {
        let Some(merge) = &mut self.merge else {
            return self
                .eval
                .poll_next_flex(cx)
                .map(|item| item.map(|item| item.map(|(id, value)| (RangeId::from(id), value))));
        };
        loop {
            if let Some(lookup) = &mut self.lookup {
                let found = ready!(lookup.poll_unpin(cx));
                self.lookup = None;
                merge.answer(found.and_then(|found| self.eval.collect_within(found)));
                continue;
            }
            match merge.step() {
                Step::Yield(item) => return Poll::Ready(item),
                Step::Lookup(probe) => {
                    let probe = vec![RangeId::from(probe)];
                    self.lookup = Some(self.eval.query.stream_within_async(probe));
                }
                Step::Pull => merge.push(ready!(self.eval.poll_next_flex(cx))),
            }
        }
    }
}

impl<'a, V: SafeValue + 'static> Singles<'a, V> {
    fn next(
        &mut self,
        mut pull: impl FnMut() -> Poll<Option<Result<(RangeId, V), Error>>>,
    ) -> Poll<Option<Result<(SingleId, V), Error>>> {
        if let Some(e) = self.invalid.take() {
            self.done = true;
            return Poll::Ready(Some(Err(e)));
        }
        loop {
            if self.done {
                return Poll::Ready(None);
            }
            if let Some(item) = self.front.as_mut().and_then(Iterator::next) {
                self.done = item.is_err();
                return Poll::Ready(Some(item));
            }
            self.front = None;
            match ready!(pull()) {
                Some(Ok((range, value))) => self.front = Some(self.expand(range, value)),
                Some(Err(e)) => return Poll::Ready(Some(Err(e))),
                None => self.done = true,
            }
        }
    }

    fn expand(&self, range: RangeId, value: V) -> ExpandedSingles<'a, V> {
        let range = match self
            .zoom
            .map(|zoom| range.spatial_children_at_zoom(zoom.get()))
        {
            None => range,
            Some(Ok(range)) => range,
            Some(Err(e)) => return Box::new(core::iter::once(Err(e))),
        };
        Box::new(range.single_ids().map(move |id| Ok((id, value.clone()))))
    }
}

impl<'a, V: SafeValue + 'static> Evaluation<'a, V> {
    fn next_flex(&mut self) -> Option<Result<(FlexId, V), Error>> {
        if let State::Idle = self.state {
            let stream = self
                .query
                .validate()
                .and_then(|()| self.query.stream_within(self.targets.clone()));
            if let Err(e) = self.begin(stream) {
                return Some(Err(e));
            }
        }
        self.pull()
    }

    fn poll_next_flex(&mut self, cx: &mut Context<'_>) -> Poll<Option<Result<(FlexId, V), Error>>> {
        if let State::Idle = self.state {
            if let Err(e) = self.query.validate() {
                self.state = State::Done;
                return Poll::Ready(Some(Err(e)));
            }
            self.state = State::Starting(self.query.stream_within_async(self.targets.clone()));
        }
        if let State::Starting(starting) = &mut self.state {
            let stream = ready!(starting.poll_unpin(cx));
            if let Err(e) = self.begin(stream) {
                return Poll::Ready(Some(Err(e)));
            }
        }
        Poll::Ready(self.pull())
    }

    fn lookup(&self, probe: FlexId) -> Result<Vec<(FlexId, V)>, Error> {
        let found = self.query.stream_within(vec![RangeId::from(probe)])?;
        self.collect_within(found)
    }

    fn collect_within(&self, found: QueryIter<'a, V>) -> Result<Vec<(FlexId, V)>, Error> {
        let mut within = Vec::new();
        for item in found {
            let (id, value) = item?;
            self.filter
                .apply(&self.targets, id, value, |piece| within.push(piece));
        }
        Ok(within)
    }

    /// 評価を始めた結果 `stream` を受け取る。失敗したら、以降は何も返さないようにしてそのエラーを返す。
    fn begin(&mut self, stream: Result<QueryIter<'a, V>, Error>) -> Result<(), Error> {
        self.state = match stream {
            Ok(stream) => State::Running(stream),
            Err(e) => {
                self.state = State::Done;
                return Err(e);
            }
        };
        Ok(())
    }

    /// 始めた評価から、`targets` の中にある部分を 1 件取り出す。始めていなければ [`None`]。
    fn pull(&mut self) -> Option<Result<(FlexId, V), Error>> {
        loop {
            if let Some(piece) = self.pending.pop() {
                return Some(Ok(piece));
            }
            let State::Running(stream) = &mut self.state else {
                return None;
            };
            let (id, value) = match stream.next()? {
                Ok(item) => item,
                Err(e) => return Some(Err(e)),
            };
            // 入力源や演算は範囲の外にはみ出した要素も返しうるので、範囲の中にある部分だけを残す
            let pending = &mut self.pending;
            self.filter
                .apply(&self.targets, id, value, |piece| pending.push(piece));
            pending.reverse();
        }
    }
}
