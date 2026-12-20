use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::{Coordinate, CoverSingleIds, Tube};

fn sorted_ids(tube: &Tube, z: u8) -> Vec<String> {
    let mut ids: Vec<String> = tube
        .cover_single_ids(z)
        .unwrap()
        .map(|id| id.to_string())
        .collect();
    ids.sort();
    ids
}

mod cover_single_ids {
    use super::*;

    /// 折れ曲がった2セグメントのチューブ（半径5m）を変換する
    #[test]
    fn bent_two_segment_tube_at_z18() {
        let p0 = Coordinate::new(35.681, 139.766, 10.0).unwrap();
        let p1 = Coordinate::new(35.682, 139.767, 10.0).unwrap();
        let p2 = Coordinate::new(35.683, 139.766, 10.0).unwrap();
        let tube = Tube::new(vec![p0, p1, p2], 5.0).unwrap();
        insta::assert_debug_snapshot!(sorted_ids(&tube, 18));
    }

    /// 高度方向に折れ曲がったチューブ（半径5m）を変換する
    #[test]
    fn vertically_bent_tube_at_z18() {
        let p0 = Coordinate::new(35.681, 139.766, 0.0).unwrap();
        let p1 = Coordinate::new(35.682, 139.766, 0.0).unwrap();
        let p2 = Coordinate::new(35.682, 139.766, 32.0).unwrap();
        let tube = Tube::new(vec![p0, p1, p2], 5.0).unwrap();
        insta::assert_debug_snapshot!(sorted_ids(&tube, 18));
    }

    /// 3セグメントの折れ曲がりチューブ（半径5m）を変換する
    #[test]
    fn three_segment_tube_at_z18() {
        let p0 = Coordinate::new(35.681, 139.766, 10.0).unwrap();
        let p1 = Coordinate::new(35.682, 139.767, 10.0).unwrap();
        let p2 = Coordinate::new(35.683, 139.767, 10.0).unwrap();
        let p3 = Coordinate::new(35.683, 139.766, 10.0).unwrap();
        let tube = Tube::new(vec![p0, p1, p2, p3], 5.0).unwrap();
        insta::assert_debug_snapshot!(sorted_ids(&tube, 18));
    }

    /// 半径が 0 またはほぼ 0 のチューブは、各頂点と各区間の線分が覆う空間IDの和集合を返す
    #[test]
    fn zero_radius_tube_matches_polyline() {
        use crate::{Line, Point};
        use hashbrown::HashSet;

        let p0 = Coordinate::new(35.681236, 139.767125, 10.5).unwrap();
        let p1 = Coordinate::new(35.6815, 139.7675, 20.5).unwrap();
        let p2 = Coordinate::new(35.6818, 139.767125, 10.5).unwrap();
        // 同じ点が続く場合も含める
        let points = vec![p0, p1, p1, p2];
        for radius in [0.0, 1e-9, 5e-7] {
            let tube = Tube::new(points.clone(), radius).unwrap();
            for z in [18u8, 25] {
                let mut expected = HashSet::new();
                for p in &points {
                    expected.insert(p.single_id(z).unwrap());
                }
                for pair in points.windows(2) {
                    expected.extend(Line::new([pair[0], pair[1]]).cover_single_ids(z).unwrap());
                }
                let ids: HashSet<_> = tube.cover_single_ids(z).unwrap().collect();
                assert_eq!(ids, expected, "z={z}, radius={radius}");
            }
        }
    }
}

mod validation {
    use crate::{Coordinate, Error, GeometryError, Tube};

    /// 半径は 0 を含む非負の値を受け付け、負の値と NaN は弾く
    #[test]
    fn accepts_non_negative_radius() {
        let points = vec![
            Coordinate::new(35.681, 139.766, 10.0).unwrap(),
            Coordinate::new(35.682, 139.767, 10.0).unwrap(),
        ];
        for radius in [0.0, -0.0, 1e-9, 5.0] {
            assert!(Tube::new(points.clone(), radius).is_ok(), "radius={radius}");
        }
        for radius in [-1e-9, -5.0, f64::NAN] {
            assert!(
                matches!(
                    Tube::new(points.clone(), radius),
                    Err(Error::Geometry(GeometryError::RadiusNegative { .. }))
                ),
                "radius={radius}"
            );
        }
    }

    /// 中心線の点が空の場合は弾き、1 点以上なら受け付ける
    #[test]
    fn rejects_empty_points() {
        assert_eq!(
            Tube::new(vec![], 5.0).unwrap_err(),
            Error::Geometry(GeometryError::TubeTooFewPoints { count: 0 })
        );
        let p = Coordinate::new(35.681, 139.766, 10.0).unwrap();
        assert!(Tube::new(vec![p], 5.0).is_ok());
    }

    /// 1 点だけのチューブは、その点を中心とする球と同じ空間IDを返す
    #[test]
    fn single_point_tube_matches_sphere() {
        use crate::{CoverSingleIds, Sphere};
        use hashbrown::HashSet;

        let p = Coordinate::new(35.681, 139.766, 10.0).unwrap();
        for z in [18u8, 25] {
            let tube: HashSet<_> = Tube::new(vec![p], 5.0)
                .unwrap()
                .cover_single_ids(z)
                .unwrap()
                .collect();
            let sphere: HashSet<_> = Sphere::new(p, 5.0)
                .unwrap()
                .cover_single_ids(z)
                .unwrap()
                .collect();
            assert_eq!(tube, sphere, "z={z}");
        }
    }
}
