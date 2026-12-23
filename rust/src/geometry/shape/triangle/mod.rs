use alloc::vec::Vec;

use hashbrown::HashMap;

use crate::{Coordinate, Ecef, Error, Point, RangeId, SingleId, Vec3, Vec3Ecef, Vec3FractionalId};
pub mod geometry_relation;
pub mod impls;
#[cfg(test)]
mod tests;

/// [`Triangle::divide`] で許す、図法の歪みによるずれの上限（ボクセル単位）。
pub(crate) const DISTORTION_TOLERANCE: f64 = 1e-3;

/// 三角形を表す型。
///
/// ![三角形][triangle]
#[doc = doc_image!("triangle", "rust/docs/images/triangle.jpg")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Triangle {
    points: [Coordinate; 3],
}

impl Triangle {
    ///[Triangle]を作成する。
    ///
    /// 3つの点が一直線上にある場合や同一の座標の場合も問題なく作成される。
    pub fn new(points: [Coordinate; 3]) -> Self {
        Self { points }
    }

    /// [Triangle]の3頂点を返す。
    pub fn points(&self) -> &[Coordinate; 3] {
        &self.points
    }

    ///三角形の面積を返す
    pub fn area(&self) -> f64 {
        let p0: Vec3Ecef = self.points[0].into();
        let p1: Vec3Ecef = self.points[1].into();
        let p2: Vec3Ecef = self.points[2].into();
        let a = p1 - p0;
        let b = p2 - p0;
        let dot = a.dot(&b);
        libm::sqrt(a.norm_squared() * b.norm_squared() - dot * dot) * 0.5
    }

    ///三角形の3辺の長さを返す
    /// point\[0\]と\[1\],\[1\]と\[2\],\[2\]と\[0\]の順に返す
    #[allow(dead_code)]
    pub(crate) fn sides(&self) -> [f64; 3] {
        let p0: Ecef = self.points[0].into();
        let p1: Ecef = self.points[1].into();
        let p2: Ecef = self.points[2].into();
        [p0.distance(&p1), p1.distance(&p2), p2.distance(&p0)]
    }

    /// 図法の歪みによるずれが [`DISTORTION_TOLERANCE`] ボクセル以下になるように、三角形を一様に分割する。
    ///
    /// 三角形は ECEF 上で平らだが、空間ID（分数ID）の空間では図法と地球の丸みによって曲がる。
    /// `*_limited` 系の関数は分割後の三角形を分数IDの空間で平らとみなすため、その差がずれになる。
    ///
    /// ECEF から分数IDへの写像を2次まで近似すると、3頂点で一致する平らな三角形とのずれは、
    /// 各辺の中点のずれ（ECEF の中点を写した点と、写した両端の中点との差）の最大値 δ の 4/3 倍以内に収まる
    /// （ずれは重心座標で `Σ 4 λi λj δij` と表され、`Σ λi λj` の最大値は 1/3）。
    /// 各辺を `steps` 等分するとずれは `1/steps²` になるため、`4δ / (3 steps²) ≤ ε` を満たす最小の
    /// `steps = ceil(sqrt(4δ / 3ε))` で分割し、`steps²` 個の三角形を返す。
    ///
    /// 3次以上の項は無視しているが、その大きさは2次の項の（辺の長さ / 地球の半径）倍程度にとどまる。
    pub(crate) fn divide(&self, z: impl Into<u8>) -> Result<impl Iterator<Item = Triangle>, Error> {
        let z = z.into();
        let p0: Vec3Ecef = self.points[0].into();
        let p1: Vec3Ecef = self.points[1].into();
        let p2: Vec3Ecef = self.points[2].into();

        let ecef = [p0, p1, p2];
        let mut fractional = [Vec3FractionalId::new(0.0, 0.0, 0.0); 3];
        for (dst, p) in fractional.iter_mut().zip(&self.points) {
            *dst = Vec3FractionalId::from(p.fractional_id(z)?);
        }
        let mut delta_squared: f64 = 0.0;
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            let mid: Coordinate = (ecef[i] + ecef[j]).scale(0.5).try_into()?;
            let mid = Vec3FractionalId::from(mid.fractional_id(z)?);
            let linear = (fractional[i] + fractional[j]).scale(0.5);
            delta_squared = delta_squared.max((mid - linear).norm_squared());
        }
        let delta = libm::sqrt(delta_squared);
        let steps =
            libm::ceil(libm::sqrt(4.0 * delta / (3.0 * DISTORTION_TOLERANCE))).max(1.0) as u32;
        let steps_f = steps as f64;

