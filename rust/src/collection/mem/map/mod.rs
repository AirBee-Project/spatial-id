use super::core::{FlexTreeCore, IntoIter, Iter};
use crate::collection::SpatialIdIter;
use alloc::collections::BTreeSet;
#[cfg(feature = "unstable")]
use core::hash::Hash;
use core::ops::RangeBounds;
pub(crate) mod json;
#[cfg(feature = "rayon")]
pub(crate) mod par;
#[cfg(test)]
mod test;

use crate::{AllowedIntervals, FlexId, IntoSpatialIds, RangeId, SingleId, SpatialId, ZoomLevel};

/// 空間IDごとに値を持つマップ。
///
/// ```
/// use spatial_id::collection::mem::SpatialIdMap;
/// use spatial_id::SingleId;
///
/// let mut table = SpatialIdMap::new();
/// table.insert(SingleId::new(20, 0, 0, 0).unwrap(), 3.5_f64);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpatialIdMap<V> {
    pub(in crate::collection::mem) inner: FlexTreeCore<V>,
}

impl<V> Default for SpatialIdMap<V> {
    fn default() -> Self {
        Self {
            inner: FlexTreeCore::default(),
        }
    }
}

impl<V: PartialEq + Clone> SpatialIdMap<V> {
    /// 空の [SpatialIdMap] を作成する。
    pub fn new() -> Self {
        Self::default()
    }
}

