use super::core::{FlexTreeCore, IntoIter};
use crate::collection::SpatialIdIter;
use crate::{FlexId, RangeId, SpatialId, ZoomLevel};
use core::iter::{FusedIterator, Map};
pub(crate) mod convert;
pub(crate) mod impls;
pub(crate) mod json;
pub(crate) mod ops;
#[cfg(test)]
mod tests;

/// 空間IDの集合を表す型。
///
/// [`SpatialIdSet`] は、保持する値が空間IDそのものだけであるため、「どの空間が存在するか」を表すための型として機能する。
///
/// - ある場所に対する空間IDを「存在しない」もしくは「一意に定まる」状態を維持する
/// - 集合同士の演算や、集合に対する単項演算を提供する
///
/// # 使い分け
/// - 空間ごとに値を持たせたい場合は [`SpatialIdMap`](crate::SpatialIdMap) を使用する。
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct SpatialIdSet {
    pub(in crate::collection::mem) inner: FlexTreeCore<()>,
}

impl SpatialIdSet {
    /// 新しい集合を作成する。
    ///
    /// # Examples
    ///
    /// ```
    /// use spatial_id::collection::mem::SpatialIdSet;
    ///
    /// let set = SpatialIdSet::new();
    /// assert!(set.is_empty());
    /// ```
    pub fn new() -> Self {
        SpatialIdSet::default()
    }

    /// 集合に対して空間IDを挿入する。[SpatialId] Traitが実装されていれば挿入ができる。
    /// 挿入した際に重なりがある空間IDが既に存在する場合は自動的に重なりを解消する。
    ///
    /// # Examples
    ///
    /// ```
    /// use spatial_id::collection::mem::SpatialIdSet;
    /// use spatial_id::{FlexId, RangeId, SingleId};
    ///
    /// let mut set = SpatialIdSet::new();
    ///
    /// // SingleId の挿入
    /// let single = SingleId::new(23, 0, 7451089, 3303245).unwrap();
    /// set.insert(single);
    ///
    /// // RangeId の挿入
    /// let range = RangeId::new(23, [0, 0], [7451089, 7451089], [3303245, 3303245]).unwrap();
    /// set.insert(range);
    ///
    /// // FlexId の挿入
    /// let flex = FlexId::new(23, 0, 24, 7451089, 23, 3303245).unwrap();
    /// set.insert(flex);
    /// ```
    pub fn insert<S: SpatialId>(&mut self, target: S) {
        self.inner.insert(target.flex_ids(), ());
    }

    /// 集合から指定した空間IDと重なる空間IDを切り出して返す。
    pub fn get<'a, S: SpatialId + 'a>(
        &'a self,
        target: S,
    ) -> SpatialIdIter<impl Iterator<Item = FlexId> + 'a> {
        SpatialIdIter::new(
            self.inner
                .get(target.flex_ids())
                .map(|(flex_id, _)| flex_id),
        )
    }

    /// 集合から指定した空間IDと重なる空間IDを切り出して削除する。削除した部分の空間IDを返す。
    ///
    /// 削除は呼び出した時点で済んでおり、返すイテレーターは集合を借用しない。
    pub fn remove<S: SpatialId>(
        &mut self,
        target: S,
    ) -> SpatialIdIter<impl ExactSizeIterator<Item = FlexId> + FusedIterator + use<S>> {
        SpatialIdIter::new(
            self.inner
                .remove(target.flex_ids())
                .into_iter()
                .map(|(flex_id, ())| flex_id),
        )
    }

    /// 指定した空間IDと接触していたすべての空間IDを返す。
    /// [`get`](Self::get) と異なり切り取りを行わず、target と重なった空間IDをそのまま返す。
    pub fn get_overlapping<S: SpatialId>(
        &self,
        target: S,
    ) -> SpatialIdIter<impl Iterator<Item = FlexId> + '_> {
        SpatialIdIter::new(
            self.inner
                .get_overlapping([target])
                .map(|(flex_id, _)| flex_id),
        )
    }

    /// 指定した空間IDと接触していたすべての空間IDを削除する。削除した空間IDを返す。
    /// [`remove`](Self::remove) と異なり切り取りを行わず、target と重なった空間IDをそのまま返す。
    ///
    /// 削除は呼び出した時点で済んでおり、返すイテレーターは集合を借用しない。
    pub fn remove_overlapping<S: SpatialId>(
        &mut self,
        target: S,
    ) -> SpatialIdIter<impl ExactSizeIterator<Item = FlexId> + FusedIterator + use<S>> {
        SpatialIdIter::new(
            self.inner
                .remove_overlapping(target.flex_ids())
                .into_iter()
                .map(|(flex_id, ())| flex_id),
        )
    }

    /// 指定した空間IDと面で接している空間IDを重複なく返す。入力された空間ID自身と重なる空間IDは除外する。
    pub fn spatial_face_neighbors<S: SpatialId>(
        &self,
        target: S,
    ) -> SpatialIdIter<impl Iterator<Item = FlexId> + '_> {
        SpatialIdIter::new(
            self.inner
                .spatial_face_neighbors(target)
                .map(|(flex_id, _)| flex_id),
        )
    }

    /// 集合の内部にある[FlexId]の個数を返す。
    pub fn count(&self) -> usize {
        self.inner.count()
    }

    /// 集合の内部にある全ての[FlexId]のうち、最大のズームレベル値を返す。
    /// 内部に空間IDが存在しない場合は [`None`] を返す。
    ///
    /// キャッシュを持たず、全ての[FlexId]を走査する（O(n)）。
    pub fn max_zoomlevel(&self) -> Option<ZoomLevel> {
        self.inner.max_zoomlevel()
    }

    /// [SpatialIdSet] 内部の空間IDをすべて削除する。
    pub fn clear(&mut self) {
        self.inner.clear();
    }

    /// [SpatialIdSet] 内部が空かどうかを判定する。
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    #[cfg(feature = "unstable")]
    /// 同じ形状を持つ領域群でメモリ上の実体を共有し、メモリ使用量を削減する。
    ///
    /// 保持している空間IDの集合は変わらない。既にクローン等で他のインスタンスと共有されている領域があっても、
    /// 他のインスタンスには影響しない。圧縮後に変更すると、共有している領域はその時点で複製される。
    ///
    /// ユニークな内部構成要素数を n として O(n) 時間で動作し、実行中のみ O(n) の作業メモリを使用する。
    pub fn compact(&mut self) {
        self.inner.compact();
    }

    /// 集合が保持するすべての空間IDを返す。
    pub fn iter(
        &self,
    ) -> SpatialIdIter<impl ExactSizeIterator<Item = FlexId> + FusedIterator + Clone + '_> {
        SpatialIdIter::new(self.inner.iter().map(|(flex_id, _)| flex_id))
    }
}

impl IntoIterator for SpatialIdSet {
    type Item = RangeId;
    type IntoIter = SpatialIdIter<Map<IntoIter<()>, fn((FlexId, ())) -> FlexId>>;

    fn into_iter(self) -> Self::IntoIter {
        SpatialIdIter::new(self.inner.into_iter().map(|(flex_id, ())| flex_id))
    }
}
