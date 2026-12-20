//! セルとタイルの区切り方と、値をセルの配列として持つタイルの集まり。

use crate::FlexId;
use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use hashbrown::HashMap;

/// 1 タイルのセル数の目安（2 の指数）。
const TILE_BITS: u32 = 12;

/// タイルの位置。各次元（F, X, Y）のタイルのインデックス値。
pub(super) type Key = [i64; 3];

/// セルとタイルの区切り方。
///
/// セルは次元 `k` ではズーム `zz[k]` の 1 インデックス値の幅を持つ。入力の FlexId はどれもセルの直方体になる。
/// タイルはズーム `d`（`d` が `zz[k]` を超える次元では `zz[k]`）の FlexId で、次元 `k` にセルを `2^(zz[k] - d)` 個並べる。
/// タイルのズームを全次元でそろえるので、タイルの中の FlexId はタイルの順に並べればカノニカル列の順になる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Geo {
    pub(super) zz: [u8; 3],
    pub(super) d: u8,
    /// 次元ごとに 1 タイルに並ぶセル数の指数。
    b: [u32; 3],
}

impl Geo {
    /// 1 タイルのセル数が `2^TILE_BITS` 以上になる最も細かいタイルのズームを選ぶ。
    pub(super) fn new(zz: [u8; 3]) -> Self {
        let mut d = zz.into_iter().max().unwrap_or(0);
        while d > 0 && Self::with(zz, d).bits() < TILE_BITS {
            d -= 1;
        }
        Self::with(zz, d)
    }

    fn with(zz: [u8; 3], d: u8) -> Self {
        Self {
            zz,
            d,
            b: core::array::from_fn(|k| u32::from(zz[k] - zz[k].min(d))),
        }
    }

    pub(super) fn tile_zoom(&self, k: usize) -> u8 {
        self.zz[k].min(self.d)
    }

    /// 次元 `k` で 1 タイルに並ぶセル数の指数。
    #[inline(always)]
    pub(super) fn b(&self, k: usize) -> u32 {
        self.b[k]
    }

    fn bits(&self) -> u32 {
        self.b(0) + self.b(1) + self.b(2)
    }

    pub(super) fn cells(&self) -> usize {
        1 << self.bits()
    }

    /// 次元 `k` で 1 タイルに並ぶセル数。
    pub(super) fn extent(&self, k: usize) -> i64 {
        1 << self.b(k)
    }

    /// タイル内の位置 `c`（各次元 `0..extent`）のセルの添字。Y が最も内側に並ぶ。
    #[inline(always)]
    pub(super) fn index(&self, c: [i64; 3]) -> usize {
        ((c[0] << (self.b(1) + self.b(2))) | (c[1] << self.b(2)) | c[2]) as usize
    }

    pub(super) fn tile_id(&self, key: Key) -> FlexId {
        FlexId::new(
            self.tile_zoom(0),
            key[0] as i32,
            self.tile_zoom(1),
            key[1] as u32,
            self.tile_zoom(2),
            key[2] as u32,
        )
        .expect("タイルは入力の FlexId が覆う範囲にある")
    }
}

pub(super) type Grid<C> = HashMap<Key, Box<[C]>>;

/// セルに置く値の型。[`ABSENT`](Self::ABSENT) は値がないことを表す。
pub(super) trait Cell: Copy + PartialEq + Send + Sync + 'static {
    const ABSENT: Self;

    fn get(self) -> i64;

    /// `self * w`。値のあるセルにだけ使う。
    fn weigh(self, w: i32) -> i64;

    /// `value` は [`ABSENT`](Self::ABSENT) より大きく、この型に収まる値でなければならない。
    fn put(value: i64) -> Self;
}

impl Cell for i32 {
    const ABSENT: Self = i32::MIN;

    #[inline(always)]
    fn get(self) -> i64 {
        i64::from(self)
    }

    // 32 ビットどうしの積を 64 ビットで求める形にすると、ベクトル命令で計算できる
    #[inline(always)]
    fn weigh(self, w: i32) -> i64 {
        i64::from(self) * i64::from(w)
    }

    #[inline(always)]
    fn put(value: i64) -> Self {
        value as i32
    }
}

impl Cell for i64 {
    const ABSENT: Self = i64::MIN;

    #[inline(always)]
    fn get(self) -> i64 {
        self
    }

    #[inline(always)]
    fn weigh(self, w: i32) -> i64 {
        self * i64::from(w)
    }

    #[inline(always)]
    fn put(value: i64) -> Self {
        value
    }
}

/// `tiles` 個のタイルが `cap` セルに収まるか。
pub(super) fn fits(tiles: u128, geo: Geo, cap: usize) -> bool {
    tiles.saturating_mul(geo.cells() as u128) <= cap as u128
}

