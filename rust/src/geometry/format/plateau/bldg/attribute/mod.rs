mod area_classification_type;
mod class;
mod districts_and_zones_type;
mod fireproof_structure_type;
mod land_use_type;
mod lod1_height_type;
mod lod_type;
mod roof_type;
mod structure_type;
mod urban_plan_type;
mod usage;

pub use area_classification_type::AreaClassificationType;
pub use class::BldgClass;
pub use districts_and_zones_type::DistrictsAndZonesType;
pub use fireproof_structure_type::FireproofStructureType;
pub use land_use_type::LandUseType;
pub use lod_type::LodType;
pub use lod1_height_type::Lod1HeightType;
pub use roof_type::RoofType;
pub use structure_type::BuildingStructureType;
pub use urban_plan_type::UrbanPlanType;
pub use usage::BldgUsage;

use super::super::Element;
use super::super::parser::Attribute;

/// PLATEAU の建築物（`bldg:Building`）の属性。
///
/// 形状と外観を除いた建築物の要素の木を保持し、標準的な属性は型付きメソッドで取得できる。
/// 子地物（`BuildingPart`）の属性に引きずられないよう、決まった位置の要素だけから読む。
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, serde::Serialize)]
pub struct BldgAttribute {
    /// 建築物の要素の木。型付きメソッドで扱わない属性や、子地物の属性も含む。
    pub element: Element,
}

impl BldgAttribute {
    /// `gml:id` 属性。
    pub fn gml_id(&self) -> Option<&str> {
        self.element.attribute("id")
    }

    /// 建物ID（`uro:buildingIDAttribute/uro:BuildingIDAttribute/uro:buildingID`）。
    pub fn building_id(&self) -> Option<&str> {
        self.id_attr("buildingID")
    }

    /// 市区町村コード（`uro:buildingIDAttribute/uro:BuildingIDAttribute/uro:city`）。
    pub fn city_code(&self) -> Option<&str> {
        self.id_attr("city")
    }

    /// 都道府県コード（`uro:buildingIDAttribute/uro:BuildingIDAttribute/uro:prefecture`）。
    pub fn prefecture_code(&self) -> Option<&str> {
        self.id_attr("prefecture")
    }

    /// 建築物の形態による区分（`bldg:class`）。
    ///
    /// 要素がない場合や [`BldgClass`] にない標準外コードの場合は `None` を返す
    /// （生の値は [`Self::element`] から取得できる）。
    /// [`Some(BldgClass::Unknown)`](BldgClass::Unknown) は、データ側で `9999`（不明）が
    /// 明示されている場合に返る。
    pub fn class(&self) -> Option<BldgClass> {
        self.text(&["class"]).and_then(|t| t.parse().ok())
    }

    /// 建築物の主な用途（`bldg:usage`）。
    ///
    /// 要素がない場合や [`BldgUsage`] にない標準外コードの場合は `None` を返す
    /// （生の値は [`Self::element`] から取得できる）。
    /// [`Some(BldgUsage::Unknown)`](BldgUsage::Unknown) は、データ側で `461`（不明）が
    /// 明示されている場合に返る。
    pub fn usage(&self) -> Option<BldgUsage> {
        self.text(&["usage"]).and_then(|t| t.parse().ok())
    }

    /// 建築物の屋根の種別（`bldg:roofType`）。
    ///
    /// 要素がない場合や [`RoofType`] にない標準外コードの場合は `None` を返す
    /// （生の値は [`Self::element`] から取得できる）。
    /// [`Some(RoofType::Unknown)`](RoofType::Unknown) は、データ側で `9020`（不明）が
    /// 明示されている場合に返る。
    pub fn roof_type(&self) -> Option<RoofType> {
        self.text(&["roofType"]).and_then(|t| t.parse().ok())
    }

    /// 建築物の構造種別（`uro:buildingDetailAttribute/uro:BuildingDetailAttribute/uro:buildingStructureType`）。
    ///
    /// 要素がない場合や [`BuildingStructureType`] にない標準外コードの場合は `None` を返す
    /// （生の値は [`Self::element`] から取得できる）。
    /// [`Some(BuildingStructureType::Unknown)`](BuildingStructureType::Unknown) は、データ側で `611`（不明）が
    /// 明示されている場合に返る。
    pub fn structure_type(&self) -> Option<BuildingStructureType> {
        self.detail_attr("buildingStructureType")
            .and_then(|t| t.parse().ok())
    }

    /// 建築物の耐火構造区分（`uro:buildingDetailAttribute/uro:BuildingDetailAttribute/uro:fireproofStructureType`）。
    ///
    /// 要素がない場合や [`FireproofStructureType`] にない標準外コードの場合は `None` を返す
    /// （生の値は [`Self::element`] から取得できる）。
    /// [`Some(FireproofStructureType::Unknown)`](FireproofStructureType::Unknown) は、データ側で `1011`（不明）が
    /// 明示されている場合に返る。
    pub fn fireproof_structure_type(&self) -> Option<FireproofStructureType> {
        self.detail_attr("fireproofStructureType")
            .and_then(|t| t.parse().ok())
    }

