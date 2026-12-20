use super::SpatialIdMap;
use super::iter::Iter;
use crate::collection::format::{DiskValue, Leaves};
use crate::query::{
    QueryIter, QueryStream, ReadSync, SafeValue, Source, SourceSealed, SyncSource, SyncSourceSealed,
};
use crate::{Error, RangeId};
use alloc::boxed::Box;

impl<V: DiskValue + SafeValue + 'static> SourceSealed<V> for SpatialIdMap<V> {
    fn read_async<'a>(&'a self, targets: &'a [RangeId]) -> QueryStream<'a, V> {
        Box::pin(self.stream_leaves(targets))
    }
}

impl<V: DiskValue + SafeValue + 'static> Source for SpatialIdMap<V> {
    type Value = V;
    type Mode = ReadSync;
}

impl<V: DiskValue + SafeValue + 'static> SyncSourceSealed<V> for SpatialIdMap<V> {
    fn read<'a>(&'a self, targets: &[RangeId]) -> Result<QueryIter<'a, V>, Error> {
        Ok(QueryIter::new(Iter::new(
            self,
            Leaves::overlap_targets(targets),
        )))
    }
}

impl<V: DiskValue + SafeValue + 'static> SyncSource for SpatialIdMap<V> {}
