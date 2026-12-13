use crate::{AllowedIntervals, FlexId, Interval, RangeId, SpatialId, SpatialIdSet};
use alloc::collections::VecDeque;
use alloc::vec::Vec;

/// 時間方向に隣り合う同じ値の要素を、問い合わせながら最長まで結合する。
///
/// 入力の要素ごとに、その空間の直前の1秒を引き、値が違う（値がない場合を含む）部分だけを連続の先頭とする。
/// 先頭の部分は直後の1秒を引きながら延ばし、値が続かなくなった部分から返す。
/// ある点の連続の先頭を含む要素は入力にちょうど1つなので、どの点も1回だけ返る。
/// 判定には値しか使わないので、問い合わせで返る要素の形は入力の要素と違っていてよい。
///
/// 読み出しを呼び出し側に任せるので、同期でも非同期でも同じ手順で進められる。
/// [`step`](Self::step) の指示に従い、[`Step::Lookup`] なら引いた結果を [`answer`](Self::answer) に、
/// [`Step::Pull`] なら次の入力を [`push`](Self::push) に渡す。
pub(crate) struct Coalescer<'a, W, E> {
    allowed: &'a AllowedIntervals,
    runs: Vec<Run<W>>,
    // 失敗はそれまでに確定した要素のあとに並べ、確定した要素を失敗より先に返す
    ready: VecDeque<Result<(RangeId, W), E>>,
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

/// 結合している途中の連続。`region` は時間を持たない空間の領域で、`[start, end)` はそこで `value` が続いている時間。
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
            runs: Vec::new(),
            ready: VecDeque::new(),
            done: false,
        }
    }

    pub(crate) fn step(&mut self) -> Step<W, E> {
        loop {
            if let Some(item) = self.ready.pop_front() {
                return Step::Yield(Some(item));
            }
            if self.done {
                return Step::Yield(None);
            }
            let Some(run) = self.runs.last() else {
                return Step::Pull;
            };
            if run.unchecked || run.end != Interval::MAX_SECONDS {
                return Step::Lookup(run.probe());
            }
            // 全時間の終わりまで続いたので、これ以上延ばせない
            let run = self.runs.pop().expect("直前に見た連続がある");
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
        self.runs.push(Run {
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
        let run = self.runs.pop().expect("Lookup を返した連続がある");
        let probe = run.probe();

        let mut differs = SpatialIdSet::new();
        differs.insert(run.region);
        let mut same = Vec::new();
        for (id, value) in found {
            if value != run.value {
                continue;
            }
            let Some(piece) = id.intersection(&probe) else {
                continue;
            };
            let piece = piece.time_cleared();
            differs.remove(piece);
            same.push((piece, id.seconds_range().1));
        }

        if run.unchecked {
            // 直前も同じ値の部分は、前の要素から続く連続の途中なので、その連続の先頭の要素が返す
            for region in differs.iter().flex_ids() {
                self.runs.push(Run {
                    region,
                    unchecked: false,
                    value: run.value.clone(),
                    ..run
                });
            }
        } else if differs.is_empty() {
            let end = same
                .iter()
                .map(|&(_, end)| end)
                .min()
                .expect("領域全体を覆う要素がある");
            self.runs.push(Run { end, ..run });
        } else {
            for region in differs.iter().flex_ids() {
                self.emit(region, run.start, run.end, run.value.clone());
            }
            for (region, end) in same {
                self.runs.push(Run {
                    region,
                    end,
                    value: run.value.clone(),
                    ..run
                });
            }
        }
    }

    fn fail(&mut self, e: E) {
        self.runs.clear();
        self.ready.push_back(Err(e));
        self.done = true;
    }

    fn emit(&mut self, region: FlexId, start: u64, end: u64, value: W) {
        let unit = self.allowed.coarsest_dividing(start, end);
        let seconds = unit.seconds();
        let range = RangeId::from(region)
            .time_with(unit, [start / seconds, end / seconds - 1])
            .expect("選んだ単位は区間を割り切る");
        self.ready.push_back(Ok((range, value)));
    }

    /// `input` の要素を、`lookup` で問い合わせながら時間方向に結合した列にする。
    ///
    /// `lookup` は、渡した領域と重なる要素を返す。返す要素は `input` と同じ値を持っていれば、形は問わない。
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
}