        // [最適化1] 最初の頂点を1度だけ変換しておく
        let initial_pt: Coordinate = p0
            .try_into()
            .unwrap_or_else(|_| panic!("Failed to convert initial point"));

        // [最適化2] 毎行のアロケーションを避けるため、2つのバッファを用意して使い回す
        let initial_row = vec![initial_pt];
        let current_row_buf = Vec::with_capacity((steps + 1) as usize);

        // [最適化3] 行内で一定となるステップ値（P2 - P1）/ steps を事前計算
        let step = (p2 - p1).scale(1.0 / steps_f);

        let iter = (1..=steps)
            .scan(
                (initial_row, current_row_buf),
                move |(prev_row, current_row), i| {
                    let i_f = i as f64;

                    // バッファをクリアして再利用（メモリ割り当てが発生しない）
                    current_row.clear();

                    // [最適化3] 行の始点 (j = 0 のときの座標) を計算
                    let w0 = 1.0 - (i_f / steps_f);
                    let w1_base = i_f / steps_f;
                    let start = p0.scale(w0) + p1.scale(w1_base);

                    // [最適化1] 頂点の「生成時」にのみ1回だけ型変換を行う
                    for j in 0..=i {
                        let j_f = j as f64;
                        let v = start + step.scale(j_f);

                        let pt: Coordinate = v.try_into().expect("範囲外です");
                        current_row.push(pt);
                    }

                    let mut row_triangles = Vec::with_capacity((i * 2 - 1) as usize);

                    // 変換済みの頂点を Copy で流用するため変換コストはゼロ
                    for j in 0..(i as usize) {
                        row_triangles.push(Triangle {
                            points: [prev_row[j], current_row[j], current_row[j + 1]],
                        });

                        if j > 0 {
                            row_triangles.push(Triangle {
                                points: [prev_row[j - 1], prev_row[j], current_row[j]],
                            });
                        }
                    }

                    // [最適化2] 次のイテレーションのためにバッファをスワップ
                    core::mem::swap(prev_row, current_row);

                    Some(row_triangles)
                },
            )
            .flat_map(|triangles| triangles.into_iter());

