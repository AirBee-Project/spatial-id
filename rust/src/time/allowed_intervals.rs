use crate::Interval;
use alloc::borrow::Cow;
use alloc::vec::Vec;

/// 読み出しで `{i}` として使ってよい時間間隔の候補集合。
///
/// # 必ず含まれる2つの候補
///
/// どう構築しても [`Interval::WHOLE`] と [`Interval::SECOND`] が自動的に加わる。この2つが無いと表現できない区間が生じるためである。
///
/// ```
/// # use spatial_id::time::{AllowedIntervals, Interval};
/// // 明示していなくても WHOLE と SECOND は入っている。
/// let intervals = AllowedIntervals::new([Interval::HOUR]);
/// assert!(intervals.contains(Interval::WHOLE));
/// assert!(intervals.contains(Interval::SECOND));
/// assert!(intervals.contains(Interval::HOUR));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AllowedIntervals {
    /// 秒数の降順。重複なし。先頭から見て最初に割り切れたものが「最も粗い」。
    ///
    /// [`Vec`] ではなく [`Cow`] を使うのは、[`calendar`](Self::calendar) を `static` に定義して
    /// `&'static` の参照を返すためである。[`new`](Self::new) で生成した値は
    /// [`Cow::Owned`]、組み込みの候補集合は [`Cow::Borrowed`] になる。
    intervals: Cow<'static, [Interval]>,
}

/// [`AllowedIntervals::calendar`] の実体。
///
/// [`new`](AllowedIntervals::new) を通さないので、**降順・重複なしの不変条件は手で守ること**
/// （`calendar_is_sorted_descending_without_duplicates` が固定している）。
static CALENDAR: AllowedIntervals = AllowedIntervals {
    intervals: Cow::Borrowed(&[
        Interval::WHOLE,
        Interval::DAY,
        Interval::HOUR,
        Interval::MINUTE,
        Interval::SECOND,
    ]),
};

impl AllowedIntervals {
    /// 候補から作る。[`Interval::WHOLE`] と `Interval::SECOND` は自動的に加わる。
    ///
    /// ```
    /// # use spatial_id::time::{AllowedIntervals, Interval};
    /// // 30分・1時間で読みたい、という指定。
    /// let intervals = AllowedIntervals::new([Interval::new(1800).unwrap(), Interval::HOUR]);
    /// assert_eq!(intervals.coarsest_dividing(0, 7200), Interval::HOUR);
    /// assert_eq!(intervals.coarsest_dividing(0, 1800).seconds(), 1800);
    /// ```
    pub fn new(intervals: impl IntoIterator<Item = Interval>) -> Self {
        let mut intervals: Vec<Interval> = intervals.into_iter().collect();

        intervals.push(Interval::WHOLE);
        intervals.push(Interval::SECOND);

        // 降順に並べておけば、探索は「先頭から最初に割り切れたもの」で済む。
        intervals.sort_unstable_by_key(|u| core::cmp::Reverse(u.seconds()));
        intervals.dedup();

        AllowedIntervals {
            intervals: Cow::Owned(intervals),
        }
    }

