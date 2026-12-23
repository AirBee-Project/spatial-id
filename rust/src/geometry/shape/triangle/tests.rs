use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::{Coordinate, CoverSingleIds, Triangle};

fn sorted_ids(tri: &Triangle, z: u8) -> Vec<String> {
    let mut ids: Vec<String> = tri
        .cover_single_ids(z)
        .unwrap()
        .map(|id| id.to_string())
        .collect();
    ids.sort();
    ids
}

mod cover_single_ids {
    use super::*;

    /// 同一高度上に並ぶ水平な三角形を変換する
    #[test]
    fn horizontal_triangle_at_z25() {
        let p0 = Coordinate::new(35.681, 139.766, 10.0).unwrap();
        let p1 = Coordinate::new(35.682, 139.766, 10.0).unwrap();
        let p2 = Coordinate::new(35.681, 139.767, 10.0).unwrap();
        let tri = Triangle::new([p0, p1, p2]);
        insta::assert_debug_snapshot!(sorted_ids(&tri, 25));
    }

    /// 高度方向に傾いた三角形を変換する
    #[test]
    fn tilted_triangle_at_z25() {
        let p0 = Coordinate::new(35.681, 139.766, 0.0).unwrap();
        let p1 = Coordinate::new(35.682, 139.766, 0.0).unwrap();
        let p2 = Coordinate::new(35.681, 139.766, 64.0).unwrap();
        let tri = Triangle::new([p0, p1, p2]);
        insta::assert_debug_snapshot!(sorted_ids(&tri, 25));
    }

    /// 緯度・経度・高度がすべて異なる立体的な三角形を変換する
    #[test]
    fn three_dimensional_triangle_at_z25() {
        let p0 = Coordinate::new(35.681, 139.766, 0.0).unwrap();
        let p1 = Coordinate::new(35.683, 139.767, 0.0).unwrap();
        let p2 = Coordinate::new(35.682, 139.766, 64.0).unwrap();
        let tri = Triangle::new([p0, p1, p2]);
        insta::assert_debug_snapshot!(sorted_ids(&tri, 25));
    }

    /// 3頂点が同じ空間IDに収まる三角形（同一点・至近の点・小さな三角形）は、その空間IDを1つだけ返す
    #[test]
    fn vertices_in_same_voxel_return_single_id() {
        use crate::Point;

        let p0 = Coordinate::new(35.681236, 139.767125, 10.5).unwrap();
        let p1 = Coordinate::new(35.681_236_000_1, 139.767_125_000_1, 10.500_000_1).unwrap();
        let p2 = Coordinate::new(35.681_236_2, 139.767_125_2, 10.5).unwrap();
        for z in [0u8, 10, 20, 25] {
            let expected = [p0.single_id(z).unwrap()];
            for points in [[p0, p0, p0], [p0, p1, p1], [p0, p1, p2]] {
                let ids: Vec<_> = Triangle::new(points).cover_single_ids(z).unwrap().collect();
                assert_eq!(ids, expected, "z={z}, points={points:?}");
            }
        }
    }

    /// 2点が同一・至近の場合や3点が一直線上にある場合は、頂点の順序によらず3辺が覆う空間IDを返す
    #[test]
    fn degenerate_triangle_matches_edges() {
        use crate::Line;
        use hashbrown::HashSet;

        let a = Coordinate::new(35.681236, 139.767125, 10.5).unwrap();
        let near_a = Coordinate::new(35.681_236_000_1, 139.767_125_000_1, 10.500_000_1).unwrap();
        let mid = Coordinate::new(35.681_368, 139.767_312_5, 10.5).unwrap();
        let far = Coordinate::new(35.6815, 139.7675, 10.5).unwrap();
        let z = 25u8;
        for [p0, p1, p2] in [[a, a, far], [a, near_a, far], [a, mid, far]] {
            let mut expected = HashSet::new();
            for (s, e) in [(p0, p1), (p1, p2), (p2, p0)] {
                expected.extend(Line::new([s, e]).cover_single_ids(z).unwrap());
            }
            assert!(expected.len() > 1);
            for points in [[p0, p1, p2], [p1, p2, p0], [p2, p0, p1], [p0, p2, p1]] {
                let ids: Vec<_> = Triangle::new(points).cover_single_ids(z).unwrap().collect();
                let set: HashSet<_> = ids.iter().copied().collect();
                assert_eq!(ids.len(), set.len(), "重複がある: points={points:?}");
                assert_eq!(set, expected, "points={points:?}");
            }
        }
    }

