use crate::{Error, FlexId, RangeId, SingleId, ZoomLevel};
use alloc::boxed::Box;
use core::convert::Infallible;
use core::iter::FusedIterator;
use core::pin::Pin;
use core::task::{Context, Poll};
use futures_util::future::Either;
use futures_util::{Stream, StreamExt, stream};

/// [`SpatialIdIter`] が返す要素。[`RangeId`] と [`SingleId`] の形に変えられる。
pub trait SpatialIdItem {
    /// [`RangeId`] に変えた形。
    type Range;
    /// [`SingleId`] に展開した形。
    type Single;
    /// ズームレベルをそろえて [`SingleId`] に展開した形。そろえられない要素は [`Err`] になる。
    type SingleAtZoom;
    /// 木が保持する [`FlexId`] のままの形。[`RangeId`] の要素は [`FlexId`] に戻せないので [`Infallible`] になり、
    /// [`SpatialIdIter::flex_ids`] を使えない。
    type Flex;

    fn into_range(self) -> Self::Range;

    fn into_singles(self) -> impl Iterator<Item = Self::Single>;

    /// 空間をズームレベル `z` にそろえて [`SingleId`] に展開する。`z` より細かい要素は [`Err`] を1つ返す。
    fn into_singles_at_zoom(self, z: ZoomLevel) -> impl Iterator<Item = Self::SingleAtZoom>;
}

impl SpatialIdItem for RangeId {
    type Range = RangeId;
    type Single = SingleId;
    type SingleAtZoom = Result<SingleId, Error>;
    type Flex = Infallible;

    #[inline]
    fn into_range(self) -> RangeId {
        self
    }

    fn into_singles(self) -> impl Iterator<Item = SingleId> {
        self.single_ids()
    }

    fn into_singles_at_zoom(self, z: ZoomLevel) -> impl Iterator<Item = Result<SingleId, Error>> {
        let (singles, err) = match self.spatial_children_at_zoom(z.get()) {
            Ok(range) => (Some(range.single_ids().map(Ok)), None),
            Err(e) => (None, Some(Err(e))),
        };
        singles.into_iter().flatten().chain(err)
    }
}

impl SpatialIdItem for FlexId {
    type Range = RangeId;
    type Single = SingleId;
    type SingleAtZoom = Result<SingleId, Error>;
    type Flex = FlexId;

    #[inline]
    fn into_range(self) -> RangeId {
        RangeId::from(self)
    }

    fn into_singles(self) -> impl Iterator<Item = SingleId> {
        self.single_ids()
    }

    fn into_singles_at_zoom(self, z: ZoomLevel) -> impl Iterator<Item = Result<SingleId, Error>> {
        RangeId::from(self).into_singles_at_zoom(z)
    }
}

impl<V: Clone> SpatialIdItem for (RangeId, V) {
    type Range = (RangeId, V);
    type Single = (SingleId, V);
    type SingleAtZoom = Result<(SingleId, V), Error>;
    type Flex = Infallible;

    #[inline]
    fn into_range(self) -> (RangeId, V) {
        self
    }

    fn into_singles(self) -> impl Iterator<Item = (SingleId, V)> {
        let (id, value) = self;
        id.single_ids().map(move |single| (single, value.clone()))
    }

    fn into_singles_at_zoom(
        self,
        z: ZoomLevel,
    ) -> impl Iterator<Item = Result<(SingleId, V), Error>> {
        let (id, value) = self;
        id.into_singles_at_zoom(z)
            .map(move |single| Ok((single?, value.clone())))
    }
}

impl<V: Clone> SpatialIdItem for (FlexId, V) {
    type Range = (RangeId, V);
    type Single = (SingleId, V);
    type SingleAtZoom = Result<(SingleId, V), Error>;
    type Flex = (FlexId, V);

    #[inline]
    fn into_range(self) -> (RangeId, V) {
        (RangeId::from(self.0), self.1)
    }

    fn into_singles(self) -> impl Iterator<Item = (SingleId, V)> {
        let (id, value) = self;
        id.single_ids().map(move |single| (single, value.clone()))
    }

    fn into_singles_at_zoom(
        self,
        z: ZoomLevel,
    ) -> impl Iterator<Item = Result<(SingleId, V), Error>> {
        (RangeId::from(self.0), self.1).into_singles_at_zoom(z)
    }
}