    /// 暦の単位だけに正規化する候補集合。
    ///
    /// `{`[`WHOLE`](Interval::WHOLE)`,` [`DAY`](Interval::DAY)`,` [`HOUR`](Interval::HOUR)`,`
    /// [`MINUTE`](Interval::MINUTE)`,` [`SECOND`](Interval::SECOND)`}`。
    ///
    /// `&'static` を返すので、`time_interval` へ一時値のまま渡しても、戻り値のイテレーターを変数に束縛できる。
    ///
    /// ```
    /// # use spatial_id::time::{AllowedIntervals, Interval};
    /// let intervals = AllowedIntervals::calendar();
    /// // 2時間ぶんは「1時間 × 2区間」として表される。
    /// assert_eq!(intervals.coarsest_dividing(0, 7200), Interval::HOUR);
    /// // 暦で割り切れない区間は秒単位で表される。
    /// assert_eq!(intervals.coarsest_dividing(30, 90), Interval::SECOND);
    /// ```
    pub fn calendar() -> &'static Self {
        &CALENDAR
    }

    /// 候補に含まれるか。
    pub fn contains(&self, unit: Interval) -> bool {
        self.intervals.contains(&unit)
    }

    /// 候補を秒数の降順で列挙する。
    pub fn iter(&self) -> impl Iterator<Item = Interval> + '_ {
        self.intervals.iter().copied()
    }

    /// 絶対秒区間 `[start, end)` を表せる候補のうち、**最も粗いもの**を返す。
    ///
    /// 単位 `u` でこの区間を表せる条件は `start % u == 0 && end % u == 0` である
    /// （`t = [start/u, end/u - 1]` になる）。粗いほど区間数
    /// （`t_max - t_min + 1`）が少なくなるので、これが候補の中での区間数最小を与える。
    ///
    /// `Interval::SECOND` が必ず候補にあるため、**この関数は必ず値を返す**。
    pub fn coarsest_dividing(&self, start: u64, end: u64) -> Interval {
        for unit in self.intervals.iter().copied() {
            let seconds = unit.seconds();
            if start.is_multiple_of(seconds) && end.is_multiple_of(seconds) {
                return unit;
            }
        }

        // 降順の末尾は必ず SECOND。
        unreachable!("AllowedIntervals は必ず全区間を表せる候補を含む")
    }
}

impl Default for AllowedIntervals {
    /// [`calendar`](Self::calendar) と同じ。
    fn default() -> Self {
        CALENDAR.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_and_second_are_always_present() {
        for intervals in [
            &AllowedIntervals::new([]),
            &AllowedIntervals::new([Interval::HOUR]),
            AllowedIntervals::calendar(),
        ] {
            assert!(intervals.contains(Interval::WHOLE));
            assert!(intervals.contains(Interval::SECOND));
        }
    }

    #[test]
    fn candidates_are_sorted_descending_without_duplicates() {
        let intervals = AllowedIntervals::new([Interval::HOUR, Interval::MINUTE, Interval::HOUR]);
        let seconds: Vec<u64> = intervals.iter().map(|u| u.seconds()).collect();
        assert_eq!(seconds, [Interval::MAX_SECONDS, 3600, 60, 1]);
    }

    /// [`CALENDAR`] は `new` を通さない `static` なので、降順・重複なしの不変条件を
    /// ここで固定する。`coarsest_dividing` は「先頭から最初に割り切れたもの」を返すため、
    /// 降順で並ばなくなると最も粗い単位が選ばれなくなる。
    #[test]
    fn calendar_is_sorted_descending_without_duplicates() {
        let seconds: Vec<u64> = AllowedIntervals::calendar()
            .iter()
            .map(|u| u.seconds())
            .collect();
        assert_eq!(seconds, [Interval::MAX_SECONDS, 86_400, 3_600, 60, 1]);

        // `new` 経由で同じ候補を組んだものと一致する。
        assert_eq!(
            AllowedIntervals::calendar(),
            &AllowedIntervals::new([Interval::DAY, Interval::HOUR, Interval::MINUTE])
        );
    }

    /// 全時間は `WHOLE` で1区間に収まる。
    ///
    /// 暦の単位はどれも `2^35` を割り切らないので、`WHOLE` を必須にしていないと
    /// 時間なしの ID が `_1/0:34359738367`（343億区間）になってしまう。
    #[test]
    fn whole_time_stays_a_single_interval() {
        let intervals = AllowedIntervals::calendar();
        assert_eq!(
            intervals.coarsest_dividing(0, Interval::MAX_SECONDS),
            Interval::WHOLE
        );

        // 前提の確認: 暦の単位では 2^35 を割り切れない。
        for u in [86_400u64, 3_600, 60] {
            assert_ne!(
                Interval::MAX_SECONDS % u,
                0,
                "2^35 が {u} で割り切れてしまう"
            );
        }
    }

    #[test]
    fn picks_the_coarsest_candidate() {
        let intervals = AllowedIntervals::calendar();
        // ちょうど1日
        assert_eq!(intervals.coarsest_dividing(86_400, 172_800), Interval::DAY);
        // 2時間ぶん（`gcd` なら 7200 秒だが、候補にないので 1 時間 × 2 区間）
        assert_eq!(intervals.coarsest_dividing(0, 7_200), Interval::HOUR);
        // 30分ぶん
        assert_eq!(intervals.coarsest_dividing(0, 1_800), Interval::MINUTE);
        // 暦で表せない端数は秒単位が選ばれる
        assert_eq!(intervals.coarsest_dividing(30, 90), Interval::SECOND);
    }

    /// 候補を足せば、その単位が選ばれる。
    #[test]
    fn custom_candidates_are_honoured() {
        let half_hour = Interval::new(1_800).unwrap();
        let intervals = AllowedIntervals::new([half_hour]);
        assert_eq!(intervals.coarsest_dividing(1_800, 3_600), half_hour);
        // 候補に無い 3600 は選ばれず、1800 × 2 区間になる。
        assert_eq!(intervals.coarsest_dividing(0, 3_600), half_hour);
    }
}

/// 各コレクションから候補集合つきで読み出せることの疎通確認。
///
/// 単位の選択ロジックそのものは上の `tests` が押さえているので、ここでは
/// 「`SpatialIdSet` / `SpatialIdMap` から同じ形で使えること」と
/// 読み出しで渡した候補集合のとおりに `{i}` が選ばれることを固定する。
#[cfg(test)]
mod collection_api {
    use crate::{AllowedIntervals, Interval, SingleId, SpatialId, SpatialIdMap, SpatialIdSet};
    use alloc::string::{String, ToString};
    use alloc::vec::Vec;

