use super::core::FlexTreeCore;
use crate::query::SafeValue;
use crate::query::{
    QueryIter, QueryStream, ReadSync, Source, SourceSealed, SyncSource, SyncSourceSealed,
};
use crate::{Error, FlexId, RangeId, SpatialIdMap};
use alloc::boxed::Box;
use futures_util::stream;

impl<V: SafeValue + 'static> SourceSealed<V> for SpatialIdMap<V> {
    fn read_async<'a>(&'a self, targets: &'a [RangeId]) -> QueryStream<'a, V> {
        Box::pin(stream::iter(read(&self.inner, targets)))
    }
}

impl<V> Source for SpatialIdMap<V>
where
    V: SafeValue + 'static,
{
    type Value = V;
    type Mode = ReadSync;
}

impl<V: SafeValue + 'static> SyncSourceSealed<V> for SpatialIdMap<V> {
    fn read<'a>(&'a self, targets: &[RangeId]) -> Result<QueryIter<'a, V>, Error> {
        Ok(read(&self.inner, targets))
    }
}

impl<V> SyncSource for SpatialIdMap<V> where V: SafeValue + 'static {}

fn read<'a, V: SafeValue + 'static>(
    tree: &'a FlexTreeCore<V>,
    targets: &[RangeId],
) -> QueryIter<'a, V> {
    let item = |(id, value): (FlexId, &V)| Ok((id, value.clone()));
    // 全体が対象なら、Node ごとの交差判定を省いて全件を辿る
    if targets.contains(&RangeId::WHOLE) {
        QueryIter::new(tree.iter().map(item))
    } else {
        QueryIter::new(tree.get_overlapping(targets.iter().copied()).map(item))
    }
}