impl<V> SpatialIdMap<V>
where
    V: PartialEq + Clone,
{
    /// 空間に値を挿入する。既に値がある場所は上書きされる。
    ///
    /// `targets` には [`IntoSpatialIds`] を実装した単一・複数の空間IDや、全空間を表す `..` を渡せる。
    ///
    /// # 動作例
    ///
    /// 複数の空間IDへまとめて挿入する:
    /// ```
    /// use spatial_id::collection::mem::SpatialIdMap;
    /// use spatial_id::SingleId;
    ///
    /// let a = SingleId::new(20, 0, 0, 0).unwrap();
    /// let b = SingleId::new(20, 0, 2, 0).unwrap();
    /// let mut table = SpatialIdMap::new();
    /// table.insert([a, b], 1_u32);
    /// assert_eq!(table.get(&[a, b]).count(), 2);
    /// ```
    pub fn insert(&mut self, targets: impl IntoSpatialIds, value: V) {
        self.inner.insert(targets.into_flex_ids(), value);
    }

    /// まだ値のない場所にだけ挿入する（Upsert）。既に値がある場所はそのまま保つ。
    ///
    /// `targets` には [`IntoSpatialIds`] を実装した単一・複数の空間IDや、全空間を表す `..` を渡せる。
    pub fn upsert(&mut self, targets: impl IntoSpatialIds, value: V) {
        self.insert_with(targets, value, |existing, _| existing.clone());
    }

    /// `targets` の領域に `value` を挿入する。既に値がある場所は `resolve(既存の値, value)` にする。
    ///
    /// `targets` には [`IntoSpatialIds`] を実装した単一・複数の空間IDや、全空間を表す `..` を渡せる。
    /// `targets` 同士が重なっていても、同じ場所へ `resolve` が二重に適用されることはない。
    pub fn insert_with(
        &mut self,
        targets: impl IntoSpatialIds,
        value: V,
        resolve: impl Fn(&V, &V) -> V,
    ) {
        self.inner
            .insert_with(targets.into_disjoint_flex_ids(), value, resolve);
    }

    /// [`insert_with`](Self::insert_with) と同じだが、[`FlexId`] の列を渡せる。列の各領域へ同じ `value` を、複製せずに書き込む。
    pub fn insert_with_flex_ids(
        &mut self,
        target: impl IntoIterator<Item = FlexId>,
        value: V,
        resolve: impl Fn(&V, &V) -> V,
    ) {
        self.inner.insert_with(target, value, resolve);
    }

    /// `other` を重ねる。両方に値がある場所は `resolve(self の値, other の値)` にする。
    pub fn merge_with(&mut self, other: &Self, resolve: impl Fn(&V, &V) -> V) {
        self.inner.merge_with(&other.inner, resolve);
    }

    /// 指定した空間と重なる領域を、指定した空間との共通部分に切り取って値への参照とともに返す。
    ///
    /// `targets` には [`IntoSpatialIds`] を実装した単一・複数の空間IDや、全空間を表す `..` を渡せる。
    /// `targets` 同士が重なっていても、同じ領域を重複して返すことはない。
    pub fn get(
        &self,
        targets: impl IntoSpatialIds,
    ) -> SpatialIdIter<impl Iterator<Item = (FlexId, &V)> + '_> {
        SpatialIdIter::new(self.inner.get(targets.into_disjoint_flex_ids()))
    }

    /// 指定した空間（`targets`）をツリーからくり抜き、削除された領域とその値を返す。
    ///
    /// `targets` には [`IntoSpatialIds`] を実装した単一・複数の空間IDや、全空間を表す `..` を渡せる。
    /// 削除は呼び出した時点で済んでおり、返すイテレーターはテーブルを借用しない。
    pub fn remove(&mut self, targets: impl IntoSpatialIds) -> SpatialIdIter<IntoIter<V>> {
        SpatialIdIter::new(self.inner.remove(targets.into_flex_ids()).into_iter())
    }

    /// [`get`](Self::get) と異なり切り取りを行わず、`targets` と重なった
    /// 空間IDと値をそのまま返す。
    ///
    /// `targets` には [`IntoSpatialIds`] を実装した単一・複数の空間IDや、全空間を表す `..` を渡せる。
    pub fn get_overlapping(
        &self,
        targets: impl IntoSpatialIds,
    ) -> SpatialIdIter<impl Iterator<Item = (FlexId, &V)> + '_> {
        SpatialIdIter::new(self.inner.get_overlapping(targets.into_range_ids()))
    }

    /// [`remove`](Self::remove) と異なり切り取りを行わず、`targets` と重なった
    /// 空間IDと値をそのまま取り除いて返す。
    ///
    /// `targets` には [`IntoSpatialIds`] を実装した単一・複数の空間IDや、全空間を表す `..` を渡せる。
    /// 削除は呼び出した時点で済んでおり、返すイテレーターはテーブルを借用しない。
    pub fn remove_overlapping(
        &mut self,
        targets: impl IntoSpatialIds,
    ) -> SpatialIdIter<IntoIter<V>> {
        SpatialIdIter::new(
            self.inner
                .remove_overlapping(targets.into_flex_ids())
                .into_iter(),
        )
    }

    /// 指定した空間IDと面で接している空間IDと値への参照を重複なく返す。入力された空間ID自身と重なる要素は除外する。
    pub fn spatial_face_neighbors<T: SpatialId>(
        &self,
        target: T,
    ) -> SpatialIdIter<impl Iterator<Item = (FlexId, &V)> + '_> {
        SpatialIdIter::new(self.inner.spatial_face_neighbors(target))
    }

    /// 保持している [FlexId] の総数を返す。
    pub fn count(&self) -> usize {
        self.inner.count()
    }

    /// 保持しているすべての [FlexId] のうち、最大のズームレベル値を返す。空なら [`None`]。
    ///
    /// キャッシュを持たず、すべての [FlexId] を走査する（O(n)）。
    pub fn max_zoomlevel(&self) -> Option<ZoomLevel> {
        self.inner.max_zoomlevel()
    }

    /// 時間方向に隣接する同値の [`FlexId`] を結合した [`RangeId`] と値を返す。**ズームレベルは変えない**。
    ///
    /// `allowed_intervals` が [`None`] なら、各区間はそれを表せる最も粗い単位（`gcd(開始秒, 幅)`）の1区間になる。
    /// [`AllowedIntervals`] を渡すと、その候補のうち区間を割り切る最も粗い単位で表す。
    pub fn reconstructed_time_ranges<'a>(
        &'a self,
        allowed_intervals: Option<&'a AllowedIntervals>,
    ) -> impl Iterator<Item = (RangeId, &'a V)> + 'a {
        self.inner.reconstructed_time_ranges(allowed_intervals)
    }

    /// [`reconstructed_time_ranges`](Self::reconstructed_time_ranges) を、テーブル全体の最大ズームレベルに揃えた [`SingleId`] へ展開する。
    pub fn flat_single_ids<'a>(
        &'a self,
        allowed_intervals: Option<&'a AllowedIntervals>,
    ) -> impl Iterator<Item = (SingleId, &'a V)> + 'a {
        self.inner.flat_single_ids(allowed_intervals)
    }

    /// テーブルが空かどうかを判定する。
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// テーブルのすべての値を削除する。
    pub fn clear(&mut self) {
        self.inner.clear();
    }

    /// テーブルに保持されているすべての空間と値への参照のペアを返す。
    ///
    /// 返したイテレーターの `time_interval` で、時間方向に隣り合う同じ値を結合した列に切り替えられる。
    pub fn iter(&self) -> SpatialIdIter<Iter<'_, V>, &Self> {
        SpatialIdIter::with_source(self.inner.iter(), self)
    }
}