    /// 都市計画区域の区分（`uro:buildingDetailAttribute/uro:BuildingDetailAttribute/uro:urbanPlanType`）。
    ///
    /// 要素がない場合や [`UrbanPlanType`] にない標準外コードの場合は `None` を返す
    /// （生の値は [`Self::element`] から取得できる）。
    pub fn urban_plan_type(&self) -> Option<UrbanPlanType> {
        self.detail_attr("urbanPlanType")
            .and_then(|t| t.parse().ok())
    }

    /// 区域区分（`uro:buildingDetailAttribute/uro:BuildingDetailAttribute/uro:areaClassificationType`）。
    ///
    /// 要素がない場合や [`AreaClassificationType`] にない標準外コードの場合は `None` を返す
    /// （生の値は [`Self::element`] から取得できる）。
    pub fn area_classification_type(&self) -> Option<AreaClassificationType> {
        self.detail_attr("areaClassificationType")
            .and_then(|t| t.parse().ok())
    }

    /// 土地利用区分（`uro:buildingDetailAttribute/uro:BuildingDetailAttribute/uro:landUseType`）。
    ///
    /// 要素がない場合や [`LandUseType`] にない標準外コードの場合は `None` を返す
    /// （生の値は [`Self::element`] から取得できる）。
    /// [`Some(LandUseType::Unknown)`](LandUseType::Unknown) は、データ側で `231`（不明）が
    /// 明示されている場合に返る。
    pub fn land_use_type(&self) -> Option<LandUseType> {
        self.detail_attr("landUseType").and_then(|t| t.parse().ok())
    }

    /// 地域地区の区分（`uro:buildingDetailAttribute/uro:BuildingDetailAttribute/uro:districtsAndZonesType`）。
    ///
    /// 複数の地域地区が重複指定されることがあるためイテレータで返す。
    /// [`DistrictsAndZonesType`] にない標準外コードはスキップされる
    /// （生の値は [`Self::element`] から取得できる）。
    pub fn districts_and_zones_types(&self) -> impl Iterator<Item = DistrictsAndZonesType> + '_ {
        self.element
            .get(&["buildingDetailAttribute", "BuildingDetailAttribute"])
            .into_iter()
            .flat_map(|detail| detail.children.iter())
            .filter(|c| c.local_name() == "districtsAndZonesType")
            .filter_map(|c| c.text.parse().ok())
    }

    /// 計測高さ（`bldg:measuredHeight`、単位: m）。
    pub fn measured_height(&self) -> Option<f64> {
        self.text(&["measuredHeight"]).and_then(|t| t.parse().ok())
    }

    /// LOD1 の高さの取得方法（`uro:lod1HeightType`）。
    ///
    /// 要素がない場合や [`Lod1HeightType`] にない標準外コードの場合は `None` を返す
    /// （生の値は [`Self::element`] から取得できる）。
    pub fn lod1_height_type(&self) -> Option<Lod1HeightType> {
        self.quality_element()
            .and_then(|q| q.get(&["lod1HeightType"]))
            .and_then(|e| e.text.parse().ok())
    }

    /// 建築物モデルの LOD 詳細区分（`uro:lodType`）。
    ///
    /// 複数指定されることがあるためイテレータで返す。
    /// [`LodType`] にない標準外コードはスキップされる
    /// （生の値は [`Self::element`] から取得できる）。
    pub fn lod_types(&self) -> impl Iterator<Item = LodType> + '_ {
        self.quality_element()
            .into_iter()
            .flat_map(|q| q.children.iter())
            .filter(|c| c.local_name() == "lodType")
            .filter_map(|c| c.text.parse().ok())
    }

    fn text(&self, path: &[&str]) -> Option<&str> {
        self.element.get(path).map(|e| e.text.as_str())
    }

    fn id_attr(&self, name: &str) -> Option<&str> {
        self.text(&["buildingIDAttribute", "BuildingIDAttribute", name])
    }

    fn detail_attr(&self, name: &str) -> Option<&str> {
        self.text(&["buildingDetailAttribute", "BuildingDetailAttribute", name])
    }

    fn quality_element(&self) -> Option<&Element> {
        // i-UR のバージョンで、品質属性を囲む要素の名前が違う。
        self.element
            .get(&[
                "buildingDataQualityAttribute",
                "BuildingDataQualityAttribute",
            ])
            .or_else(|| {
                self.element
                    .get(&["bldgDataQualityAttribute", "DataQualityAttribute"])
            })
    }
}

impl Attribute for BldgAttribute {
    const FEATURES: &'static [&'static str] = &["Building"];
}

impl From<Element> for BldgAttribute {
    fn from(element: Element) -> Self {
        Self { element }
    }
}
