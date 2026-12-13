use crate::time::span::TimeSpan;
use crate::{FlexId, RangeId, SpatialId};
use alloc::vec::{self, Vec};

/// 時間で分割された [`FlexId`] を、同じ空間・同じ値で時間が連続するものごとに1つの [`RangeId`] へ結合する列。
///
/// 結合した区間は、それを表せる最も粗い単位（`gcd(開始秒, 幅)`）の1区間になる。
#[derive(Clone, Debug)]
pub(crate) struct TimeReconstructor<V> {
    rows: vec::IntoIter<(FlexId, V)>,
    pending: Option<(u128, FlexId, u64, u64, V)>,
}

impl<V: PartialEq> TimeReconstructor<V> {
    pub(crate) fn new(mut rows: Vec<(FlexId, V)>) -> Self {
        // WHY: FlexId の Z-order 列では、空間で先に分割された領域の `TimeSegment` が交互に現れて連続しない。
        // 連続した時間ブロックへ結合するには、(空間, 開始秒) の順に並べ直す必要がある。
        rows.sort_by_cached_key(|(id, _)| (Self::spatial_key(id), id.seconds_range().0));
        Self {
            rows: rows.into_iter(),
            pending: None,
        }
    }

    /// 空間成分のみを `u128` へパックし、高速な一致判定を行う。
    #[inline(always)]
    fn spatial_key(id: &FlexId) -> u128 {
        // WHY: 各インデックスは 32 ビットを使い切るので、ズームレベルと重ならないよう 40 ビットずつ割り当てる。
        // F は i32 のまま広げると符号拡張で上位の桁を潰すので、u32 を経由する
        ((id.f_zoomlevel() as u128) << 112)
            | ((id.f_index() as u32 as u128) << 80)
            | ((id.x_zoomlevel() as u128) << 72)
            | ((id.x_index() as u128) << 40)
            | ((id.y_zoomlevel() as u128) << 32)
            | (id.y_index() as u128)
    }

    /// 結合し終えた1件を [`RangeId`] に組み立てる。
    fn finish(key: &FlexId, start: u64, end: u64, value: V) -> (RangeId, V) {
        let range = TimeSpan::new(start, end)
            .expect("結合した秒区間は空でない")
            .apply_to(RangeId::from(key))
            .expect("結合した秒区間は元のTimeSegmentの和なので常に有効");
        (range, value)
    }
}

impl<V: PartialEq> Iterator for TimeReconstructor<V> {
    type Item = (RangeId, V);

    fn next(&mut self) -> Option<Self::Item> {
        let (key, first_flex, start, mut end, value) = match self.pending.take() {
            Some(p) => p,
            None => {
                let (id, v) = self.rows.next()?;
                let (s, e) = id.seconds_range();
                (Self::spatial_key(&id), id, s, e, v)
            }
        };

        for (next_id, next_value) in self.rows.by_ref() {
            let next_key = Self::spatial_key(&next_id);
            let (next_start, next_end) = next_id.seconds_range();

            if next_key == key && next_value == value && next_start == end {
                end = next_end;
                continue;
            }

            self.pending = Some((next_key, next_id, next_start, next_end, next_value));
            return Some(Self::finish(&first_flex, start, end, value));
        }

        Some(Self::finish(&first_flex, start, end, value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Interval, SingleId, SpatialId};

    fn reconstruct_vec<V: PartialEq>(
        items: impl IntoIterator<Item = (FlexId, V)>,
    ) -> Vec<(RangeId, V)> {
        TimeReconstructor::new(items.into_iter().collect()).collect()
    }

    /// 仕様書 2.5.3 の例（`1800/809712`）が、分解 → 結合を経て元の表記へ戻る。
    #[test]
    fn round_trips_the_spec_example() {
        let original = SingleId::new(12, 0, 3638, 1614)
            .unwrap()
            .time_with(1800, 809712)
            .unwrap();

        let entries: Vec<_> = original.flex_ids().map(|id| (id, 1u8)).collect();
        assert!(
            entries.len() > 1,
            "1800秒は複数のTimeSegmentへ分解されるはず"
        );

        let merged = reconstruct_vec(entries);
        assert_eq!(merged.len(), 1, "結合されて1件になるはず");
        assert_eq!(merged[0].0.to_string(), "12/0/3638/1614_1800/809712");
    }

    /// 値が違う要素は結合しない。
    #[test]
    fn does_not_merge_across_different_values() {
        let base = SingleId::new(12, 0, 3638, 1614).unwrap();
        let a = base.time_with(Interval::HOUR, 0).unwrap();
        let b = base.time_with(Interval::HOUR, 1).unwrap();

        let mut entries: Vec<(FlexId, u8)> = Vec::new();
        entries.extend(a.flex_ids().map(|id| (id, 1u8)));
        entries.extend(b.flex_ids().map(|id| (id, 2u8)));

        let merged = reconstruct_vec(entries);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].0.seconds_range(), (0, 3600));
        assert_eq!(merged[1].0.seconds_range(), (3600, 7200));
    }

