use crate::{
    Coordinate, CoverRangeIds, CoverSingleIds, Error, GeometryError, Point, RangeId, SingleId,
    SpatialIdMap,
};

// 1次メッシュの辺の長さを、8分の1地域メッシュの辺を単位として表した値。
// 1次→2次（1/8）→3次（1/10）→分割3段（1/2 ずつ）で 8·10·2·2·2 = 640。
const UNITS_PER_FIRST_MESH: u64 = 640;
// 1次メッシュは緯度 2/3 度・経度 1 度なので、度あたりの単位数は緯度側が 1.5 倍になる。
const LAT_UNITS_PER_DEG: f64 = UNITS_PER_FIRST_MESH as f64 * 1.5;
const LON_UNITS_PER_DEG: f64 = UNITS_PER_FIRST_MESH as f64;
// 1次メッシュは経度基準を 100° としているため、経度原点を 100° 東にずらして単位換算する。
const LON_DEG_OFFSET: f64 = 100.0;

/// 標準地域メッシュ（JIS X 0410）を表す型。
///
/// 1次（4桁）、2次（6桁）、3次（8桁）の各メッシュと、3次メッシュを分割した
/// 2分の1（9桁）、4分の1（10桁）、8分の1（11桁）地域メッシュを扱う。
/// 5倍地域メッシュや2倍地域メッシュといった統合系メッシュはサポート対象外で、
/// [`RegionMesh::new`] に渡すと [`GeometryError::RegionmeshNotExist`] を返す。
///
/// # 先頭 0 の扱い
/// 入力は `u64` なので、緯度番号が 1 桁（00–09）のコードはそのままでは桁数判定を通らず
/// エラーになる。JIS X 0410 の緯度番号 30–68 すなわち日本国内では問題にならない。
///
/// ![第3次メッシュ][regionmesh]
#[doc = doc_image!("regionmesh", "rust/docs/images/regionmesh.jpg")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegionMesh(u64);

impl RegionMesh {
    /// メッシュコードから [`RegionMesh`] を作成する。
    ///
    /// 分割地域メッシュの末尾の各桁は、分割した区画を 1（南西）・2（南東）・3（北西）・4（北東）で表す。
    ///
    /// # バリデーション
    /// - 桁数が 4, 6, 8, 9, 10, 11 のいずれでもない場合、[`GeometryError::RegionmeshNotExist`] を返す。
    /// - 1次メッシュの経度番号が 80 以上（北東端の経度が 180° を超える）の場合、[`GeometryError::RegionmeshNotExist`] を返す。
    /// - 桁数が 6 以上で、2次メッシュの区画番号が 0–7 の範囲外の場合、[`GeometryError::RegionmeshNotExist`] を返す。
    /// - 桁数が 9 以上で、分割の区画番号が 1–4 の範囲外の場合、[`GeometryError::RegionmeshNotExist`] を返す。
    ///
    /// # 動作例
    /// 東京駅付近の8分の1地域メッシュ:
    /// ```
    /// # use spatial_id::geometry::format::RegionMesh;
    /// let mesh = RegionMesh::new(53_394_611_111).unwrap();
    /// assert_eq!(mesh.code(), 53_394_611_111);
    /// assert!(RegionMesh::new(533_946_115).is_err());
    /// ```
    pub fn new(code: u64) -> Result<Self, Error> {
        let not_exist = || -> Error { GeometryError::RegionmeshNotExist { index: code }.into() };
        let digit = if code == 0 { 1 } else { code.ilog10() + 1 };
        if !matches!(digit, 4 | 6 | 8 | 9 | 10 | 11) {
            return Err(not_exist());
        }
        let first = code / 10u64.pow(digit - 4);
        if first % 100 > 79 {
            return Err(not_exist());
        }
        if digit >= 6 {
            let second = code / 10u64.pow(digit - 6);
            if (second % 100) / 10 > 7 || second % 10 > 7 {
                return Err(not_exist());
            }
        }
        let mut divisions = code;
        for _ in 8..digit {
            if !(1..=4).contains(&(divisions % 10)) {
                return Err(not_exist());
            }
            divisions /= 10;
        }
        Ok(Self(code))
    }

    /// 地域メッシュのコードを返す。
    pub fn code(&self) -> u64 {
        self.0
    }

