use crate::{AllowedIntervals, FlexId, Interval, RangeId, SpatialId};
use alloc::vec::Vec;
use futures_util::{Stream, StreamExt, stream};

/// 空間の形と値が同じで時間方向に隣り合う要素を、問い合わせながら最長まで結合する。
///
/// 入力の要素ごとに、その空間の直前の1秒を引き、同じ形で同じ値の要素がなければ連続の先頭とする。
/// 先頭の要素は直後の1秒を引きながら延ばし、同じ形で同じ値の要素が続かなくなったら返す。
/// 要素を空間で切り分けないので、返す要素の空間は入力の要素の空間のままになる。
/// 判定は両側とも「同じ形で同じ値の要素が隣にあるか」なので、どの要素もちょうど1つの連続に入る。
///
/// 読み出しを呼び出し側に任せるので、同期でも非同期でも同じ手順で進められる。
/// [`step`](Self::step) の指示に従い、[`Step::Lookup`] なら引いた結果を [`answer`](Self::answer) に、
/// [`Step::Pull`] なら次の入力を [`push`](Self::push) に渡す。
pub(crate) struct Coalescer<'a, W, E> {
    allowed: &'a AllowedIntervals,
    run: Option<Run<W>>,
    ready: Option<Result<(RangeId, W), E>>,
    done: bool,
}

/// [`Coalescer::step`] が呼び出し側に求めること。
pub(crate) enum Step<W, E> {
    /// この要素を返す。[`None`] なら列の終わり
    Yield(Option<Result<(RangeId, W), E>>),
    /// この領域と重なる要素を引いて [`Coalescer::answer`] に渡す
    Lookup(FlexId),
    /// 次の入力を [`Coalescer::push`] に渡す
    Pull,
}

/// 結合している途中の連続。`region` は入力の要素の時間を除いた空間で、`[start, end)` はそこで `value` が続いている時間。
struct Run<W> {
    region: FlexId,
    start: u64,
    end: u64,
    value: W,
    /// 直前の1秒をまだ引いておらず、連続の先頭かどうか分かっていない
    unchecked: bool,
}

impl<W> Run<W> {
    fn probe(&self) -> FlexId {
        let second = if self.unchecked {
            self.start - 1
        } else {
            self.end
        };
        self.region
            .time_with_segment(Interval::MAX_POW, second)
            .expect("引く秒は全時間の中にある")
    }
}

impl<'a, W: PartialEq + Clone, E> Coalescer<'a, W, E> {
    pub(crate) fn new(allowed: &'a AllowedIntervals) -> Self {
        Self {
            allowed,
            run: None,
            ready: None,
            done: false,
        }
    }

    pub(crate) fn step(&mut self) -> Step<W, E> {
        loop {
            if let Some(item) = self.ready.take() {
                return Step::Yield(Some(item));
            }
            if self.done {
                return Step::Yield(None);
            }
            let Some(run) = &self.run else {
                return Step::Pull;
            };
            if run.unchecked || run.end != Interval::MAX_SECONDS {
                return Step::Lookup(run.probe());
            }
            // 全時間の終わりまで続いたので、これ以上延ばせない
            let run = self.run.take().expect("直前に見た連続がある");
            self.emit(run.region, run.start, run.end, run.value);
        }
    }

    pub(crate) fn push(&mut self, next: Option<Result<(FlexId, W), E>>) {
        let (id, value) = match next {
            Some(Ok(entry)) => entry,
            Some(Err(e)) => return self.fail(e),
            None => {
                self.done = true;
                return;
            }
        };
        let (start, end) = id.seconds_range();
        self.run = Some(Run {
            region: id.time_cleared(),
            start,
            end,
            value,
            // 全時間の始まりより前には何もないので、引くまでもなく先頭
            unchecked: start != 0,
        });
    }

    pub(crate) fn answer(&mut self, found: Result<impl IntoIterator<Item = (FlexId, W)>, E>) {
        let found = match found {
            Ok(found) => found,
            Err(e) => return self.fail(e),
        };
        let mut run = self.run.take().expect("Lookup を返した連続がある");
        let neighbor = found
            .into_iter()
            .find(|(id, value)| *value == run.value && id.time_cleared() == run.region);
        match (run.unchecked, neighbor) {
            // 直前に同じ形で同じ値の要素があれば、その要素から続く連続の途中なので、連続の先頭の要素が返す
            (true, Some(_)) => {}
            (true, None) => {
                run.unchecked = false;
                self.run = Some(run);
            }
            (false, Some((id, _))) => {
                run.end = id.seconds_range().1;
                self.run = Some(run);
            }
            (false, None) => self.emit(run.region, run.start, run.end, run.value),
        }
    }

