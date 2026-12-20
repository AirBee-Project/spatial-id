//! Max / Min の falloff をラスター（値をセルの配列で持つタイル）の上で軸ごとの帯行列として求める経路。
//!
//! 木の経路は入力の要素ごとに `2r+1` 個の移した FlexId を木へ挿入する。
//! この経路は空間をセル（各次元で入力の最も細かいズームの幅）に区切り、タイルの配列へ値を写す。
//! 出力のセルごとに、届く `2r+1` 個の入力 `v` から `v * num` の最大（最小）を選び、`den` で 1 回だけ割る。
//! 最後にタイルをカノニカル列の順に並べて FlexId へ戻し、木を下から一括で組む。
//!
//! 結果は木の経路と一致する。一致させられない入力では [`try_run`] が入力をそのまま返し、木の経路で求める。

mod grid;
mod leaves;
mod pass;
#[cfg(test)]
mod test;

use super::{FalloffAxis, FalloffPattern};
use crate::id::helpers::Side;
use crate::query::SafeValue;
use crate::query::merge_policy::{Max, Min};
use crate::{FlexId, SpatialIdMap, ZoomLevel};
use alloc::vec::Vec;
use core::any::{Any, TypeId};
use grid::{Cell, Geo, Grid};
use pass::{Kernel, MaxReducer, MinReducer, Reducer};

/// 1 つのタイルの集まりが持てるセル数の上限。超える計算は木の経路で求める。
pub(crate) const MAX_CELLS: usize = 1 << 27;

/// [`try_run`] の結果。求めた段までの結果とその段の数か、1 段も求められなかったときの入力。
pub(crate) type Outcome<V> = Result<(SpatialIdMap<V>, usize), Vec<(FlexId, V)>>;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Step {
    pub(crate) axis: FalloffAxis,
    pub(crate) z: u8,
    pub(crate) radius: u32,
    pub(crate) direction: Option<Side>,
    pub(crate) pattern: FalloffPattern,
}

/// 値の型 `V` と集約規則 `P` をラスターの経路で扱えるか。
pub(crate) fn supports<V: 'static, P: 'static>() -> bool {
    Reduce::of::<P>().is_some() && is_int::<V>()
}

/// `items` に `steps` を先頭から順に掛ける。
///
/// 先頭の `n` 個（`n >= 1`）を求められたら `Ok((結果, n))` を返し、残りは呼び出し側が木の経路で続ける。
/// 1 個も求められなければ `items` をそのまま `Err` で返す。次のどれかに当たると、その段から先は求めない。
/// - 集約規則が Max / Min 以外か、値が整数型でない。
/// - 時間を区切った要素がある。
/// - 値が `i64` に収まらないか、途中の積 `|v| * den` が `i64` に収まらないか、`den` が `i32` に収まらない。
/// - 軸の端（F の上下端、Y の南北端、X の経度 ±180 度）へ届く。木の経路は端をまたいで移した要素の寄与をまとめて捨てるので、セルごとに求めると一致しない。
/// - タイルの集まりのセル数が `cap` を超える。
pub(crate) fn try_run<V: SafeValue + 'static, P: 'static>(
    steps: &[Step],
    items: Vec<(FlexId, V)>,
    cap: usize,
) -> Outcome<V> {
    let Some(reduce) = Reduce::of::<P>() else {
        return Err(items);
    };
    if !is_int::<V>() || steps.iter().all(|s| s.radius == 0) {
        return Err(items);
    }
    if items.is_empty() {
        return Ok((SpatialIdMap::new(), steps.len()));
    }
    let Some(scan) = Scan::of(&items) else {
        return Err(items);
    };
    let den = steps
        .iter()
        .filter(|s| s.radius != 0)
        .map(|s| ratio(s.pattern, s.radius, 0).1)
        .max()
        .unwrap_or(1);
    // 減衰した値は元の値より絶対値が大きくならないので、どの段でも途中の積はこの範囲に収まる。
    // 割合の分子と分母は i32 で持つ（分母が i32 を超えるのは、半径が 46340 を超える 2 次の減衰だけ）
    if den > i64::from(i32::MAX) || u128::from(scan.max_abs) * den as u128 >= i64::MAX as u128 {
        return Err(items);
    }
    match (reduce, scan.fits_i32) {
        (Reduce::Max, true) => run::<i32, MaxReducer, V>(steps, items, scan.zz, cap),
        (Reduce::Max, false) => run::<i64, MaxReducer, V>(steps, items, scan.zz, cap),
        (Reduce::Min, true) => run::<i32, MinReducer, V>(steps, items, scan.zz, cap),
        (Reduce::Min, false) => run::<i64, MinReducer, V>(steps, items, scan.zz, cap),
    }
}