    /// メッシュの南西端と北東端の緯度経度（`[緯度, 経度]`）を返す。
    fn bounds(&self) -> ([f64; 2], [f64; 2]) {
        // 8分の1地域メッシュの辺を単位とした整数で位置を求め、最後に度へ換算する。
        // ここでは 1/120·1/80·1/8 … のような分数の加算を避けることで累積誤差を抑える。
        // 最終的な度への換算では IEEE 754 の丸めが入るため、境界値が常に厳密になるわけではない。
        let code = self.0;
        let digit = code.ilog10() + 1;
        let first = code / 10u64.pow(digit - 4);
        let mut lat = (first / 100) * UNITS_PER_FIRST_MESH;
        let mut lon = (first % 100) * UNITS_PER_FIRST_MESH;
        let mut size = UNITS_PER_FIRST_MESH;
        if digit >= 6 {
            let second = code / 10u64.pow(digit - 6);
            size /= 8;
            lat += (second % 100) / 10 * size;
            lon += second % 10 * size;
        }
        if digit >= 8 {
            let third = code / 10u64.pow(digit - 8);
            size /= 10;
            lat += (third % 100) / 10 * size;
            lon += third % 10 * size;
        }
        for place in (0..digit.saturating_sub(8)).rev() {
            let quadrant = (code / 10u64.pow(place)) % 10 - 1;
            size /= 2;
            lat += quadrant / 2 * size;
            lon += quadrant % 2 * size;
        }
        let lat_of = |units: u64| units as f64 / LAT_UNITS_PER_DEG;
        let lon_of = |units: u64| LON_DEG_OFFSET + units as f64 / LON_UNITS_PER_DEG;
        (
            [lat_of(lat), lon_of(lon)],
            [lat_of(lat + size), lon_of(lon + size)],
        )
    }

    /// 複数の [`RegionMesh`] と値のペアを、指定したズームレベル `z` で [`hashbrown::HashMap<SingleId, V>`] に変換する。
    /// 重なり合う空間領域の値は `merge_function` に従って集約・競合解消される。
    pub fn regionmesh_into_hashmap<V, I, F>(
        iter: I,
        z: impl Into<u8>,
        merge_function: F,
    ) -> Result<hashbrown::HashMap<SingleId, V>, Error>
    where
        I: IntoIterator<Item = (RegionMesh, V)>,
        V: Clone + PartialEq + Send + Sync + 'static,
        F: Fn(V, V) -> V,
    {
        let z = z.into();
        let mut aggregated = hashbrown::HashMap::<SingleId, V>::new();

        for (mesh, value) in iter {
            for single_id in mesh.cover_single_ids(z)? {
                aggregated
                    .entry(single_id)
                    .and_modify(|existing| {
                        *existing = merge_function(existing.clone(), value.clone());
                    })
                    .or_insert_with(|| value.clone());
            }
        }
        Ok(aggregated)
    }
}

/// 地域メッシュ（左）を、それが覆う空間ID（右）へ変換する。図はズームレベル 20 の例。
///
/// ![地域メッシュと、それが覆う空間ID][regionmesh_cover]
#[doc = doc_image!("regionmesh_cover", "rust/docs/images/regionmesh_cover.jpg")]
impl CoverSingleIds for RegionMesh {
    type Value<'a> = ();

    fn cover_single_ids_with<'a, V, F>(
        &'a self,
        z: impl Into<u8>,
        mut f: F,
    ) -> Result<impl Iterator<Item = (SingleId, V)> + 'a, Error>
    where
        V: Clone + 'a,
        F: FnMut(Self::Value<'a>) -> V + 'a,
    {
        let value = f(());
        Ok(self
            .cover_range_ids(z.into())?
            .flat_map(|r| r.single_ids())
            .map(move |id| (id, value.clone())))
    }

    fn cover_map_with<'a, V, F>(&'a self, z: impl Into<u8>, f: F) -> Result<SpatialIdMap<V>, Error>
    where
        V: PartialEq + Clone + Send + Sync + 'a,
        F: FnMut(Self::Value<'a>) -> V + 'a,
    {
        // SingleId へ展開せず RangeId のままツリーを構築して負荷を抑える。
        let mut map = SpatialIdMap::new();
        for (id, value) in self.cover_range_ids_with(z, f)? {
            map.insert(id, value);
        }
        Ok(map)
    }
}

