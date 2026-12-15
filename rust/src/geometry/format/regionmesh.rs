use crate::{
    Coordinate, CoverRangeIds, CoverSingleIds, Error, GeometryError, Point, RangeId, SingleId,
    SpatialIdMap,
};

/// 標準地域メッシュ（JIS X 0410）を表す型。
///
/// 1次（4桁）、2次（6桁）、3次（8桁）の各メッシュと、3次メッシュを分割した
/// 2分の1（9桁）、4分の1（10桁）、8分の1（11桁）地域メッシュを扱う。
///
/// ![第3次メッシュ][regionmesh]
#[doc = doc_image!("regionmesh", "rust/docs/images/regionmesh.jpg")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegionMesh(MeshType);

impl RegionMesh {
    /// メッシュコードから [`RegionMesh`] を作成する。
    ///
    /// 分割地域メッシュの末尾の各桁は、分割した区画を 1（南西）・2（南東）・3（北西）・4（北東）で表す。
    ///
    /// # バリデーション
    /// - 桁数が 4, 6, 8, 9, 10, 11 のいずれでもない場合、[`GeometryError::RegionmeshNotExist`] を返す。
    /// - 2次メッシュの区画番号が 0–7 の範囲外の場合、[`GeometryError::RegionmeshNotExist`] を返す。
    /// - 分割の区画番号が 1–4 の範囲外の場合、[`GeometryError::RegionmeshNotExist`] を返す。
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
        let mesh = match digit {
            4 => MeshType::First(code),
            6 => MeshType::Second(code),
            8 => MeshType::Third(code),
            9 => MeshType::Half(code),
            10 => MeshType::Quarter(code),
            11 => MeshType::Eighth(code),
            _ => return Err(not_exist()),
        };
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
        Ok(Self(mesh))
    }

    /// 地域メッシュのコードを返す。
    pub fn code(&self) -> u64 {
        self.0.code()
    }

    /// メッシュの南西端と北東端の緯度経度（`[緯度, 経度]`）を返す。
    fn bounds(&self) -> ([f64; 2], [f64; 2]) {
        // 浮動小数の誤差がメッシュ境界をまたがないよう、8分の1地域メッシュの辺
        // （緯度 1/960 度、経度 1/640 度）を単位とした整数で位置を求める。
        const LAT_UNITS_PER_DEG: f64 = 960.0;
        const LON_UNITS_PER_DEG: f64 = 640.0;
        let code = self.code();
        let digit = code.ilog10() + 1;
        let first = code / 10u64.pow(digit - 4);
        let mut lat = (first / 100) * 640;
        let mut lon = (first % 100) * 640;
        let mut size = 640;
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
        let lon_of = |units: u64| 100.0 + units as f64 / LON_UNITS_PER_DEG;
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

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy, PartialOrd, Ord)]
///メッシュの種類による分岐を表す列挙型
pub(crate) enum MeshType {
    ///1次メッシュを表す
    First(u64),
    ///2次メッシュを表す
    Second(u64),
    ///3次メッシュを表す
    Third(u64),
    ///2分の1地域メッシュを表す
    Half(u64),
    ///4分の1地域メッシュを表す
    Quarter(u64),
    ///8分の1地域メッシュを表す
    Eighth(u64),
}

impl MeshType {
    pub fn code(&self) -> u64 {
        match *self {
            MeshType::First(code)
            | MeshType::Second(code)
            | MeshType::Third(code)
            | MeshType::Half(code)
            | MeshType::Quarter(code)
            | MeshType::Eighth(code) => code,
        }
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

    const LAT_EIGHTH: f64 = 1.0 / 960.0;
    const LON_EIGHTH: f64 = 1.0 / 640.0;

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

    /// 分割した4区画が親メッシュの範囲に収まり四隅を埋める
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
        }
    }

    /// 存在しないメッシュコードを拒否する
    #[test]
    fn rejects_invalid_codes() {
        for code in [
            533_946_110u64,
            533_946_115,
            53_394_611_105,
            533_946_111_111,
            5339461,
            533986,
            533_986_111,
        ] {
            assert!(RegionMesh::new(code).is_err(), "{code}");
        }
    }
}