    /// Triangle を構成する頂点が、ちょうど空間IDの境界付近にあるため、外積・sqrt・floor等の計算過程のわずかな誤差で、隣接する `SingleId` を拾うか拾わないか（OS依存性）が変わるケース。
    #[ignore]
    #[test]
    fn os_rounding_boundary_triangle_at_z25() {
        let p0 = Coordinate::new(35.681, 139.766, 1.0 - f64::EPSILON * 5.0).unwrap();
        let p1 = Coordinate::new(35.681 + f64::EPSILON * 100.0, 139.766, 1.0).unwrap();
        let p2 = Coordinate::new(35.681, 139.766 + f64::EPSILON * 100.0, 1.0).unwrap();
        let tri = Triangle::new([p0, p1, p2]);
        insta::assert_debug_snapshot!(sorted_ids(&tri, 25));
    }
}

mod range_ids_limited {
    use super::*;
    use crate::{Point, SingleId, Vec3, Vec3FractionalId};
    use hashbrown::HashSet;

    fn tilted_triangle() -> Triangle {
        let p0 = Coordinate::new(35.681, 139.766, 0.0).unwrap();
        let p1 = Coordinate::new(35.683, 139.767, 0.0).unwrap();
        let p2 = Coordinate::new(35.682, 139.766, 64.0).unwrap();
        Triangle::new([p0, p1, p2])
    }

    fn expand(tri: Triangle, z: u8) -> (Vec<SingleId>, Vec<SingleId>) {
        let (ranges, singles) = tri.range_ids_limited(z).unwrap();
        let inner = ranges.into_iter().flat_map(|r| r.single_ids()).collect();
        (inner, singles)
    }

    /// RangeId を展開した空間IDと SingleId を合わせると、single_ids_limited と一致し、重複もない
    #[test]
    fn matches_single_ids_limited() {
        let tri = tilted_triangle();
        for z in [20u8, 22] {
            let expected: HashSet<SingleId> = tri.single_ids_limited(z).unwrap().collect();
            let (inner, singles) = expand(tri, z);
            assert!(!inner.is_empty(), "内部の RangeId がない: z={z}");
            let all: Vec<_> = inner.iter().chain(&singles).copied().collect();
            let set: HashSet<_> = all.iter().copied().collect();
            assert_eq!(all.len(), set.len(), "重複がある: z={z}");
            assert_eq!(set, expected, "z={z}");
        }
    }

    /// RangeId は法線の成分が最も小さい軸（三角形の面に最も沿う軸）の方向にだけ伸びる
    #[test]
    fn ranges_run_along_axis_most_parallel_to_plane() {
        let tri = tilted_triangle();
        let z = 22;
        let p: Vec<Vec3FractionalId> = tri
            .points()
            .iter()
            .map(|c| Vec3FractionalId::from(c.fractional_id(z).unwrap()))
            .collect();
        let n = (p[1] - p[0]).cross(&(p[2] - p[0]));
        let normal = [libm::fabs(n.a()), libm::fabs(n.b()), libm::fabs(n.c())];
        let run = (0..3)
            .min_by(|&i, &j| normal[i].total_cmp(&normal[j]))
            .unwrap();

        let (ranges, _) = tri.range_ids_limited(z).unwrap();
        let mut longest = 0;
        for r in &ranges {
            let lengths = [
                (r.f()[1] - r.f()[0]) as i64,
                (r.x()[1] - r.x()[0]) as i64,
                (r.y()[1] - r.y()[0]) as i64,
            ];
            for k in (0..3).filter(|&k| k != run) {
                assert_eq!(lengths[k], 0, "{r} が軸 {k} 方向に伸びている");
            }
            longest = longest.max(lengths[run]);
        }
        assert!(longest > 0, "隣り合う空間IDがまとめられていない");
    }