        Ok(iter)
    }

    /// WEBメルカトル図法による歪みを無視して[`SingleId`] の集合へ変換を行う。
    pub(crate) fn single_ids_limited(
        self,
        z: impl Into<u8>,
    ) -> Result<impl Iterator<Item = SingleId>, Error> {
        let z = z.into();
        let mut voxels = Vec::new();
        self.scan_limited(z, |c, _, _| {
            voxels.push(SingleId::new(z, c[0] as i32, c[1] as u32, c[2] as u32)?);
            Ok(())
        })?;
        Ok(voxels.into_iter())
    }

    /// [`Self::single_ids_limited`] と同じ判定で覆う空間IDを求め、隣り合うものを [`RangeId`] にまとめて返す。
    ///
    /// 法線の成分が最も小さい軸（三角形の面に最も沿う軸）の方向に連続する空間IDを1つの [`RangeId`] にまとめる。
    /// 辺の近傍の空間ID（辺を含み三角形に垂直な面にまたがるもの）は、[`Self::divide`] で分割した隣の三角形と
    /// 重なり得るため、[`RangeId`] にまとめず [`SingleId`] のまま返す。
    ///
    /// 戻り値は `(内部の RangeId, 辺の近傍の SingleId)` で、両者は重ならない。
    #[allow(dead_code)]
    pub(crate) fn range_ids_limited(
        self,
        z: impl Into<u8>,
    ) -> Result<(Vec<RangeId>, Vec<SingleId>), Error> {
        let z = z.into();
        let range_id = |key: [i64; 3], run: usize, start: i64, end: i64| {
            let (mut lo, mut hi) = (key, key);
            lo[run] = start;
            hi[run] = end;
            RangeId::new(
                z,
                [lo[0] as i32, hi[0] as i32],
                [lo[1] as u32, hi[1] as u32],
                [lo[2] as u32, hi[2] as u32],
            )
        };

        let mut ranges = Vec::new();
        let mut singles = Vec::new();
        // run 軸以外の座標（run 軸の成分は 0）ごとに、内部の空間IDが連続している区間の (始点, 終点)。
        let mut runs: HashMap<[i64; 3], (i64, i64)> = HashMap::new();
        let mut run_axis = 0;
        self.scan_limited(z, |c, interior, run| {
            if !interior {
                singles.push(SingleId::new(z, c[0] as i32, c[1] as u32, c[2] as u32)?);
                return Ok(());
            }
            run_axis = run;
            let r = c[run];
            let mut key = c;
            key[run] = 0;
            match runs.get_mut(&key) {
                Some((_, end)) if *end + 1 == r => *end = r,
                Some(span) => {
                    let (start, end) = core::mem::replace(span, (r, r));
                    ranges.push(range_id(key, run, start, end)?);
                }
                None => {
                    runs.insert(key, (r, r));
                }
            }
            Ok(())
        })?;
        for (key, (start, end)) in runs {
            ranges.push(range_id(key, run_axis, start, end)?);
        }
        Ok((ranges, singles))
    }

    /// 三角形を分数IDの空間で平らとみなし、覆う空間IDを走査する。
    ///
    /// 8頂点が三角形の面の両側にまたがり、かつ少なくとも1頂点が三角形の柱（辺を含み三角形に垂直な3つの面の内側）に
    /// 入る空間IDを覆うとみなす。覆う空間IDごとに、座標 `[f, x, y]`、8頂点がすべて柱に入る（辺の近傍でない）か、
    /// 法線の成分が最も小さい軸（`run` 軸）の番号を `visit` に渡す。各空間IDは1回だけ渡す。
    ///
    /// 法線の成分が最も大きい軸（奥行きの軸）については、他の2軸の各列で平面が通る範囲だけを調べるため、
    /// 調べる空間IDの数は三角形の大きさの3乗ではなく2乗に比例する。
    /// `run` 軸以外の座標が同じ空間IDは、`run` 軸の昇順に渡す。
    fn scan_limited(
        self,
        z: u8,
        mut visit: impl FnMut([i64; 3], bool, usize) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let points: [Vec3FractionalId; 3] = [
            Vec3FractionalId::from(self.points[0].fractional_id(z)?),
            Vec3FractionalId::from(self.points[1].fractional_id(z)?),
            Vec3FractionalId::from(self.points[2].fractional_id(z)?),
        ];
        let vec_a = points[1] - points[0]; // 1-0
        let vec_b = points[0] - points[2]; // 0-2
        let vec_c = points[2] - points[1]; // 2-1
        let n = vec_b.cross(&vec_a);
        let ma = n.cross(&vec_a);
        let mb = n.cross(&vec_b);
        let mc = n.cross(&vec_c);
        let axis = |p: &Vec3FractionalId, k: usize| [p.a(), p.b(), p.c()][k];
        let min: [i64; 3] = core::array::from_fn(|k| {
            libm::floor(
                axis(&points[0], k)
                    .min(axis(&points[1], k))
                    .min(axis(&points[2], k)),
            ) as i64
        });
        let max: [i64; 3] = core::array::from_fn(|k| {
            libm::floor(
                axis(&points[0], k)
                    .max(axis(&points[1], k))
                    .max(axis(&points[2], k)),
            ) as i64
        });
        // 法線の成分が小さい順に、run 軸・外側の軸・奥行きの軸とする。
        let mut order = [0usize, 1, 2];
        order
            .sort_unstable_by(|&i, &j| libm::fabs(axis(&n, i)).total_cmp(&libm::fabs(axis(&n, j))));
        let [run, outer, depth] = order;

        // 列 (outer, run) = (o, r) の中で平面が通る奥行きの範囲。平面にまたがる空間IDはこの中にしかない。
        // 丸め誤差で取りこぼさないよう前後に1つずつ余裕を持たせ、三角形の外接直方体に収める。
        let n_depth = axis(&n, depth);
        let depth_range = |o: i64, r: i64| -> (i64, i64) {
            if n_depth == 0.0 {
                return (min[depth], max[depth]);
            }
            let plane = |cu: f64, cr: f64| {
                axis(&points[0], depth)
                    - (axis(&n, outer) * (cu - axis(&points[0], outer))
                        + axis(&n, run) * (cr - axis(&points[0], run)))
                        / n_depth
            };
            let (o, r) = (o as f64, r as f64);
            let corners = [
                plane(o, r),
                plane(o + 1.0, r),
                plane(o, r + 1.0),
                plane(o + 1.0, r + 1.0),
            ];
            let lo = corners.iter().copied().fold(f64::INFINITY, f64::min);
            let hi = corners.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            (
                (libm::floor(lo) as i64 - 1).max(min[depth]),
                (libm::floor(hi) as i64 + 1).min(max[depth]),
            )
        };

        let eight_patterns = [
            Vec3FractionalId::new(0.0, 0.0, 0.0),
            Vec3FractionalId::new(0.0, 0.0, 1.0),
            Vec3FractionalId::new(0.0, 1.0, 0.0),
            Vec3FractionalId::new(0.0, 1.0, 1.0),
            Vec3FractionalId::new(1.0, 0.0, 0.0),
            Vec3FractionalId::new(1.0, 0.0, 1.0),
            Vec3FractionalId::new(1.0, 1.0, 0.0),
            Vec3FractionalId::new(1.0, 1.0, 1.0),
        ];
        // 覆わない空間IDは None、内部は Some(true)、辺の近傍は Some(false) を返す。
        let classify = |c: [i64; 3]| -> Option<bool> {
            let (mut above, mut below) = (false, false);
            let (mut any_inside, mut all_inside) = (false, true);
            for pattern in &eight_patterns {
                let cp = Vec3FractionalId::new(
                    c[0] as f64 + pattern.a(),
                    c[1] as f64 + pattern.b(),
                    c[2] as f64 + pattern.c(),
                );
                let rel_p0 = cp - points[0];
                if n.dot(&rel_p0).is_sign_positive() {
                    above = true;
                } else {
                    below = true;
                }
                let inside = ma.dot(&rel_p0) >= 0.0
                    && mc.dot(&(cp - points[1])) >= 0.0
                    && mb.dot(&(cp - points[2])) >= 0.0;
                any_inside |= inside;
                all_inside &= inside;
            }
            (above && below && any_inside).then_some(all_inside)
        };

        let mut c = [0i64; 3];
        for o in min[outer]..=max[outer] {
            c[outer] = o;
            for r in min[run]..=max[run] {
                c[run] = r;
                let (lo, hi) = depth_range(o, r);
                for d in lo..=hi {
                    c[depth] = d;
                    if let Some(interior) = classify(c) {
                        visit(c, interior, run)?;
                    }
                }
            }
        }
        Ok(())
    }
}