    /// 同じFlexIdの隣り合う2時間ぶん。値は同じなので結合される。
    fn two_hours() -> [SingleId; 2] {
        let base = SingleId::new(12, 0, 3638, 1614).unwrap();
        [
            base.time_with(Interval::HOUR, 0).unwrap(),
            base.time_with(Interval::HOUR, 1).unwrap(),
        ]
    }

    fn set_of(ids: impl IntoIterator<Item = SingleId>) -> SpatialIdSet {
        let mut set = SpatialIdSet::new();
        for id in ids {
            set.insert(id);
        }
        set
    }

    fn labels(set: &SpatialIdSet, allowed: &AllowedIntervals) -> Vec<String> {
        set.iter()
            .time_interval(allowed)
            .map(|r| r.to_string())
            .collect()
    }

    #[test]
    fn set_reads_back_with_the_given_units() {
        let set = set_of(two_hours());

        assert_eq!(
            labels(&set, AllowedIntervals::calendar()),
            ["12/0/3638/1614_3600/0:1"]
        );
        let two_hour = AllowedIntervals::new([Interval::new(7200).unwrap()]);
        assert_eq!(labels(&set, &two_hour), ["12/0/3638/1614_7200/0"]);
        // 候補が WHOLE と SECOND だけなら秒で表す。
        assert_eq!(
            labels(&set, &AllowedIntervals::new([])),
            ["12/0/3638/1614_1/0:7199"]
        );
    }

    /// `AllowedIntervals::calendar()` は `&'static` なので、一時値のまま渡しても戻り値のイテレーターを束縛できる。
    #[test]
    fn calendar_can_be_passed_inline_and_the_iterator_outlives_it() {
        let set = set_of(two_hours());

        let iter = set.iter().time_interval(AllowedIntervals::calendar());
        let got: Vec<_> = iter.map(|r| r.to_string()).collect();
        assert_eq!(got, ["12/0/3638/1614_3600/0:1"]);

        let intervals = AllowedIntervals::new([Interval::MINUTE]);
        let iter = set.iter().time_interval(&intervals);
        assert_eq!(iter.count(), 1);
    }

    /// 先頭を読むだけなら、後ろの要素を読まずに返る。
    #[test]
    fn time_interval_is_lazy() {
        let set = set_of((0..32u32).map(|x| SingleId::new(20, 0, x * 2, 0).unwrap()));
        assert_eq!(set.count(), 32);

        let mut iter = set.iter().time_interval(AllowedIntervals::calendar());
        assert!(iter.next().is_some());
        assert_eq!(iter.size_hint(), (0, None), "先に全件を積んでいる");
    }