    /// 分割されない大きさの三角形でも、内部の RangeId と辺の近傍の SingleId を合わせると single_ids_limited と一致する
    #[test]
    fn matches_single_ids_limited_on_large_triangle() {
        let p0 = Coordinate::new(35.681, 139.766, 0.0).unwrap();
        let p1 = Coordinate::new(35.6815, 139.7668, 30.0).unwrap();
        let p2 = Coordinate::new(35.6806, 139.7672, 80.0).unwrap();
        let tri = Triangle::new([p0, p1, p2]);
        let z = 25;
        assert_eq!(tri.divide(z).unwrap().count(), 1);
        let expected: HashSet<SingleId> = tri.single_ids_limited(z).unwrap().collect();
        let (inner, singles) = expand(tri, z);
        let all: Vec<_> = inner.iter().chain(&singles).copied().collect();
        let set: HashSet<_> = all.iter().copied().collect();
        assert_eq!(all.len(), set.len(), "重複がある");
        assert_eq!(set, expected);
    }

    /// divide で分割した三角形同士で、内部の RangeId が他の三角形の空間IDと重ならない
    #[test]
    fn divided_ranges_do_not_overlap_neighbors() {
        let z = 25;
        let parts: Vec<_> = tilted_triangle()
            .divide(z)
            .unwrap()
            .map(|tri| expand(tri, z))
            .collect();
        assert!(parts.len() > 1, "分割されていない");
        for (i, (inner, _)) in parts.iter().enumerate() {
            let inner: HashSet<_> = inner.iter().copied().collect();
            for (j, (other_inner, other_singles)) in parts.iter().enumerate() {
                if i == j {
                    continue;
                }
                for id in other_inner.iter().chain(other_singles) {
                    assert!(!inner.contains(id), "{i} の内部と {j} が {id} で重なる");
                }
            }
        }
    }
}

mod divide {
    use super::*;
    use crate::CoverSingleIds;
    use crate::geometry::shape::triangle::DISTORTION_TOLERANCE;
    use crate::{Point, Vec3, Vec3Ecef, Vec3FractionalId};

    /// 分割後の各三角形で、ECEF 上の点を写した位置と、3頂点を写して平らにつないだ位置とのずれを測る
    fn max_distortion(tri: Triangle, z: u8) -> f64 {
        const SAMPLES: u32 = 8;
        let mut worst: f64 = 0.0;
        for piece in tri.divide(z).unwrap() {
            let ecef: Vec<Vec3Ecef> = piece.points().iter().map(|&c| c.into()).collect();
            let frac: Vec<Vec3FractionalId> = piece
                .points()
                .iter()
                .map(|c| Vec3FractionalId::from(c.fractional_id(z).unwrap()))
                .collect();
            for i in 0..=SAMPLES {
                for j in 0..=SAMPLES - i {
                    let (l1, l2) = (i as f64 / SAMPLES as f64, j as f64 / SAMPLES as f64);
                    let l0 = 1.0 - l1 - l2;
                    let e = ecef[0].scale(l0) + ecef[1].scale(l1) + ecef[2].scale(l2);
                    let c: Coordinate = e.try_into().unwrap();
                    let actual = Vec3FractionalId::from(c.fractional_id(z).unwrap());
                    let flat = frac[0].scale(l0) + frac[1].scale(l1) + frac[2].scale(l2);
                    worst = worst.max((actual - flat).norm());
                }
            }
        }
        worst
    }