/// 入力を 1 度読んで確かめた性質。
struct Scan {
    /// 各次元（F, X, Y）の最も細かいズーム。
    zz: [u8; 3],
    max_abs: u64,
    /// どの値も `i32::MIN` より大きく `i32` に収まる。
    fits_i32: bool,
}

impl Scan {
    fn of<V: 'static>(items: &[(FlexId, V)]) -> Option<Self> {
        let mut scan = Self {
            zz: [0; 3],
            max_abs: 0,
            fits_i32: true,
        };
        for (id, value) in items {
            if id.t_zoomlevel() != 0 {
                return None;
            }
            let v = to_i64(value)?;
            scan.max_abs = scan.max_abs.max(v.unsigned_abs());
            scan.fits_i32 &= v > i64::from(i32::MIN) && v <= i64::from(i32::MAX);
            let zoom = [id.f_zoomlevel(), id.x_zoomlevel(), id.y_zoomlevel()];
            for (z, zoom) in scan.zz.iter_mut().zip(zoom) {
                *z = (*z).max(zoom);
            }
        }
        Some(scan)
    }
}

fn run<C: Cell, R: Reducer, V: SafeValue + 'static>(
    steps: &[Step],
    items: Vec<(FlexId, V)>,
    zz: [u8; 3],
    cap: usize,
) -> Outcome<V> {
    let mut geo = Geo::new(zz);
    let Some(mut grid) = grid::rasterize::<C, V>(&items, geo, cap) else {
        return Err(items);
    };
    // 1 段も求められなければ入力を返すので、最初の段を求めるまで持っておく
    let mut items = Some(items);
    let mut done = 0;
    for step in steps {
        if step.radius != 0 {
            match apply::<C, R>(&grid, geo, step, cap) {
                Some((next, next_geo)) => {
                    grid = next;
                    geo = next_geo;
                    items = None;
                }
                None => break,
            }
        }
        done += 1;
    }
    match items {
        Some(items) => Err(items),
        None => Ok((leaves::to_map::<C, V>(grid, geo), done)),
    }
}

/// `grid` に 1 段の falloff を掛ける。求められなければ `None` を返す。
fn apply<C: Cell, R: Reducer>(
    grid: &Grid<C>,
    geo: Geo,
    step: &Step,
    cap: usize,
) -> Option<(Grid<C>, Geo)> {
    let axis = match step.axis {
        FalloffAxis::F => 0,
        FalloffAxis::X => 1,
        FalloffAxis::Y => 2,
    };
    let r = i64::from(step.radius);
    let (dmin, dmax) = match step.direction {
        Some(Side::Upper) => (0, r),
        Some(Side::Lower) => (-r, 0),
        None => (-r, r),
    };
    if !stays_inside(grid, geo, axis, step.z, dmin, dmax) {
        return None;
    }

    let upsampled = if geo.zz[axis] < step.z {
        let mut zz = geo.zz;
        zz[axis] = step.z;
        let to = Geo::new(zz);
        Some((grid::upsample(grid, geo, to, cap)?, to))
    } else {
        None
    };
    let (source, geo) = match &upsampled {
        Some((grid, geo)) => (grid, *geo),
        None => (grid, geo),
    };

    let num: Vec<i32> = (dmin..=dmax)
        .map(|d| ratio(step.pattern, step.radius, d.unsigned_abs() as u32).0 as i32)
        .collect();
    let kernel = Kernel {
        axis,
        step: 1 << (geo.zz[axis] - step.z),
        dmin,
        dmax,
        num: &num,
        den: ratio(step.pattern, step.radius, 0).1,
    };
    let out = pass::pass::<C, R>(source, geo, &kernel, cap)?;
    Some((out, geo))
}

