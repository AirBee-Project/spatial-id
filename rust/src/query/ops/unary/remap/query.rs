use super::Remap;
use crate::query::{Query, ReadMode, SafeValue};
use core::hash::Hash;

impl<V: SafeValue + Eq + Hash + 'static, M: ReadMode> Query<V, M> {
    /// 対応表 `table` に従って値を変換する。`table` にない値は `default` に変換する。
    ///
    /// 変換後の型 `W` は元の型 `V` と異なっていてもよい。
    /// `table` に同じキーが複数あるときは、後の値が使われる。
    ///
    /// ```
    /// # use spatial_id::SingleId;
    /// # use spatial_id::collection::mem::SpatialIdMap;
    /// # use spatial_id::query::Source;
    /// let mut map = SpatialIdMap::new();
    /// map.insert(SingleId::new(20, 0, 0, 0)?, "road");
    /// map.insert(SingleId::new(20, 0, 1, 0)?, "building");
    /// map.insert(SingleId::new(20, 0, 2, 0)?, "other");
    ///
    /// let risk = map
    ///     .query()
    ///     .remap_or([("road", 10u32), ("building", 30)], 0)
    ///     .get(..)
    ///     .collect::<Result<SpatialIdMap<_>, _>>()?;
    ///
    /// assert_eq!(risk.get(SingleId::new(20, 0, 0, 0)?).next().unwrap().1, &10);
    /// assert_eq!(risk.get(SingleId::new(20, 0, 1, 0)?).next().unwrap().1, &30);
    /// assert_eq!(risk.get(SingleId::new(20, 0, 2, 0)?).next().unwrap().1, &0);
    /// # Ok::<(), spatial_id::Error>(())
    /// ```
    pub fn remap_or<W: SafeValue + 'static>(
        self,
        table: impl IntoIterator<Item = (V, W)>,
        default: W,
    ) -> Query<W, M> {
        self.wrap_unary(Remap::new(table.into_iter().collect(), default))
    }
}