    fn fail(&mut self, e: E) {
        self.run = None;
        self.ready = Some(Err(e));
        self.done = true;
    }

    fn emit(&mut self, region: FlexId, start: u64, end: u64, value: W) {
        let unit = self.allowed.coarsest_dividing(start, end);
        let seconds = unit.seconds();
        let range = RangeId::from(region)
            .time_with(unit, [start / seconds, end / seconds - 1])
            .expect("選んだ単位は区間を割り切る");
        self.ready = Some(Ok((range, value)));
    }

    /// `input` の要素を、`lookup` で問い合わせながら時間方向に結合した列にする。
    ///
    /// `lookup` は、渡した領域と重なる要素を、`input` と同じ形と値で返す。
    pub(crate) fn coalesce(
        mut input: impl Iterator<Item = Result<(FlexId, W), E>>,
        mut lookup: impl FnMut(FlexId) -> Result<Vec<(FlexId, W)>, E>,
        allowed: &'a AllowedIntervals,
    ) -> impl Iterator<Item = Result<(RangeId, W), E>> {
        let mut coalescer = Self::new(allowed);
        core::iter::from_fn(move || {
            loop {
                match coalescer.step() {
                    Step::Yield(item) => return item,
                    Step::Lookup(probe) => coalescer.answer(lookup(probe)),
                    Step::Pull => coalescer.push(input.next()),
                }
            }
        })
    }

