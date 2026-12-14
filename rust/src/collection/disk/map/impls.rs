use super::SpatialIdMap;
use super::iter::Iter;
use crate::collection::format::{DiskValue, Leaves};
use crate::query::{QueryIter, QueryStream, ReadSync, SafeValue, Source, SyncSource};
use crate::{Error, RangeId};
use alloc::boxed::Box;

impl<V: DiskValue + SafeValue + 'static> Source for SpatialIdMap<V> {
    type Value = V;
    type Mode = ReadSync;

    /// [`read`](SyncSource::read) と同じ要素を、ページを非同期に読みながら 1 件ずつ返す。読む間、呼び出したスレッドを止めない。
    fn read_async<'a>(&'a self, targets: &'a [RangeId]) -> QueryStream<'a, V> {
        Box::pin(self.stream_leaves(targets))
    }
}

impl<V: DiskValue + SafeValue + 'static> SyncSource for SpatialIdMap<V> {
    fn read<'a>(&'a self, targets: &[RangeId]) -> Result<QueryIter<'a, V>, Error> {
        Ok(QueryIter::new(Iter::new(
            self,
            Leaves::overlap_targets(targets),
        )))
    }
}