    /// 分割後の各三角形では、図法の歪みによるずれが許容値以下に収まる
    #[test]
    fn distortion_is_within_tolerance() {
        let triangles = [
            // 東京付近の 1km 程度の傾いた三角形
            [
                Coordinate::new(35.681, 139.766, 0.0).unwrap(),
                Coordinate::new(35.69, 139.772, 0.0).unwrap(),
                Coordinate::new(35.685, 139.76, 300.0).unwrap(),
            ],
            // 高緯度（メルカトルの歪みが大きい）で 20km 程度の三角形
            [
                Coordinate::new(70.0, 20.0, 0.0).unwrap(),
                Coordinate::new(70.15, 20.1, 0.0).unwrap(),
                Coordinate::new(70.05, 20.4, 500.0).unwrap(),
            ],
        ];
        for points in triangles {
            let tri = Triangle::new(points);
            for z in [12u8, 16, 20, 23] {
                let worst = max_distortion(tri, z);
                assert!(
                    worst <= DISTORTION_TOLERANCE,
                    "z={z} ずれ={worst} points={points:?}"
                );
            }
        }
    }

    /// ECEF の原点に変換される頂点（高度 = -地球の半径）を持つ三角形でも panic しない
    #[test]
    fn vertex_at_earth_center_does_not_panic() {
        let tri = Triangle::new([
            Coordinate::new(0.0, 0.0, -6_378_137.0).unwrap(),
            Coordinate::new(0.0, 1.0, 0.0).unwrap(),
            Coordinate::new(1.0, 0.0, 0.0).unwrap(),
        ]);
        assert!(tri.divide(10u8).is_ok());
        assert!(tri.cover_single_ids(10).is_ok());
    }

    /// 頂点と辺の中点は範囲内でも、内部の分割点が緯度の上限を超える三角形は、panic せずエラーを返す
    #[test]
    fn interior_beyond_latitude_limit_returns_error() {
        use crate::{Error, GeometryError};

        // 緯度 80 度で経度を 120 度ずつずらした3点。辺の中点は緯度 84.96 度だが、重心付近は極になる
        let tri = Triangle::new([
            Coordinate::new(80.0, 0.0, 0.0).unwrap(),
            Coordinate::new(80.0, 120.0, 0.0).unwrap(),
            Coordinate::new(80.0, -120.0, 0.0).unwrap(),
        ]);
        assert!(matches!(
            tri.divide(10u8),
            Err(Error::Geometry(GeometryError::LatitudeOutOfRange { .. }))
        ));
    }

    /// 高いズームレベルでは、従来の分割（8 ボクセルごと）より粗くなる
    #[test]
    fn coarser_than_fixed_eight_voxels_at_high_zoom() {
        let tri = Triangle::new([
            Coordinate::new(35.681, 139.766, 0.0).unwrap(),
            Coordinate::new(35.69, 139.772, 0.0).unwrap(),
            Coordinate::new(35.685, 139.76, 300.0).unwrap(),
        ]);
        for z in [20u8, 23, 25] {
            let ids: Vec<_> = tri
                .points()
                .iter()
                .map(|c| Vec3FractionalId::from(c.fractional_id(z).unwrap()))
                .collect();
            let width = |k: fn(&Vec3FractionalId) -> f64| {
                let max = ids.iter().map(k).fold(f64::MIN, f64::max);
                let min = ids.iter().map(k).fold(f64::MAX, f64::min);
                libm::floor(max) - libm::floor(min)
            };
            let max_diff = width(|v| v.a()).max(width(|v| v.b())).max(width(|v| v.c()));
            let fixed = libm::ceil(max_diff / 8.0) as usize;
            let pieces = tri.divide(z).unwrap().count();
            assert!(
                pieces < fixed * fixed,
                "z={z} pieces={pieces} fixed={fixed}"
            );
        }
    }
}
