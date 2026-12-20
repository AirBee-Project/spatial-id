//! タイルの値をカノニカル列の FlexId へ戻す。

use super::grid::{Cell, Geo, Grid, Key};
use crate::query::SafeValue;
use crate::{FlexId, SpatialIdMap};
use alloc::boxed::Box;
use alloc::vec::Vec;

/// `grid` を [`SpatialIdMap`] にする。
///
/// タイルをカノニカル列の順に並べ、各タイルを [`Splitter::split`] でカノニカル列の FlexId に分け、木を下から一括で組む。
/// 隣のタイルとまとめられる区画は、木を組むときにまとめられる。
/// 分けた FlexId は一定数のタイルごとに木へ渡して手放すので、全タイル分を一度には持たない。
pub(super) fn to_map<C: Cell, V: SafeValue + 'static>(grid: Grid<C>, geo: Geo) -> SpatialIdMap<V> {
    let mut tiles: Vec<(u128, Key, Box<[C]>)> = grid
        .into_iter()
        .map(|(key, tile)| (geo.tile_id(key).zorder_sort_key(), key, tile))
        .collect();
    tiles.sort_unstable_by_key(|(order, _, _)| *order);

    let positions = positions(geo);
    let per_tile = |(_, key, tile): &(u128, Key, Box<[C]>)| {
        let mut out = Vec::new();
        let splitter = Splitter {
            geo,
            positions: &positions,
            key: *key,
            tile,
        };
        splitter.split([0; 3], [0; 3], [false; 3], 0, &mut out);
        out
    };
    #[cfg(feature = "rayon")]
    {
        use rayon::prelude::*;
        // 木は先頭から順に組むので、タイルを区切って並列に分け、分け終えた区切りから順に渡す。
        // 区切りごとに並列の計算が待ち合わせるので、1 段だけなら少し遅くなる。
        // その代わり、全タイルの FlexId を一度にためず、渡したタイルもその場で解放するので、使うメモリが減る
        const BATCH: usize = 256;
        let mut tiles = tiles.into_iter();
        core::iter::from_fn(|| {
            let batch: Vec<_> = tiles.by_ref().take(BATCH).collect();
            if batch.is_empty() {
                return None;
            }
            let pieces: Vec<(FlexId, V)> = batch.par_iter().flat_map_iter(per_tile).collect();
            Some(pieces)
        })
        .flatten()
        .collect()
    }
    #[cfg(not(feature = "rayon"))]
    {
        tiles.iter().flat_map(per_tile).collect()
    }
}

/// タイルの中で割る位置の並び。深さの浅い順に、同じ深さでは F, X, Y の順に、割る次元を並べる。
fn positions(geo: Geo) -> Vec<usize> {
    let deepest = geo.zz.into_iter().max().unwrap_or(0);
    (geo.d + 1..=deepest)
        .flat_map(|depth| (0..3).filter(move |&k| depth <= geo.zz[k]))
        .collect()
}

/// 1 つのタイルをカノニカル列の FlexId に分ける。
struct Splitter<'a, C> {
    geo: Geo,
    positions: &'a [usize],
    key: Key,
    tile: &'a [C],
}

impl<C: Cell> Splitter<'_, C> {
    /// タイル内の区画をカノニカル列の順に `out` へ追加する。
    ///
    /// 区画は次元 `k` でタイルを `2^lz[k]` 等分した `li[k]` 番目。値がそろっていれば 1 つの FlexId にする。
    /// そろっていなければ、`pos` 以降で最初に割れる位置の次元で半分に割る。
    /// 区画の値がある次元に沿って変わらなければ、その次元は区画の中でもう割らない（`frozen`）。
    /// これは、木が「同じ値の 2 つの半分は、その次元をそれ以上割らないなら 1 つにまとめる」と決めているのと同じ。
    fn split<V: 'static>(
        &self,
        lz: [u32; 3],
        li: [i64; 3],
        frozen: [bool; 3],
        pos: usize,
        out: &mut Vec<(FlexId, V)>,
    ) {
        let range: [(i64, i64); 3] = core::array::from_fn(|k| {
            let w = 1i64 << (self.geo.b(k) - lz[k]);
            (li[k] * w, li[k] * w + w)
        });
        let at = |c: [i64; 3]| self.tile[self.geo.index(c)];

        let first = at([range[0].0, range[1].0, range[2].0]);
        let (mut uniform, mut any) = (true, false);
        for f in range[0].0..range[0].1 {
            for x in range[1].0..range[1].1 {
                for y in range[2].0..range[2].1 {
                    let v = at([f, x, y]);
                    uniform &= v == first;
                    any |= v != C::ABSENT;
                }
            }
        }
        if !any {
            return;
        }
        if uniform {
            let zoom = |k: usize| self.geo.tile_zoom(k) + lz[k] as u8;
            let index = |k: usize| (self.key[k] << lz[k]) + li[k];
            let id = FlexId::new(
                zoom(0),
                index(0) as i32,
                zoom(1),
                index(1) as u32,
                zoom(2),
                index(2) as u32,
            )
            .expect("タイル内の区画は有効な FlexId");
            out.push((id, super::from_i64(first.get())));
            return;
        }

        let mut frozen = frozen;
        for p in pos..self.positions.len() {
            let k = self.positions[p];
            if frozen[k] || lz[k] >= self.geo.b(k) {
                continue;
            }
            if !self.depends_on(k, range) {
                frozen[k] = true;
                continue;
            }
            for half in 0..2 {
                let mut lz = lz;
                let mut li = li;
                lz[k] += 1;
                li[k] = li[k] * 2 + half;
                self.split(lz, li, frozen, p + 1, out);
            }
            return;
        }
        unreachable!("値がそろわない区画には割れる次元が残っている");
    }

    fn depends_on(&self, k: usize, range: [(i64, i64); 3]) -> bool {
        let at = |c: [i64; 3]| self.tile[self.geo.index(c)];
        for f in range[0].0..range[0].1 {
            for x in range[1].0..range[1].1 {
                for y in range[2].0..range[2].1 {
                    let c = [f, x, y];
                    let mut base = c;
                    base[k] = range[k].0;
                    if at(c) != at(base) {
                        return true;
                    }
                }
            }
        }
        false
    }
}
