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