    /// `input` の要素を、非同期の `lookup` で問い合わせながら時間方向に結合したストリームにする。
    ///
    /// `lookup` は、渡した領域と重なる要素を、`input` と同じ形と値で返す。
    #[cfg_attr(not(any(feature = "disk", feature = "http")), allow(dead_code))]
    pub(crate) fn coalesce_stream<St, Fut, Iter, F>(
        input: St,
        lookup: F,
        allowed: &'a AllowedIntervals,
    ) -> impl Stream<Item = Result<(RangeId, W), E>> + use<'a, W, E, St, Fut, Iter, F>
    where
        St: Stream<Item = Result<(FlexId, W), E>> + Unpin,
        F: FnMut(FlexId) -> Fut,
        Fut: Future<Output = Result<Iter, E>>,
        Iter: IntoIterator<Item = (FlexId, W)>,
    {
        stream::unfold(
            (input, lookup, Self::new(allowed)),
            move |(mut input, mut lookup, mut coalescer)| async move {
                loop {
                    match coalescer.step() {
                        Step::Yield(item) => return Some((item?, (input, lookup, coalescer))),
                        Step::Lookup(probe) => coalescer.answer(lookup(probe).await),
                        Step::Pull => coalescer.push(input.next().await),
                    }
                }
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::{AllowedIntervals, FlexId, RangeId, SpatialId, SpatialIdMap, SpatialIdSet};
    use alloc::string::{String, ToString};
    use alloc::vec;
    use alloc::vec::Vec;
    use core::fmt::Debug;
    use proptest::prelude::*;

    /// 2の冪乗の境界（2^20 秒）をまたぐ時間の窓。木は時間をこの境界で分けて持つ。
    const BASE: u64 = (1 << 20) - 40;
    const SPAN: u64 = 96;
    /// 作る要素の空間のズームレベルの上限。
    const Z: u8 = 2;

    /// 確定した要素は次の入力を読む前に返し、失敗のあとは何も返さない。
    #[test]
    fn yields_settled_before_reading_and_stops_after_err() {
        let mut set = SpatialIdSet::new();
        set.insert(crate::SingleId::new(3, 0, 0, 0).unwrap());
        let whole_time = set.iter().flex_ids().next().unwrap();

        let pulled = core::cell::Cell::new(0);
        let input = [Ok((whole_time, 1u8)), Err("read"), Ok((whole_time, 2))]
            .into_iter()
            .inspect(|_| pulled.set(pulled.get() + 1));
        let mut out =
            super::Coalescer::coalesce(input, |_| Ok(Vec::new()), AllowedIntervals::calendar());

        assert!(matches!(out.next(), Some(Ok((_, 1)))));
        assert_eq!(pulled.get(), 1);
        assert_eq!(out.next(), Some(Err("read")));
        assert_eq!(out.next(), None);
        assert_eq!(pulled.get(), 2);
    }

    /// 入力の要素を、空間の形と値ごとに時間順に並べ、隣り合うものをつないだ `(空間, 値, 開始秒, 終了秒)`。
    fn expected<V: Ord + Clone>(
        input: impl IntoIterator<Item = (FlexId, V)>,
    ) -> Vec<(String, V, u64, u64)> {
        let mut pieces: Vec<(String, V, u64, u64)> = input
            .into_iter()
            .map(|(id, value)| {
                let (start, end) = id.seconds_range();
                (
                    RangeId::from(id.time_cleared()).to_string(),
                    value,
                    start,
                    end,
                )
            })
            .collect();
        pieces.sort();
        let mut out: Vec<(String, V, u64, u64)> = Vec::new();
        for piece in pieces {
            match out.last_mut() {
                Some(last) if last.0 == piece.0 && last.1 == piece.1 && last.3 == piece.2 => {
                    last.3 = piece.3;
                }
                _ => out.push(piece),
            }
        }
        out
    }

    /// `output` が、入力の要素を形と値ごとにつないだものとちょうど同じで、`{i}` が区間を割り切る最も粗い候補であることを確かめる。
    fn check<V: Ord + Clone + Debug>(
        output: Vec<(RangeId, V)>,
        input: impl IntoIterator<Item = (FlexId, V)>,
        allowed: &AllowedIntervals,
    ) -> Result<(), TestCaseError> {
        let mut got = Vec::new();
        for (range, value) in output {
            let (start, end) = range.seconds_range();
            prop_assert_eq!(range.i(), allowed.coarsest_dividing(start, end));
            got.push((range.time_cleared().to_string(), value, start, end));
        }
        got.sort();
        prop_assert_eq!(got, expected(input));
        Ok(())
    }

    fn arb_entry() -> impl Strategy<Value = (RangeId, u8)> {
        (
            1u8..=Z,
            prop::sample::select(vec![1u64, 2, 3, 4, 6, 8, 12, 16]),
            0..SPAN,
            1u64..=4,
            0u8..3,
            any::<[u32; 6]>(),
        )
            .prop_filter_map(
                "時間の窓に収まらない",
                |(z, i, offset, n, value, r)| {
                    let size = 1u32 << z;
                    let pick = |a: u32, b: u32| {
                        let (a, b) = (a % size, b % size);
                        [a.min(b), a.max(b)]
                    };
                    let [f0, f1] = pick(r[0], r[1]);
                    let t0 = (BASE + offset).div_ceil(i);
                    let t1 = t0 + n - 1;
                    if (t1 + 1) * i > BASE + SPAN {
                        return None;
                    }
                    let id = RangeId::new(
                        z,
                        [f0 as i32, f1 as i32],
                        pick(r[2], r[3]),
                        pick(r[4], r[5]),
                    )
                    .ok()?
                    .time_with(i, [t0, t1])
                    .ok()?;
                    Some((id, value))
                },
            )
    }

    fn arb_allowed() -> impl Strategy<Value = AllowedIntervals> {
        prop::sample::subsequence(vec![2u64, 4, 6, 8, 12, 16, 60], 0..4).prop_map(|seconds| {
            AllowedIntervals::new(
                seconds
                    .into_iter()
                    .map(|s| crate::Interval::new(s).unwrap()),
            )
        })
    }

    fn map_of(entries: &[(RangeId, u8)]) -> SpatialIdMap<u8> {
        let mut map = SpatialIdMap::new();
        for &(id, value) in entries {
            map.insert(id, value);
        }
        map
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(128))]

        #[test]
        fn map_time_interval_joins_same_shapes(
            entries in prop::collection::vec(arb_entry(), 0..8),
            allowed in arb_allowed(),
        ) {
            let map = map_of(&entries);
            let output = map.iter().time_interval(&allowed).map(|(r, v)| (r, *v)).collect();
            check(output, map.iter().flex_ids().map(|(id, v)| (id, *v)), &allowed)?;
        }

        #[test]
        fn set_time_interval_joins_same_shapes(
            entries in prop::collection::vec(arb_entry(), 0..8),
            allowed in arb_allowed(),
        ) {
            let mut set = SpatialIdSet::new();
            for &(id, _) in &entries {
                set.insert(id);
            }
            let output = set.iter().time_interval(&allowed).map(|r| (r, ())).collect();
            check(output, set.iter().flex_ids().map(|id| (id, ())), &allowed)?;
        }
    }
}