/// 各要素の値を、その FlexId が覆うセルへ書き込む。セル数が `cap` を超えるなら `None` を返す。
///
/// 要素の各次元のズームは `geo.zz` を超えてはならない。
pub(super) fn rasterize<C: Cell, V: 'static>(
    items: &[(FlexId, V)],
    geo: Geo,
    cap: usize,
) -> Option<Grid<C>> {
    let n = geo.cells();
    let b = [geo.b(0), geo.b(1), geo.b(2)];
    let mut grid: Grid<C> = HashMap::new();
    for (id, value) in items {
        let value = C::put(super::to_i64(value)?);
        let zoom = [id.f_zoomlevel(), id.x_zoomlevel(), id.y_zoomlevel()];
        let index = [
            i64::from(id.f_index()),
            i64::from(id.x_index()),
            i64::from(id.y_index()),
        ];
        // 覆うセルの半開区間 [lo, hi) と、それを含むタイルの区間 [first, last]
        let (mut lo, mut hi, mut first, mut last) = ([0; 3], [0; 3], [0; 3], [0; 3]);
        let mut tiles: u128 = 1;
        for k in 0..3 {
            let shift = geo.zz[k] - zoom[k];
            lo[k] = index[k] << shift;
            hi[k] = (index[k] + 1) << shift;
            first[k] = lo[k] >> b[k];
            last[k] = (hi[k] - 1) >> b[k];
            tiles = tiles.saturating_mul((last[k] - first[k] + 1) as u128);
        }
        if !fits(tiles, geo, cap) {
            return None;
        }
        for tf in first[0]..=last[0] {
            for tx in first[1]..=last[1] {
                for ty in first[2]..=last[2] {
                    let key = [tf, tx, ty];
                    if !grid.contains_key(&key) && !fits(grid.len() as u128 + 1, geo, cap) {
                        return None;
                    }
                    let tile = grid
                        .entry(key)
                        .or_insert_with(|| vec![C::ABSENT; n].into_boxed_slice());
                    // タイル内の位置へ直した区間
                    let range = |k: usize| {
                        let base = key[k] << b[k];
                        (lo[k].max(base) - base, hi[k].min(base + (1 << b[k])) - base)
                    };
                    let (fr, xr, yr) = (range(0), range(1), range(2));
                    for f in fr.0..fr.1 {
                        for x in xr.0..xr.1 {
                            let row = geo.index([f, x, 0]);
                            tile[row + yr.0 as usize..row + yr.1 as usize].fill(value);
                        }
                    }
                }
            }
        }
    }
    Some(grid)
}

/// `from` のセルを、それを細かくした `to` のセルへ複製する。セル数が `cap` を超えうるなら `None` を返す。
///
/// `to` は各次元で `from` と同じかより細かくなければならない。
pub(super) fn upsample<C: Cell>(grid: &Grid<C>, from: Geo, to: Geo, cap: usize) -> Option<Grid<C>> {
    let up: [u32; 3] = core::array::from_fn(|k| u32::from(to.zz[k] - from.zz[k]));
    // 細かくしたセル数は元のセル数に倍率を掛けた値を超えない
    let bound = (grid.len() as u128 * from.cells() as u128) << (up[0] + up[1] + up[2]);
    if bound > cap as u128 {
        return None;
    }
    let children: [u32; 3] =
        core::array::from_fn(|k| u32::from(to.tile_zoom(k) - from.tile_zoom(k)));
    let fb: [u32; 3] = core::array::from_fn(|k| from.b(k));
    let tb: [u32; 3] = core::array::from_fn(|k| to.b(k));

    let split = |(key, src): (&Key, &[C])| -> Vec<(Key, Box<[C]>)> {
        let mut out = Vec::new();
        for j0 in 0..1i64 << children[0] {
            for j1 in 0..1i64 << children[1] {
                for j2 in 0..1i64 << children[2] {
                    let j = [j0, j1, j2];
                    let child: Key = core::array::from_fn(|k| (key[k] << children[k]) + j[k]);
                    let mut tile = vec![C::ABSENT; to.cells()].into_boxed_slice();
                    let mut any = false;
                    for f in 0..1i64 << tb[0] {
                        for x in 0..1i64 << tb[1] {
                            for y in 0..1i64 << tb[2] {
                                let c = [f, x, y];
                                // 細かいセルの位置を元のズームへ戻し、元のタイル内の位置にする
                                let o: [i64; 3] = core::array::from_fn(|k| {
                                    (((child[k] << tb[k]) | c[k]) >> up[k]) - (key[k] << fb[k])
                                });
                                let v = src[from.index(o)];
                                any |= v != C::ABSENT;
                                tile[to.index(c)] = v;
                            }
                        }
                    }
                    if any {
                        out.push((child, tile));
                    }
                }
            }
        }
        out
    };

    #[cfg(feature = "rayon")]
    {
        use rayon::prelude::*;
        let tiles: Vec<(&Key, &[C])> = grid.iter().map(|(key, tile)| (key, &**tile)).collect();
        let parts: Vec<(Key, Box<[C]>)> = tiles.into_par_iter().flat_map_iter(split).collect();
        Some(parts.into_iter().collect())
    }
    #[cfg(not(feature = "rayon"))]
    {
        Some(
            grid.iter()
                .map(|(key, tile)| (key, &**tile))
                .flat_map(split)
                .collect(),
        )
    }
}