/// 移した先がどれも軸の範囲に収まるか。タイルの範囲で調べるので、実際には収まる場合も収まらないと見なすことがある。
fn stays_inside<C>(grid: &Grid<C>, geo: Geo, axis: usize, z: u8, dmin: i64, dmax: i64) -> bool {
    let Some((lo, hi)) =
        grid.keys()
            .map(|key| key[axis])
            .fold(None, |acc: Option<(i64, i64)>, t| match acc {
                None => Some((t, t)),
                Some((lo, hi)) => Some((lo.min(t), hi.max(t))),
            })
    else {
        return true;
    };
    // セルの幅とズーム z の 1 インデックス値の幅のうち細かい方（ズーム zt）を単位に、タイルの範囲と移す幅を測る
    let zt = geo.zz[axis].max(z);
    let width = geo.extent(axis) << (zt - geo.zz[axis]);
    let step = 1i64 << (zt - z);
    let first = lo * width + dmin * step;
    let last = (hi + 1) * width - 1 + dmax * step;
    let zoom = ZoomLevel::new(zt).expect("ズームは入力の FlexId か falloff のズーム");
    let (min, max) = match axis {
        0 => (i64::from(zoom.f_min()), i64::from(zoom.f_max())),
        _ => (0, i64::from(zoom.xy_max())),
    };
    min <= first && last <= max
}

// 値の型と集約規則を、ラスターの経路が使う `i64` の演算へ対応づける。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reduce {
    Max,
    Min,
}

impl Reduce {
    /// 集約規則 `P` がラスターの経路で扱えるなら、その種類を返す。
    fn of<P: 'static>() -> Option<Self> {
        let p = TypeId::of::<P>();
        if p == TypeId::of::<Max>() {
            Some(Self::Max)
        } else if p == TypeId::of::<Min>() {
            Some(Self::Min)
        } else {
            None
        }
    }
}

fn is_int<V: 'static>() -> bool {
    let v = TypeId::of::<V>();
    macro_rules! any_of {
        ($($t:ty),*) => { false $(|| v == TypeId::of::<$t>())* };
    }
    any_of!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize)
}

/// 値を `i64` にする。`V` が整数型でないか、値が `i64` に収まらなければ `None` を返す。
fn to_i64<V: 'static>(value: &V) -> Option<i64> {
    let any = value as &dyn Any;
    macro_rules! try_each {
        ($($t:ty),*) => {
            $(
                if let Some(v) = any.downcast_ref::<$t>() {
                    return i64::try_from(*v).ok();
                }
            )*
        };
    }
    try_each!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);
    None
}

/// [`to_i64`] で `i64` にした値を `V` へ戻す。
///
/// 減衰した値は 0 と元の値の間にあるので、入力の値が `V` に収まっていれば結果も収まる。
fn from_i64<V: 'static>(value: i64) -> V {
    macro_rules! try_each {
        ($($t:ty),*) => {
            $(
                if TypeId::of::<V>() == TypeId::of::<$t>() {
                    let v = <$t>::try_from(value).expect("減衰した値は入力の値の範囲に収まる");
                    return cast::<$t, V>(v).expect("型が一致するので変換できる");
                }
            )*
        };
    }
    try_each!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);
    unreachable!("is_int で確かめた型だけを扱う")
}

/// `A` と `B` が同じ型なら `a` をそのまま `B` として返す。
fn cast<A: 'static, B: 'static>(a: A) -> Option<B> {
    let mut slot = Some(a);
    (&mut slot as &mut dyn Any)
        .downcast_mut::<Option<B>>()
        .and_then(Option::take)
}

/// 距離 `distance` で値に掛ける割合 `num / den` を返す。`Attenuator::attenuate` の割合と同じ。
///
/// 半径は軸の範囲（`2^30` 未満）に収まるので、`r²` も `i64` に収まる。
fn ratio(pattern: FalloffPattern, radius: u32, distance: u32) -> (i64, i64) {
    let r = i64::from(radius);
    let d = i64::from(distance);
    match pattern {
        FalloffPattern::Linear => (r - d, r),
        FalloffPattern::QuadraticIn => (r * r - d * d, r * r),
        FalloffPattern::QuadraticOut => ((r - d) * (r - d), r * r),
    }
}