impl<'a, I, V> SpatialIdIter<I, &'a SpatialIdMap<V>>
where
    I: Iterator<Item = (FlexId, &'a V)>,
    V: PartialEq,
{
    /// 空間の形と値が同じで時間方向に隣り合う要素を最長まで結合し、`allowed` のうち区間を割り切る最も粗い単位で表した
    /// [`RangeId`] と値への参照を返す。**ズームレベルは変えない**。
    ///
    /// 木は時間を2の冪乗の秒数の `TimeSegment` に分けて持つので、`1800` 秒のような単位で入れた ID も、
    /// こちらなら元の表記で取り出せる。全件を集めずに、読んだ分だけ結合を進める。
    ///
    /// ```
    /// # use spatial_id::collection::mem::SpatialIdMap;
    /// # use spatial_id::{SingleId, time::{AllowedIntervals, Interval}};
    /// let base = SingleId::new(12, 0, 3638, 1614).unwrap();
    /// let mut map = SpatialIdMap::new();
    /// map.insert(base.time_with(Interval::HOUR, 0).unwrap(), 7);
    /// map.insert(base.time_with(Interval::HOUR, 1).unwrap(), 7);
    ///
    /// let (id, value) = map.iter().time_interval(AllowedIntervals::calendar()).next().unwrap();
    /// assert_eq!((id.to_string(), *value), ("12/0/3638/1614_3600/0:1".to_string(), 7));
    /// ```
    pub fn time_interval(
        self,
        allowed: &AllowedIntervals,
    ) -> SpatialIdIter<impl Iterator<Item = (RangeId, &'a V)>> {
        let (iter, map) = self.into_parts();
        SpatialIdIter::new(map.inner.time_interval(iter, allowed))
    }
}

impl<V: Ord + Clone> SpatialIdMap<V> {
    /// テーブル全体に存在する値の範囲 `(最小, 最大)`。空なら [`None`]。
    pub fn value_range(&self) -> Option<(&V, &V)> {
        self.inner.value_range()
    }

    /// 値が `range` に含まれる領域だけを残したテーブルを作る。
    pub fn filter_range<R: RangeBounds<V>>(&self, range: R) -> Self {
        Self {
            inner: self.inner.filter_range(range),
        }
    }

    /// 値が `values` に含まれる領域だけを残したテーブルを作る。
    pub fn filter_values(&self, values: &BTreeSet<V>) -> Self {
        Self {
            inner: self.inner.filter_values(values),
        }
    }
}

#[cfg(feature = "unstable")]
impl<V: Eq + Hash + Clone> SpatialIdMap<V> {
    /// 同じ形状と値を持つ領域群でメモリ上の実体を共有し、メモリ使用量を削減する。
    ///
    /// 保持している空間IDと値の対応は変わらない。既にクローン等で他のインスタンスと共有されている領域があっても、
    /// 他のインスタンスには影響しない。圧縮後に変更すると、共有している領域はその時点で複製される。
    ///
    /// [`Eq`] で等しい値は同一とみなし、いずれか1つのインスタンスを共有する。
    /// 一部のフィールドだけを比較する [`Eq`] 実装では、どのインスタンスが残るかは規定しない。
    ///
    /// ユニークな内部構成要素数を n として O(n) 時間で動作し、実行中のみ O(n) の作業メモリを使用する。
    pub fn compact(&mut self) {
        self.inner.compact();
    }
}

impl<'a, V> IntoIterator for &'a SpatialIdMap<V> {
    type Item = (RangeId, &'a V);
    type IntoIter = SpatialIdIter<Iter<'a, V>, &'a SpatialIdMap<V>>;

    fn into_iter(self) -> Self::IntoIter {
        SpatialIdIter::with_source(self.inner.iter(), self)
    }
}

impl<V: Clone> IntoIterator for SpatialIdMap<V> {
    type Item = (RangeId, V);
    type IntoIter = SpatialIdIter<IntoIter<V>>;

    fn into_iter(self) -> Self::IntoIter {
        SpatialIdIter::new(self.inner.into_iter())
    }
}

/// `(SpatialId, V)` 列から作る。[`SingleId`] / [`RangeId`] / [`FlexId`] のいずれも渡せる。
impl<S: SpatialId, V: PartialEq + Clone> FromIterator<(S, V)> for SpatialIdMap<V> {
    fn from_iter<T: IntoIterator<Item = (S, V)>>(iter: T) -> Self {
        Self {
            inner: iter
                .into_iter()
                .flat_map(|(id, value)| id.flex_ids().map(move |flex_id| (flex_id, value.clone())))
                .collect(),
        }
    }
}

impl<S: SpatialId, V: PartialEq + Clone> Extend<(S, V)> for SpatialIdMap<V> {
    fn extend<T: IntoIterator<Item = (S, V)>>(&mut self, iter: T) {
        self.inner
            .extend(iter.into_iter().flat_map(|(id, value)| {
                id.flex_ids().map(move |flex_id| (flex_id, value.clone()))
            }));
    }
}