    #[test]
    fn table_reads_back_with_calendar_units() {
        let mut table: SpatialIdMap<u32> = SpatialIdMap::new();
        for id in two_hours() {
            table.insert(id, 7);
        }

        let got: Vec<_> = table
            .iter()
            .time_interval(AllowedIntervals::calendar())
            .map(|(r, v)| (r.to_string(), *v))
            .collect();
        assert_eq!(got, [("12/0/3638/1614_3600/0:1".into(), 7u32)]);
    }

    /// `single_ids` は選んだ単位の区間ごとに展開する。
    #[test]
    fn single_ids_honours_the_unit() {
        let set = set_of(two_hours());

        let two_hour = AllowedIntervals::new([Interval::new(7200).unwrap()]);
        assert_eq!(set.iter().time_interval(&two_hour).single_ids().count(), 1);

        let calendar: Vec<_> = set
            .iter()
            .time_interval(AllowedIntervals::calendar())
            .single_ids()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(calendar, ["12/0/3638/1614_3600/0", "12/0/3638/1614_3600/1"]);
    }

    /// `single_ids_at_zoom` は空間を細かいズームへ展開し、それより細かい要素に来たら Err を返して終わる。
    #[test]
    fn single_ids_at_zoom_expands_or_rejects() {
        let set = set_of(two_hours());

        let got: Vec<_> = set
            .iter()
            .time_interval(AllowedIntervals::calendar())
            .single_ids_at_zoom(13)
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(got.len(), 8 * 2);
        assert!(got.iter().all(|s: &SingleId| s.z() == 13));

        let mut mixed = SpatialIdSet::new();
        mixed.insert(SingleId::new(11, 0, 0, 0).unwrap());
        mixed.insert(SingleId::new(12, 0, 3638, 1614).unwrap());
        mixed.insert(SingleId::new(11, 0, 2047, 2047).unwrap());
        let got: Vec<_> = mixed.iter().single_ids_at_zoom(11).collect();
        assert_eq!(got.len(), 2);
        assert!(got[0].is_ok());
        assert!(got[1].is_err());

        let empty = SpatialIdSet::new();
        let mut out_of_range = empty.iter().single_ids_at_zoom(99);
        assert!(out_of_range.next().unwrap().is_err());
        assert!(out_of_range.next().is_none());
    }

    /// 時間を持たない ID は、候補集合を渡しても全時間のまま。
    ///
    /// 暦の単位はどれも `2^35` を割り切らないので、`WHOLE` が候補に無いと
    /// `_1/0:34359738367`（343億区間）になってしまう。
    #[test]
    fn whole_time_ids_are_untouched() {
        let set = set_of([SingleId::new(12, 0, 3638, 1614).unwrap()]);

        for allowed in [&AllowedIntervals::new([]), AllowedIntervals::calendar()] {
            let got = set.iter().time_interval(allowed).next().unwrap();
            assert_eq!(got.i(), Interval::WHOLE);
            assert_eq!(got.t(), [0, 0]);
            assert_eq!(got.to_string(), "12/0/3638/1614");
        }
    }

    /// 仕様書の例（1800秒）は、1800 を候補に入れればそのまま復元され、暦に正規化すると分（60秒）単位になる。
    #[test]
    fn spec_example_under_each_policy() {
        let original = SingleId::new(12, 0, 3638, 1614)
            .unwrap()
            .time_with(1800, 809712)
            .unwrap();
        let set = set_of([original]);

        let half_hour = AllowedIntervals::new([Interval::new(1800).unwrap()]);
        assert_eq!(labels(&set, &half_hour), ["12/0/3638/1614_1800/809712"]);
        // 1800 は暦の候補に無いので、割り切れる最も粗い候補＝分になる。
        let calendar = set
            .iter()
            .time_interval(AllowedIntervals::calendar())
            .next()
            .unwrap();
        assert_eq!(calendar.i(), Interval::MINUTE);
        assert_eq!(calendar.t(), [24_291_360, 24_291_389]);
        // 秒区間は変わらない。
        assert_eq!(calendar.seconds_range(), original.seconds_range());
    }
}
