//! 1 つの軸に沿った falloff をタイルごとの帯行列の計算として求める。

use super::grid::{Cell, Geo, Grid, Key, fits};
use alloc::boxed::Box;
use alloc::vec;
use hashbrown::HashSet;

/// 重なった寄与から 1 つを選ぶ規則。値のない寄与は [`IDENTITY`](Self::IDENTITY) で表す。
pub(super) trait Reducer: Send + Sync + 'static {
    const IDENTITY: i64;

    fn pick(a: i64, b: i64) -> i64;
}

pub(super) enum MaxReducer {}

impl Reducer for MaxReducer {
    const IDENTITY: i64 = i64::MIN;

    #[inline(always)]
    fn pick(a: i64, b: i64) -> i64 {
        a.max(b)
    }
}

pub(super) enum MinReducer {}

impl Reducer for MinReducer {
    const IDENTITY: i64 = i64::MAX;

    #[inline(always)]
    fn pick(a: i64, b: i64) -> i64 {
        a.min(b)
    }
}

/// 1 つの軸に沿った falloff の係数。
///
/// 位置 `q` の値 `v` は、`d` が `dmin..=dmax` の範囲で位置 `q + d * step` へ `v * num[d - dmin] / den` を寄与する。
pub(super) struct Kernel<'a> {
    pub(super) axis: usize,
    pub(super) step: i64,
    pub(super) dmin: i64,
    pub(super) dmax: i64,
    pub(super) num: &'a [i32],
    pub(super) den: i64,
}

/// `grid` に `kernel` の falloff を掛けたタイルを返す。セル数が `cap` を超えるなら `None` を返す。
///
/// 出力のセルごとに、届く入力 `v` の `v * num` を `R` で 1 つに選び、最後に `den` で 1 回だけ割る。
/// `x ↦ x / den`（0 方向への切り捨て）は単調なので、寄与ごとに割ってから選んでも同じ値になる。
/// 途中の積が `i64` に収まり、`R::IDENTITY` にならないことは呼び出し側で確かめる。
pub(super) fn pass<C: Cell, R: Reducer>(
    grid: &Grid<C>,
    geo: Geo,
    kernel: &Kernel<'_>,
    cap: usize,
) -> Option<Grid<C>> {
    let axis = kernel.axis;
    let e = geo.extent(axis);
    let n = geo.cells();
    let [o1, o2] = match axis {
        0 => [1, 2],
        1 => [0, 2],
        _ => [0, 1],
    };
    // 軸に沿った 1 列を lane と呼ぶ。1 タイルには軸に直交する 2 次元分の lane がある
    let lanes = n / e as usize;
    let b2 = geo.b(o2);
    let cell = |a: i64, lane: usize| -> usize {
        let mut c = [0; 3];
        c[axis] = a;
        c[o1] = (lane >> b2) as i64;
        c[o2] = (lane & ((1 << b2) - 1)) as i64;
        geo.index(c)
    };

    // 出力のタイル。入力のタイル t のセル q は q + dmin*step ..= q + dmax*step へ届く
    let mut targets: HashSet<Key> = HashSet::new();
    for key in grid.keys() {
        let c = key[axis];
        let first = (c * e + kernel.dmin * kernel.step).div_euclid(e);
        let last = (c * e + e - 1 + kernel.dmax * kernel.step).div_euclid(e);
        for t in first..=last {
            let mut target = *key;
            target[axis] = t;
            if targets.insert(target) && !fits(targets.len() as u128, geo, cap) {
                return None;
            }
        }
    }

    // 出力のタイルを求めるのに読む、軸に沿った入力の帯。出力の手前に before、後ろに after だけ広い
    let before = kernel.dmax * kernel.step;
    let after = -kernel.dmin * kernel.step;
    let line = e + before + after;
    if (line as u128).saturating_mul(lanes as u128) > cap as u128 {
        return None;
    }

    let compute = |key: &Key| -> Option<(Key, Box<[C]>)> {
        let lo = key[axis] * e - before;
        let hi = key[axis] * e + e + after;
        let mut strip = vec![C::ABSENT; line as usize * lanes];
        let mut any = false;
        for tc in lo.div_euclid(e)..=(hi - 1).div_euclid(e) {
            let mut source = *key;
            source[axis] = tc;
            let Some(src) = grid.get(&source) else {
                continue;
            };
            any = true;
            for a in lo.max(tc * e)..hi.min(tc * e + e) {
                let row = &mut strip[(a - lo) as usize * lanes..][..lanes];
                for (lane, slot) in row.iter_mut().enumerate() {
                    *slot = src[cell(a - tc * e, lane)];
                }
            }
        }
        if !any {
            return None;
        }

        let mut out = vec![C::ABSENT; n].into_boxed_slice();
        let mut acc = vec![R::IDENTITY; lanes];
        let mut alive = false;
        for a in 0..e {
            acc.fill(R::IDENTITY);
            for (i, &w) in kernel.num.iter().enumerate() {
                let d = kernel.dmin + i as i64;
                // 出力 p = key*e + a へ届く入力は q = p - d*step。帯の中では a + before - d*step にある
                let row = &strip[(a + before - d * kernel.step) as usize * lanes..][..lanes];
                for (acc, &v) in acc.iter_mut().zip(row) {
                    let c = if v != C::ABSENT {
                        v.weigh(w)
                    } else {
                        R::IDENTITY
                    };
                    *acc = R::pick(*acc, c);
                }
            }
            for (lane, &v) in acc.iter().enumerate() {
                if v != R::IDENTITY {
                    out[cell(a, lane)] = C::put(v / kernel.den);
                    alive = true;
                }
            }
        }
        alive.then_some((*key, out))
    };

    #[cfg(feature = "rayon")]
    {
        use alloc::vec::Vec;
        use rayon::prelude::*;
        let targets: Vec<Key> = targets.into_iter().collect();
        let tiles: Vec<(Key, Box<[C]>)> = targets.par_iter().filter_map(compute).collect();
        Some(tiles.into_iter().collect())
    }
    #[cfg(not(feature = "rayon"))]
    {
        Some(targets.iter().filter_map(compute).collect())
    }
}
