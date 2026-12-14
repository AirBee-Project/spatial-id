use super::Remap;
use crate::collection::DiskValue;
use crate::query::{Query, QueryValue, ReadAsync, ReadSync, SafeValue, Template};
use alloc::vec::Vec;
use core::hash::Hash;

impl<V: SafeValue + Eq + Hash + 'static> Query<V, ReadSync> {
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
    ) -> Query<W, ReadSync> {
        self.wrap_unary(Remap::new(table.into_iter().collect(), default))
    }
}

impl<V: SafeValue + Eq + Hash + 'static> Query<V, ReadAsync> {
    /// 対応表 `table` に従って値を変換する。`table` にない値は `default` に変換する。
    ///
    /// 仕様は [`Query::<V, ReadSync>::remap_or`] と同じ。
    pub fn remap_or<W: SafeValue + 'static>(
        self,
        table: impl IntoIterator<Item = (V, W)>,
        default: W,
    ) -> Query<W, ReadAsync> {
        self.wrap_unary(Remap::new(table.into_iter().collect(), default))
    }
}

impl<V: DiskValue + SafeValue + Eq + Hash + 'static> Query<V, Template> {
    /// 対応表 `table` に従って値を変換する。`table` にない値は `default` に変換する。
    ///
    /// [`Template`] のクエリでは対応表と出力型を記録し、そのまま JSON 化できる。
    pub fn remap_or<W: DiskValue + SafeValue + 'static>(
        self,
        table: impl IntoIterator<Item = (V, W)>,
        default: W,
    ) -> Query<W, Template> {
        let entries: Vec<(V, W)> = table.into_iter().collect();
        let plan_table = entries
            .iter()
            .map(|(k, v)| Ok((QueryValue::from_disk(k)?, QueryValue::from_disk(v)?)))
            .collect::<Result<Vec<_>, crate::Error>>();
        let plan_default = QueryValue::from_disk(&default);
        match (plan_table, plan_default) {
            (Ok(table), Ok(default_val)) => self.wrap_unary(Remap::with_plan(
                entries.into_iter().collect(),
                default,
                W::value_type(),
                table,
                default_val,
            )),
            (Err(e), _) | (_, Err(e)) => Query::error(e),
        }
    }
}