/// ページを読みながら返すディスク版の要素。失敗は展開せずにそのまま返す。
impl<T, E> SpatialIdItem for Result<T, E>
where
    T: SpatialIdItem<SingleAtZoom = Result<<T as SpatialIdItem>::Single, Error>>,
    E: From<Error>,
{
    type Range = Result<T::Range, E>;
    type Single = Result<T::Single, E>;
    type SingleAtZoom = Result<T::Single, E>;
    type Flex = Result<T::Flex, E>;

    #[inline]
    fn into_range(self) -> Self::Range {
        self.map(T::into_range)
    }

    fn into_singles(self) -> impl Iterator<Item = Self::Single> {
        let (singles, err) = match self {
            Ok(entry) => (Some(entry.into_singles().map(Ok)), None),
            Err(err) => (None, Some(Err(err))),
        };
        singles.into_iter().flatten().chain(err)
    }

    fn into_singles_at_zoom(self, z: ZoomLevel) -> impl Iterator<Item = Self::SingleAtZoom> {
        let (singles, err) = match self {
            Ok(entry) => (
                Some(
                    entry
                        .into_singles_at_zoom(z)
                        .map(|single| single.map_err(E::from)),
                ),
                None,
            ),
            Err(err) => (None, Some(Err(err))),
        };
        singles.into_iter().flatten().chain(err)
    }
}

/// コレクションの各メソッドが返すイテレーター。
///
/// 既定では [`FlexId`] を [`RangeId`] に変えて返す。
/// 木が保持する [`FlexId`] のまま受け取るには [`SpatialIdIter::flex_ids`]、
/// 各要素を [`SingleId`] へ展開するには [`SpatialIdIter::single_ids`] と [`SpatialIdIter::single_ids_at_zoom`] を使う。
///
/// コレクションの `iter` が返すものでは、`S` が元のコレクションになり、`time_interval` で時間方向に結合した列に切り替えられる。
/// 結合した列の要素は木が保持する [`FlexId`] ではないので、`flex_ids` は使えない。
///
/// ```compile_fail
/// # use spatial_id::collection::mem::SpatialIdSet;
/// # use spatial_id::time::AllowedIntervals;
/// let set = SpatialIdSet::new();
/// set.iter().time_interval(AllowedIntervals::calendar()).flex_ids();
/// ```
#[derive(Clone, Debug)]
pub struct SpatialIdIter<I, S = ()>(I, S);

impl<I> SpatialIdIter<I> {
    pub(crate) fn new(inner: I) -> Self {
        Self(inner, ())
    }
}

impl<I, S> SpatialIdIter<I, S> {
    pub(crate) fn with_source(inner: I, source: S) -> Self {
        Self(inner, source)
    }

    pub(crate) fn into_parts(self) -> (I, S) {
        (self.0, self.1)
    }
}

impl<I, S> SpatialIdIter<I, S>
where
    I: Iterator<Item: SpatialIdItem<Flex = I::Item>>,
{
    /// 木が保持する [`FlexId`] をそのまま返すイテレーターへ切り替える。
    pub fn flex_ids(self) -> I {
        self.0
    }
}

impl<I, S> SpatialIdIter<I, S>
where
    I: Iterator<Item: SpatialIdItem>,
{
    /// 各要素を、その要素のズームレベルのまま [`SingleId`] へ展開して返すイテレーターへ切り替える。
    pub fn single_ids(self) -> impl Iterator<Item = <I::Item as SpatialIdItem>::Single> {
        self.0.flat_map(SpatialIdItem::into_singles)
    }

    /// 各要素の空間をズームレベル `z` にそろえ、[`SingleId`] へ展開して返すイテレーターへ切り替える。
    ///
    /// `z` には数値も [`ZoomLevel`] も渡せるので、`max_zoomlevel` で求めた値もそのまま渡せる。
    /// `z` が範囲外なら最初に、`z` より細かい要素に来たらその位置で、[`Err`] を返して終わる。
    pub fn single_ids_at_zoom<T, E>(
        self,
        z: impl TryInto<ZoomLevel, Error: Into<Error>>,
    ) -> impl Iterator<Item = Result<T, E>>
    where
        I::Item: SpatialIdItem<SingleAtZoom = Result<T, E>>,
        E: From<Error>,
    {
        let (zoom, invalid) = match z.try_into() {
            Ok(zoom) => (zoom, None),
            // 範囲外なら要素は読まないので、ここで渡すズームレベルは使われない
            Err(e) => (ZoomLevel::MAX, Some(Err(E::from(e.into())))),
        };
        let mut singles = self.0.flat_map(move |item| item.into_singles_at_zoom(zoom));
        let mut failed = invalid.is_some();
        invalid.into_iter().chain(core::iter::from_fn(move || {
            if failed {
                return None;
            }
            let item = singles.next()?;
            failed = item.is_err();
            Some(item)
        }))
    }
}