    /// 同じ値なら、隣接する2つの `TimeSegment` は1つに融合する。
    #[test]
    fn merges_adjacent_segments_with_the_same_value() {
        let base = SingleId::new(12, 0, 3638, 1614).unwrap();
        let a = base.time_with(Interval::HOUR, 0).unwrap();
        let b = base.time_with(Interval::HOUR, 1).unwrap();

        let mut entries: Vec<(FlexId, u8)> = Vec::new();
        entries.extend(a.flex_ids().map(|id| (id, 7u8)));
        entries.extend(b.flex_ids().map(|id| (id, 7u8)));

        let merged = reconstruct_vec(entries);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].0.seconds_range(), (0, 7200));
        // gcd(0, 7200) = 7200 なので「2時間」という単位で1区間になる。
        assert_eq!((merged[0].0.i().seconds(), merged[0].0.t()), (7200, [0, 0]));
    }

    /// 空間部分が違えば、時間が連続していても結合しない。
    #[test]
    fn does_not_merge_across_different_spatial_ids() {
        let a = SingleId::new(12, 0, 3638, 1614)
            .unwrap()
            .time_with(Interval::HOUR, 0)
            .unwrap();
        let b = SingleId::new(12, 0, 3639, 1614)
            .unwrap()
            .time_with(Interval::HOUR, 1)
            .unwrap();

        let mut entries: Vec<(FlexId, u8)> = Vec::new();
        entries.extend(a.flex_ids().map(|id| (id, 7u8)));
        entries.extend(b.flex_ids().map(|id| (id, 7u8)));

        assert_eq!(reconstruct_vec(entries).len(), 2);
    }

    /// 時間を使っていない場合は入力と1対1で対応する（全時間の要素はそのまま）。
    #[test]
    fn passes_through_when_no_temporal_information() {
        let entries: Vec<(FlexId, u8)> = (0..4u32)
            .map(|x| (FlexId::new(3, 0, 3, x, 3, 0).unwrap(), 1u8))
            .collect();

        let merged = reconstruct_vec(entries);
        assert_eq!(merged.len(), 4);
        assert!(merged.iter().all(|(id, _)| id.time_is_whole()));
    }

    /// F が負でも、F のズームレベルが違う空間は結合しない。
    #[test]
    fn does_not_merge_across_f_zoomlevels_with_negative_f() {
        let a = FlexId::new(2, -1, 2, 2, 2, 0)
            .unwrap()
            .time_with_segment(1, 0)
            .unwrap();
        let b = FlexId::new(1, -1, 2, 2, 2, 0)
            .unwrap()
            .time_with_segment(1, 1)
            .unwrap();

        assert_eq!(reconstruct_vec([(a, 3), (b, 3)]).len(), 2);
    }
}
