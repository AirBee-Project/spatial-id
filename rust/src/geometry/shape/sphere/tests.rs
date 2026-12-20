use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::{Coordinate, CoverSingleIds, Sphere};

fn sorted_ids(sphere: &Sphere, z: u8) -> Vec<String> {
    let mut ids: Vec<String> = sphere
        .cover_single_ids(z)
        .unwrap()
        .map(|id| id.to_string())
        .collect();
    ids.sort();
    ids
}

mod cover_single_ids {
    use super::*;

    /// 小さな球体（半径30m）を変換する
    #[test]
    fn small_sphere_radius_30m_at_z20() {
        let center = Coordinate::new(35.681, 139.766, 10.0).unwrap();
        let sphere = Sphere::new(center, 30.0).unwrap();
        insta::assert_debug_snapshot!(sorted_ids(&sphere, 20));
    }

    /// 中程度の球体（半径100m）を変換する
    #[test]
    fn medium_sphere_radius_100m_at_z18() {
        let center = Coordinate::new(35.681, 139.766, 50.0).unwrap();
        let sphere = Sphere::new(center, 100.0).unwrap();
        insta::assert_debug_snapshot!(sorted_ids(&sphere, 18));
    }

    /// 地表付近のゼロ高度における球体を変換する
    #[test]
    fn sphere_at_ground_level_at_z20() {
        let center = Coordinate::new(35.681, 139.766, 0.0).unwrap();
        let sphere = Sphere::new(center, 30.0).unwrap();
        insta::assert_debug_snapshot!(sorted_ids(&sphere, 20));
    }

    /// 半径が 0 またはごく小さい球は、中心が境界上にあっても中心が属する空間IDを必ず含む。
    /// 半径が許容誤差未満なら、その空間IDだけを返す。
    #[test]
    fn tiny_sphere_contains_center_voxel() {
        use crate::Point;

        let interior = Coordinate::new(35.681236, 139.767125, 10.5).unwrap();
        let on_boundaries = [
            // 高度 0m は f 方向の境界
            Coordinate::new(35.681236, 139.767125, 0.0).unwrap(),
            // 高度 10m は z=25 で f 方向の境界
            Coordinate::new(35.681236, 139.767125, 10.0).unwrap(),
        ];
        for z in [18u8, 25] {
            for radius in [0.0, 1e-12, 1e-9, 1e-6] {
                let ids: Vec<_> = Sphere::new(interior, radius)
                    .unwrap()
                    .cover_single_ids(z)
                    .unwrap()
                    .collect();
                assert_eq!(
                    ids,
                    [interior.single_id(z).unwrap()],
                    "z={z}, radius={radius}"
                );

                for center in on_boundaries {
                    let ids: Vec<_> = Sphere::new(center, radius)
                        .unwrap()
                        .cover_single_ids(z)
                        .unwrap()
                        .collect();
                    if radius < 1e-6 {
                        // 許容誤差未満の球は点とみなすので、境界の反対側の空間IDは含まない
                        assert_eq!(
                            ids,
                            [center.single_id(z).unwrap()],
                            "z={z}, radius={radius}, center={center:?}"
                        );
                    } else {
                        assert!(
                            ids.contains(&center.single_id(z).unwrap()),
                            "z={z}, radius={radius}, center={center:?}, ids={ids:?}"
                        );
                    }
                }
            }
        }
    }
}

mod validation {
    use crate::{Coordinate, Error, GeometryError, Sphere};

    /// 半径は 0 を含む非負の値を受け付け、負の値と NaN は弾く
    #[test]
    fn accepts_non_negative_radius() {
        let center = Coordinate::new(35.681, 139.766, 10.0).unwrap();
        for radius in [0.0, -0.0, 1e-9, 30.0] {
            assert!(Sphere::new(center, radius).is_ok(), "radius={radius}");
        }
        for radius in [-1e-9, -30.0, f64::NAN] {
            assert!(
                matches!(
                    Sphere::new(center, radius),
                    Err(Error::Geometry(GeometryError::RadiusNegative { .. }))
                ),
                "radius={radius}"
            );
        }
    }
}