impl<I, S> Iterator for SpatialIdIter<I, S>
where
    I: Iterator<Item: SpatialIdItem>,
{
    type Item = <I::Item as SpatialIdItem>::Range;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(SpatialIdItem::into_range)
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }

    #[inline]
    fn count(self) -> usize {
        self.0.count()
    }

    #[inline]
    fn last(self) -> Option<Self::Item> {
        self.0.last().map(SpatialIdItem::into_range)
    }

    #[inline]
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        self.0.nth(n).map(SpatialIdItem::into_range)
    }

    #[inline]
    fn fold<B, F>(self, init: B, mut f: F) -> B
    where
        F: FnMut(B, Self::Item) -> B,
    {
        self.0.fold(init, |acc, entry| f(acc, entry.into_range()))
    }
}

impl<I, S> ExactSizeIterator for SpatialIdIter<I, S>
where
    I: ExactSizeIterator<Item: SpatialIdItem>,
{
    #[inline]
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl<I, S> FusedIterator for SpatialIdIter<I, S> where I: FusedIterator<Item: SpatialIdItem> {}

/// 非同期に読むコレクションの各メソッドが返す列。[`SpatialIdIter`] の [`Stream`] 版で、切り替えのメソッドも同じ。
///
/// 既定では [`FlexId`] を [`RangeId`] に変えて返す。
/// 木が保持する [`FlexId`] のまま受け取るには [`SpatialIdStream::flex_ids`]、
/// 各要素を [`SingleId`] へ展開するには [`SpatialIdStream::single_ids`] と [`SpatialIdStream::single_ids_at_zoom`] を使う。
///
/// コレクションの `iter` が返すものでは、`S` が元のコレクションになり、`time_interval` で時間方向に結合した列に切り替えられる。
/// 結合した列の要素は木が保持する [`FlexId`] ではないので、`flex_ids` は使えない。
#[derive(Debug)]
pub struct SpatialIdStream<St, S = ()>(St, S);

impl<St> SpatialIdStream<St> {
    #[cfg_attr(not(any(feature = "disk", feature = "http")), allow(dead_code))]
    pub(crate) fn new(inner: St) -> Self {
        Self(inner, ())
    }
}

impl<St, S> SpatialIdStream<St, S> {
    #[cfg_attr(not(any(feature = "disk", feature = "http")), allow(dead_code))]
    pub(crate) fn with_source(inner: St, source: S) -> Self {
        Self(inner, source)
    }

    #[cfg_attr(not(any(feature = "disk", feature = "http")), allow(dead_code))]
    pub(crate) fn into_parts(self) -> (St, S) {
        (self.0, self.1)
    }
}

impl<St, S> SpatialIdStream<St, S>
where
    St: Stream<Item: SpatialIdItem<Flex = St::Item>>,
{
    /// 木が保持する [`FlexId`] をそのまま返す列へ切り替える。
    pub fn flex_ids(self) -> St {
        self.0
    }
}

impl<St, S> SpatialIdStream<St, S>
where
    St: Stream<Item: SpatialIdItem>,
{
    /// 各要素を、その要素のズームレベルのまま [`SingleId`] へ展開して返す列へ切り替える。
    pub fn single_ids(self) -> impl Stream<Item = <St::Item as SpatialIdItem>::Single> {
        self.0.flat_map(|item| stream::iter(item.into_singles()))
    }

    /// 各要素の空間をズームレベル `z` にそろえ、[`SingleId`] へ展開して返す列へ切り替える。
    ///
    /// `z` には数値も [`ZoomLevel`] も渡せる。
    /// `z` が範囲外なら最初に、`z` より細かい要素に来たらその位置で、[`Err`] を返して終わる。
    pub fn single_ids_at_zoom<T, E>(
        self,
        z: impl TryInto<ZoomLevel, Error: Into<Error>>,
    ) -> impl Stream<Item = Result<T, E>>
    where
        St::Item: SpatialIdItem<SingleAtZoom = Result<T, E>>,
        E: From<Error>,
    {
        let zoom = match z.try_into() {
            Ok(zoom) => zoom,
            // 範囲外なら要素を読まずに終わる
            Err(e) => return Either::Left(stream::iter([Err(E::from(e.into()))])),
        };
        let singles = Box::pin(
            self.0
                .flat_map(move |item| stream::iter(item.into_singles_at_zoom(zoom))),
        );
        // 失敗のあとは、次の要素を読みに行かずに終わる
        Either::Right(stream::unfold(
            (singles, false),
            |(mut singles, failed)| async move {
                if failed {
                    return None;
                }
                let item = singles.next().await?;
                let failed = item.is_err();
                Some((item, (singles, failed)))
            },
        ))
    }
}

impl<St, S> Stream for SpatialIdStream<St, S>
where
    St: Stream<Item: SpatialIdItem> + Unpin,
    S: Unpin,
{
    type Item = <St::Item as SpatialIdItem>::Range;

    #[inline]
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        Pin::new(&mut self.0)
            .poll_next(cx)
            .map(|item| item.map(SpatialIdItem::into_range))
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}
