use crate::collection::time_reconstruct::TimeReconstructor;
use crate::query::{QueryOutput, ReadAsync, SafeValue};
use crate::{AllowedIntervals, Error, FlexId, RangeId, SingleId, SpatialId};
use alloc::vec::Vec;
use core::convert::Infallible;
use core::iter::FusedIterator;
use core::mem;
use core::pin::Pin;
use core::task::{Context, Poll, ready};
use futures_util::Stream;

/// [`SpatialIdIter`] が読む要素。木が保持する [`FlexId`] と値に分けられ、ID を差し替えた形に戻せる。
pub trait SpatialIdItem {
    /// [`FlexId`] に添えた値。
    type Value: PartialEq + Clone;
    /// 要素が表す失敗。
    type Error;
    /// [`FlexId`] を `Id` に差し替えた形。
    type With<Id>;

    /// [`FlexId`] と値に分ける。
    fn split(self) -> Result<(FlexId, Self::Value), Self::Error>;

    /// [`split`](Self::split) の逆。ID を `Id` に差し替えて戻す。
    fn join<Id>(parts: Result<(Id, Self::Value), Self::Error>) -> Self::With<Id>;
}

impl SpatialIdItem for FlexId {
    type Value = ();
    type Error = Infallible;
    type With<Id> = Id;

    #[inline]
    fn split(self) -> Result<(FlexId, ()), Infallible> {
        Ok((self, ()))
    }

    #[inline]
    fn join<Id>(parts: Result<(Id, ()), Infallible>) -> Id {
        match parts {
            Ok((id, ())) => id,
            Err(never) => match never {},
        }
    }
}

impl<V: PartialEq + Clone> SpatialIdItem for (FlexId, V) {
    type Value = V;
    type Error = Infallible;
    type With<Id> = (Id, V);

    #[inline]
    fn split(self) -> Result<(FlexId, V), Infallible> {
        Ok(self)
    }

    #[inline]
    fn join<Id>(parts: Result<(Id, V), Infallible>) -> (Id, V) {
        match parts {
            Ok(pair) => pair,
            Err(never) => match never {},
        }
    }
}

/// ページを読みながら返す要素。失敗は結合せずにそのまま返す。
impl<T: SpatialIdItem<Error = Infallible>, E> SpatialIdItem for Result<T, E> {
    type Value = T::Value;
    type Error = E;
    type With<Id> = Result<T::With<Id>, E>;

    #[inline]
    fn split(self) -> Result<(FlexId, T::Value), E> {
        self.map(|entry| match entry.split() {
            Ok(parts) => parts,
            Err(never) => match never {},
        })
    }

    #[inline]
    fn join<Id>(parts: Result<(Id, T::Value), E>) -> Self::With<Id> {
        parts.map(|parts| T::join(Ok(parts)))
    }
}

/// [`SpatialIdIter`] の中身になる列。[`Iterator`] のほか、[`ReadAsync`] の [`QueryOutput`] も読める。
pub trait SpatialIdRows {
    /// 列が返す要素。
    type Item: SpatialIdItem;
}

impl<I: Iterator<Item: SpatialIdItem>> SpatialIdRows for I {
    type Item = I::Item;
}

impl<'a, V: SafeValue + 'static> SpatialIdRows for QueryOutput<'a, V, ReadAsync> {
    type Item = Result<(FlexId, V), Error>;
}

/// コレクションやクエリの読み出しが返す列。
///
/// 既定では、時間方向に隣り合う同じ値の [`FlexId`] を結合した [`RangeId`] を返す。
/// 結合した区間は、それを表せる最も粗い単位（`gcd(開始秒, 幅)`）の1区間になる。
/// 単位を候補から選ぶには [`time_relabel`](Self::time_relabel) を使う。
///
/// 時間で分割されていない要素は来た順にそのまま返し、時間で分割された要素は中身を読み終えてから
/// `(空間, 開始秒)` の順に結合して最後に返す。木が保持する [`FlexId`] を Z-order のまま受け取るには
/// [`flex_ids`](Self::flex_ids)、[`SingleId`] へ展開するには [`single_ids`](Self::single_ids) を使う。
///
/// ```
/// # use spatial_id::collection::mem::SpatialIdSet;
/// # use spatial_id::{SingleId, time::{AllowedIntervals, Interval}};
/// let mut set = SpatialIdSet::new();
/// let id = SingleId::new(12, 0, 3638, 1614).unwrap();
/// set.insert(id.time_with(Interval::HOUR, 0).unwrap());
/// set.insert(id.time_with(Interval::HOUR, 1).unwrap());
///
/// assert_eq!(set.iter().next().unwrap().to_string(), "12/0/3638/1614_7200/0");
///
/// let got = set.iter().time_relabel(AllowedIntervals::calendar()).next().unwrap();
/// assert_eq!(got.to_string(), "12/0/3638/1614_3600/0:1");
/// ```
#[derive(Clone)]
pub struct SpatialIdIter<I: SpatialIdRows> {
    inner: I,
    units: Option<AllowedIntervals>,
    /// 時間で分割された要素。中身を読み終えるまでためる
    split: Vec<(FlexId, <I::Item as SpatialIdItem>::Value)>,
    /// 中身を読み終えたあとに、`split` を結合して返す列
    merged: Option<TimeReconstructor<<I::Item as SpatialIdItem>::Value>>,
}