///標準地域メッシュを覆うようにRangeIdを生成する。Fにはデフォルトで0が割り当てられている。
///
/// ![地域メッシュと、それが覆う範囲ID][regionmesh_cover_range]
#[doc = doc_image!("regionmesh_cover_range", "rust/docs/images/regionmesh_cover_range.jpg")]
impl CoverRangeIds for RegionMesh {
    fn cover_range_ids_with<'a, V, F>(
        &'a self,
        z: impl Into<u8>,
        mut f: F,
    ) -> Result<impl Iterator<Item = (RangeId, V)> + 'a, Error>
    where
        V: Clone + 'a,
        F: FnMut(Self::Value<'a>) -> V + 'a,
    {
        let value = f(());
        let z = z.into();
        let ([lat_min, lon_min], [lat_max, lon_max]) = self.bounds();
        let id1 = Coordinate::new(lat_min, lon_min, 0.0)?.single_id(z)?;
        let id2 = Coordinate::new(lat_max, lon_max, 0.0)?.single_id(z)?;
        let range_id = RangeId::new(
            z,
            [id1.f(), id2.f()],
            [id1.x(), id2.x()],
            [id1.y(), id2.y()],
        )?;

        Ok(core::iter::once((range_id, value)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAT_EIGHTH: f64 = 1.0 / LAT_UNITS_PER_DEG;
    const LON_EIGHTH: f64 = 1.0 / LON_UNITS_PER_DEG;

    fn range(code: u64, z: u8) -> RangeId {
        RegionMesh::new(code)
            .unwrap()
            .cover_range_ids(z)
            .unwrap()
            .next()
            .unwrap()
    }

    fn contains(outer: &RangeId, inner: &RangeId) -> bool {
        let within = |o: [u32; 2], i: [u32; 2]| o[0] <= i[0] && i[1] <= o[1];
        within(outer.x(), inner.x()) && within(outer.y(), inner.y())
    }

    /// 1次メッシュの北東端の経度が 180° を超えないよう整数で確認する
    #[test]
    fn first_mesh_bounds() {
        let ([lat, lon], [lat_max, lon_max]) = RegionMesh::new(5339).unwrap().bounds();
        assert!(libm::fabs(lat - 53.0 / 1.5) < 1e-12);
        assert!(libm::fabs(lon - 139.0) < 1e-12);
        assert!(libm::fabs(lat_max - (54.0 / 1.5)) < 1e-12);
        assert!(libm::fabs(lon_max - 140.0) < 1e-12);
    }

    /// 8分の1メッシュの端が3次メッシュの位置から求まる
    #[test]
    fn eighth_mesh_bounds() {
        let ([lat, lon], [lat_max, lon_max]) = RegionMesh::new(53_394_611_414).unwrap().bounds();
        let third_lat = 53.0 / 1.5 + 4.0 / 12.0 + 1.0 / 120.0;
        let third_lon = 139.0 + 6.0 / 8.0 + 1.0 / 80.0;
        assert!(libm::fabs(lat - (third_lat + 5.0 * LAT_EIGHTH)) < 1e-12);
        assert!(libm::fabs(lon - (third_lon + 5.0 * LON_EIGHTH)) < 1e-12);
        assert!(libm::fabs(lat_max - lat - LAT_EIGHTH) < 1e-12);
        assert!(libm::fabs(lon_max - lon - LON_EIGHTH) < 1e-12);
    }

    /// 分割の各段で南東と北西を取り違えても通らないよう、非対称なコードで緯度・経度のオフセットを個別に検証する
    #[test]
    fn asymmetric_division_bounds() {
        // 末尾 232（SE, NW, SE）は 1/2 で +(0,4)、1/4 で +(2,0)、1/8 で +(0,1) の 8分の1単位オフセット。
        let ([lat, lon], _) = RegionMesh::new(53_394_611_232).unwrap().bounds();
        let third_lat = 53.0 / 1.5 + 4.0 / 12.0 + 1.0 / 120.0;
        let third_lon = 139.0 + 6.0 / 8.0 + 1.0 / 80.0;
        assert!(libm::fabs(lat - (third_lat + 2.0 * LAT_EIGHTH)) < 1e-12);
        assert!(libm::fabs(lon - (third_lon + 5.0 * LON_EIGHTH)) < 1e-12);

        // 単独の南東（2）と北西（3）を比較し、座標の増減方向を個別に固定する。
        let ([se_lat, se_lon], _) = RegionMesh::new(533_946_112).unwrap().bounds();
        let ([nw_lat, nw_lon], _) = RegionMesh::new(533_946_113).unwrap().bounds();
        assert!(libm::fabs(se_lat - third_lat) < 1e-12);
        assert!(libm::fabs(se_lon - (third_lon + 4.0 * LON_EIGHTH)) < 1e-12);
        assert!(libm::fabs(nw_lat - (third_lat + 4.0 * LAT_EIGHTH)) < 1e-12);
        assert!(libm::fabs(nw_lon - third_lon) < 1e-12);
    }

    /// 3次以上のメッシュの範囲が浮動小数の旧計算と一致する
    #[test]
    fn third_mesh_matches_float_formula() {
        for code in [53394611u64, 36225700, 68404277, 3036, 533946] {
            let digit = code.ilog10() + 1;
            let n = |from: u32, len: u32| {
                ((code / 10u64.pow(digit - from - len)) % 10u64.pow(len)) as f64
            };
            let (mut lat, mut lon, mut dlat, mut dlon) =
                (n(0, 2) / 1.5, n(2, 2) + 100.0, 1.0 / 1.5, 1.0);
            if digit >= 6 {
                lat += n(4, 1) / 12.0;
                lon += n(5, 1) / 8.0;
                (dlat, dlon) = (1.0 / 12.0, 1.0 / 8.0);
            }
            if digit >= 8 {
                lat += n(6, 1) / 120.0;
                lon += n(7, 1) / 80.0;
                (dlat, dlon) = (1.0 / 120.0, 1.0 / 80.0);
            }
            let id1 = Coordinate::new(lat, lon, 0.0)
                .unwrap()
                .single_id(25)
                .unwrap();
            let id2 = Coordinate::new(lat + dlat, lon + dlon, 0.0)
                .unwrap()
                .single_id(25)
                .unwrap();
            let got = range(code, 25);
            assert_eq!(got.x(), [id1.x(), id2.x()], "{code}");
            assert_eq!(got.y(), [id2.y(), id1.y()], "{code}");
        }
    }

    /// 分割した4区画が親メッシュを覆い、隣接区画は境界タイルを共有する
    #[test]
    fn divided_meshes_tile_parent() {
        for parent in [53394611u64, 533_946_112, 5_339_461_123] {
            let outer = range(parent, 25);
            let children: Vec<RangeId> = (1..=4).map(|q| range(parent * 10 + q, 25)).collect();
            assert!(children.iter().all(|c| contains(&outer, c)), "{parent}");
            // 南西（1）は親の西端・南端、北東（4）は親の東端・北端に接する。y は北ほど小さい。
            assert_eq!(children[0].x()[0], outer.x()[0]);
            assert_eq!(children[0].y()[1], outer.y()[1]);
            assert_eq!(children[3].x()[1], outer.x()[1]);
            assert_eq!(children[3].y()[0], outer.y()[0]);
            // RangeId は NE 側コーナーの座標を含むため、兄弟は境界タイルを共有する。隙間がないことを確認する。
            assert_eq!(children[0].x()[1], children[1].x()[0], "SW↔SE {parent}");
            assert_eq!(children[2].x()[1], children[3].x()[0], "NW↔NE {parent}");
            assert_eq!(children[2].y()[1], children[0].y()[0], "NW↔SW {parent}");
            assert_eq!(children[3].y()[1], children[1].y()[0], "NE↔SE {parent}");
        }
    }

    /// code() が構築に用いたコードをそのまま返す
    #[test]
    fn code_round_trip() {
        for code in [
            5339u64,
            533946,
            53394611,
            533_946_111,
            5_339_461_111,
            53_394_611_111,
        ] {
            assert_eq!(RegionMesh::new(code).unwrap().code(), code, "{code}");
        }
    }

    /// 1次経度が境界（79）のコードは受理し、北東端はちょうど 180° に収まる
    #[test]
    fn accepts_boundary_codes() {
        let mesh = RegionMesh::new(5379).unwrap();
        let (_, [_, lon_max]) = mesh.bounds();
        assert!(libm::fabs(lon_max - 180.0) < 1e-12);
        // 境界メッシュに対して cover_range_ids が Coordinate::new エラーで落ちないことも併せて確認する。
        mesh.cover_range_ids(25).unwrap().next().unwrap();
        RegionMesh::new(53_794_477).unwrap();
        RegionMesh::new(53_794_477_444).unwrap();
    }

    /// 桁数・区画番号・経度の各不正を拒否する
    #[test]
    fn rejects_invalid_codes() {
        for code in [
            // 分割の区画番号が 1–4 外
            533_946_110u64,
            533_946_115,
            53_394_611_105,
            // 桁数が 4/6/8/9/10/11 外（0, 1, 3, 5, 7, 12 桁）
            0,
            1,
            999,
            53394,
            5339461,
            533_946_111_111,
            // 2次メッシュの区画番号が 0–7 外（緯度側と経度側の両方）
            533986,
            533968,
            533_986_111,
            533_968_111,
            // 1次メッシュの経度番号が 80 以上（北東端が 180° 超）
            5380,
            5399,
            538_011,
            7980_0000,
        ] {
            assert!(RegionMesh::new(code).is_err(), "{code}");
        }
    }
}
