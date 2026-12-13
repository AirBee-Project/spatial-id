use crate::{Error, FlexId, RangeId, SingleId, SpatialIdError, time::span::TimeSegments};

/// [`SingleId`] を FlexTree のノードアドレス（[`FlexId`]）へ展開するイテレータ。
///
/// 空間部分は常に単一なので、`TimeSegment` ごとに「同じ空間部の `FlexId`＋その `TimeSegment`」を
/// 返すだけで済む。**ヒープ確保をしない**（`Box<dyn Iterator>` も中間 [`Vec`](alloc::vec::Vec) も使わない）
/// のが要点で、挿入はこの経路を1件につき1回通るため固定コストがそのまま処理時間に影響する。
///
/// 時間を使わない場合（および時間がちょうど1つの `TimeSegment` に収まる場合）は要素が1つだけになり、
/// 時間軸の無かった頃の [`core::iter::once`] と同じコストになる。
pub struct SingleIdFlexIds {
    /// 空間部分（3軸とも [`SingleId`] のズーム）。時間だけを差し替えて使い回す。
    base: FlexId,
    time_segments: TimeSegments,
}

impl Iterator for SingleIdFlexIds {
    type Item = FlexId;

    fn next(&mut self) -> Option<FlexId> {
        let time_segment = self.time_segments.next()?;
        Some(unsafe {
            self.base
                .time_with_segment_unchecked(time_segment.zoom().get(), time_segment.index())
        })
    }
}

/// [`SingleId`] を FlexTree のノードアドレス（[`FlexId`]）へ展開する。
///
/// 空間部分は常に単一だが、時間部分は仕様通り任意の秒数の間隔を取れるため、2の冪乗の秒数を持つ
/// `TimeSegment` へ分解すると複数個になりうる（例: 30分間隔なら最大10個）。そのため戻り値はイテレータで、
/// 全要素を合わせて元の [`SingleId`] の時空間領域をちょうど覆う。
impl SingleId {
    pub fn flex_ids(self) -> SingleIdFlexIds {
        SingleIdFlexIds {
            // `SingleId` は3軸とも同じズームで、各インデックスは構築時に検証済み。
            base: unsafe {
                FlexId::new_unchecked(self.z(), self.f(), self.z(), self.x(), self.z(), self.y())
            },
            time_segments: self.time_segments(),
        }
    }
}

impl SingleId {
    pub fn single_ids(self) -> impl Iterator<Item = SingleId> {
        core::iter::once(self)
    }
}

impl TryFrom<RangeId> for SingleId {
    type Error = Error;

    fn try_from(range: RangeId) -> Result<Self, Self::Error> {
        Self::try_from(&range)
    }
}

impl TryFrom<&RangeId> for SingleId {
    type Error = Error;

    fn try_from(range: &RangeId) -> Result<Self, Self::Error> {
        let [f0, f1] = range.f();
        let [x0, x1] = range.x();
        let [y0, y1] = range.y();
        let [t0, t1] = range.t();
        if f0 == f1 && x0 == x1 && y0 == y1 && t0 == t1 {
            let base = SingleId::new(range.z(), f0, x0, y0)?;
            Ok(base.time_with_unchecked(range.i(), t0))
        } else {
            Err(SpatialIdError::NotSingle { target: "SingleId" }.into())
        }
    }
}

impl TryFrom<FlexId> for SingleId {
    type Error = Error;

    fn try_from(flex: FlexId) -> Result<Self, Self::Error> {
        Self::try_from(&flex)
    }
}

impl TryFrom<&FlexId> for SingleId {
    type Error = Error;

    fn try_from(flex: &FlexId) -> Result<Self, Self::Error> {
        if flex.f_zoomlevel() == flex.x_zoomlevel() && flex.f_zoomlevel() == flex.y_zoomlevel() {
            Self::try_from(RangeId::from(flex))
        } else {
            Err(SpatialIdError::NotSingle { target: "SingleId" }.into())
        }
    }
}