impl<I: SpatialIdRows> SpatialIdIter<I> {
    /// `inner` の各要素を読む列を作る。
    pub fn new(inner: I) -> Self {
        Self {
            inner,
            units: None,
            split: Vec::new(),
            merged: None,
        }
    }

    /// 木が保持する [`FlexId`] を、結合せずに Z-order のまま返す列へ切り替える。
    pub fn flex_ids(self) -> I {
        self.inner
    }

    /// 結合した区間を、`units` の候補のうち区間を割り切る最も粗い単位で表す。
    ///
    /// [`AllowedIntervals`] は必ず全区間を表せる候補を含むので失敗しない。
    pub fn time_relabel(mut self, units: &AllowedIntervals) -> Self {
        self.units = Some(units.clone());
        self
    }

    /// 中身の1件を受け取る。そのまま返せるものは返し、時間で分割された要素はためて [`None`] を返す。
    #[allow(clippy::type_complexity)]
    fn accept(
        &mut self,
        item: I::Item,
    ) -> Option<
        Result<(RangeId, <I::Item as SpatialIdItem>::Value), <I::Item as SpatialIdItem>::Error>,
    > {
        match item.split() {
            // 全時間の要素と同じ空間には別の時間の要素がないので、結合する相手がいない
            Ok((id, value)) if id.t_zoomlevel() == 0 => Some(Ok((RangeId::from(id), value))),
            Ok(row) => {
                self.split.push(row);
                None
            }
            Err(e) => Some(Err(e)),
        }
    }

    /// 中身を読み終えたあとに、ためた要素を結合して1件ずつ返す。
    fn next_merged(&mut self) -> Option<(RangeId, <I::Item as SpatialIdItem>::Value)> {
        let merged = self
            .merged
            .get_or_insert_with(|| TimeReconstructor::new(mem::take(&mut self.split)));
        let (range, value) = merged.next()?;
        let range = match &self.units {
            None => range,
            Some(units) => {
                let (start, end) = range.seconds_range();
                range
                    .time_relabel(units.coarsest_dividing(start, end))
                    .expect("AllowedIntervals が選んだ単位は必ずこの区間を割り切る")
            }
        };
        Some((range, value))
    }
}

impl<I> SpatialIdIter<I>
where
    I: Iterator<Item: SpatialIdItem>,
{
    #[allow(clippy::type_complexity)]
    fn next_parts(
        &mut self,
    ) -> Option<
        Result<(RangeId, <I::Item as SpatialIdItem>::Value), <I::Item as SpatialIdItem>::Error>,
    > {
        if self.merged.is_none() {
            while let Some(item) = self.inner.next() {
                if let Some(out) = self.accept(item) {
                    return Some(out);
                }
            }
        }
        self.next_merged().map(Ok)
    }

    /// 結合した各要素を、返す要素のうち最も高いズームレベルにそろえた [`SingleId`] へ展開する。
    ///
    /// ズームレベルを決めるために、中身をすべて読んでから返し始める。
    pub fn single_ids(
        mut self,
    ) -> impl Iterator<Item = <I::Item as SpatialIdItem>::With<SingleId>> {
        let parts: Vec<_> = core::iter::from_fn(|| self.next_parts()).collect();
        let max_z = parts
            .iter()
            .filter_map(|part| part.as_ref().ok())
            .map(|(range, _)| range.z())
            .max()
            .unwrap_or_default();
        parts.into_iter().flat_map(move |part| {
            let (singles, err) = match part {
                Ok((range, value)) => {
                    let range = range
                        .spatial_children_at_zoom(max_z)
                        .expect("最も高いズームレベルは各要素のズームレベル以上");
                    let singles = range
                        .single_ids()
                        .map(move |single| I::Item::join(Ok((single, value.clone()))));
                    (Some(singles), None)
                }
                Err(e) => (None, Some(I::Item::join(Err(e)))),
            };
            singles.into_iter().flatten().chain(err)
        })
    }
}

impl<I> Iterator for SpatialIdIter<I>
where
    I: Iterator<Item: SpatialIdItem>,
{
    type Item = <I::Item as SpatialIdItem>::With<RangeId>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.next_parts().map(I::Item::join)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match &self.merged {
            Some(merged) => (0, merged.size_hint().1),
            None => (0, self.inner.size_hint().1.map(|n| n + self.split.len())),
        }
    }
}

impl<I> FusedIterator for SpatialIdIter<I> where I: Iterator<Item: SpatialIdItem> {}

impl<S> Stream for SpatialIdIter<S>
where
    S: SpatialIdRows + Stream<Item = <S as SpatialIdRows>::Item> + Unpin,
{
    type Item = <<S as SpatialIdRows>::Item as SpatialIdItem>::With<RangeId>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        if this.merged.is_none() {
            while let Some(item) = ready!(Pin::new(&mut this.inner).poll_next(cx)) {
                if let Some(out) = this.accept(item) {
                    return Poll::Ready(Some(<S as SpatialIdRows>::Item::join(out)));
                }
            }
        }
        Poll::Ready(
            this.next_merged()
                .map(|parts| <S as SpatialIdRows>::Item::join(Ok(parts))),
        )
    }
}

impl<I> Unpin for SpatialIdIter<I> where I: SpatialIdRows + Unpin {}

#[cfg(test)]
mod tests {
    use crate::collection::mem::{SpatialIdMap, SpatialIdSet};
    use crate::{AllowedIntervals, FlexId, Interval, RangeId, SingleId, SpatialId};
    use alloc::vec::Vec;

    fn hour(x: u32, t: u64) -> SingleId {
        SingleId::new(12, 0, x, 1614)
            .unwrap()
            .time_with(Interval::HOUR, t)
            .unwrap()
    }

    /// 時間で分割された要素は最後に結合して返し、全時間の要素は先にそのまま返す。
    #[test]
    fn whole_time_rows_come_first_and_split_rows_are_merged_last() {
        let mut set = SpatialIdSet::new();
        set.insert(hour(3638, 0));
        set.insert(hour(3638, 1));
        // 北半球が先に並ぶので、Z-order では南半球の全時間の要素が後ろになる
        set.insert(SingleId::new(12, -1, 3638, 1614).unwrap());

        let got: Vec<_> = set.iter().map(|id| id.to_string()).collect();
        assert_eq!(got, ["12/-1/3638/1614", "12/0/3638/1614_7200/0"]);
    }

    /// 候補集合を渡すと、その中で最も粗い（＝区間数が最小の）単位が選ばれる。
    #[test]
    fn time_relabel_picks_the_coarsest_unit() {
        let mut set = SpatialIdSet::new();
        set.insert(hour(3638, 0));
        set.insert(hour(3638, 1));

        let got: Vec<_> = set
            .iter()
            .time_relabel(AllowedIntervals::calendar())
            .collect();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].i().seconds(), got[0].t()), (3600, [0, 1]));

        // いずれの候補も区間を割り切れないときは、必ず候補に含まれる SECOND が選ばれる。
        let got: Vec<_> = set
            .iter()
            .time_relabel(&AllowedIntervals::new([Interval::DAY]))
            .collect();
        assert_eq!((got[0].i().seconds(), got[0].t()), (1, [0, 7199]));
        assert_eq!(got[0].seconds_range(), (0, 7200));
    }

    /// 値が違えば、時間が連続していても結合しない。
    #[test]
    fn rows_with_different_values_stay_apart() {
        let mut map = SpatialIdMap::new();
        map.insert(hour(3638, 0), 1u8);
        map.insert(hour(3638, 1), 2u8);

        let got: Vec<_> = map.iter().map(|(id, v)| (id.seconds_range(), *v)).collect();
        assert_eq!(got, [((0, 3600), 1), ((3600, 7200), 2)]);
    }

    /// `flex_ids` は木が保持する FlexId を結合せずに返す。
    #[test]
    fn flex_ids_are_not_merged() {
        let mut set = SpatialIdSet::new();
        set.insert(hour(3638, 0));
        assert!(set.iter().flex_ids().count() > 1);
        assert_eq!(set.iter().count(), 1);
    }

    /// `single_ids` は返す要素のうち最も高いズームレベルにそろえる。
    #[test]
    fn single_ids_align_to_the_highest_zoom() {
        let mut set = SpatialIdSet::new();
        set.insert(SingleId::new(3, 0, 0, 0).unwrap());
        set.insert(SingleId::new(4, 0, 15, 15).unwrap());

        let got: Vec<_> = set.iter().single_ids().collect();
        assert_eq!(got.len(), 8 + 1);
        assert!(got.iter().all(|id| id.z() == 4));
    }

    /// 全時間の要素だけなら FlexId と1対1に対応する。
    #[test]
    fn whole_time_rows_pass_through() {
        let set: SpatialIdSet = (0..4u32)
            .map(|x| FlexId::new(3, 0, 3, x * 2, 3, 0).unwrap())
            .collect();
        let got: Vec<RangeId> = set.iter().collect();
        assert_eq!(got.len(), 4);
        assert!(got.iter().all(|id| id.time_is_whole()));
    }

    /// `Stream` として読んでも、`Iterator` と同じ要素を同じ順に返す。
    #[test]
    fn stream_returns_the_same_rows_as_iterator() {
        use crate::query::Source;
        use futures_util::{FutureExt, TryStreamExt};

        let mut map = SpatialIdMap::new();
        map.insert(hour(3638, 0), 1u8);
        map.insert(hour(3638, 1), 1u8);
        map.insert(SingleId::new(12, -1, 3638, 1614).unwrap(), 2u8);

        let query = map.query();
        let iterated: Vec<_> = query.get(..).collect::<Result<_, _>>().unwrap();
        let streamed: Vec<_> = query
            .get(..)
            .try_collect()
            .now_or_never()
            .expect("メモリ上の入力源はすぐに読み終える")
            .unwrap();
        assert_eq!(streamed, iterated);
        assert_eq!(iterated.len(), 2);
    }
}
