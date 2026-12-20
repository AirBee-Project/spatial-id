mod class;
mod function;
mod lod_type;
mod railway_function;
mod section_type;
mod square_function;
mod track_function;
mod usage;
mod width_type;

pub use class::TranClass;
pub use function::TranFunction;
pub use lod_type::RoadLodType;
pub use railway_function::RailwayFunction;
pub use section_type::RoadSectionType;
pub use square_function::SquareFunction;
pub use track_function::TrackFunction;
pub use usage::TranUsage;
pub use width_type::RoadWidthType;

use super::super::Element;
use super::super::parser::Attribute;

/// PLATEAU の交通（`Road`・`Railway`・`Square`・`Track`）の属性。
///
/// 形状と外観を除いた地物の要素の木を保持し、標準的な属性は型付きメソッドで取得できる。
/// 子地物（`TrafficArea` など）の属性に引きずられないよう、決まった位置の要素だけから読む。
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, serde::Serialize)]
pub struct TranAttribute {
    /// 地物の要素の木。型付きメソッドで扱わない属性や、`TrafficArea` などの子地物の属性も含む。
    pub element: Element,
}

impl TranAttribute {
    /// `gml:id` 属性。
    pub fn gml_id(&self) -> Option<&str> {
        self.element.attribute("id")
    }

    /// 交通施設の名称（`gml:name`）。
    pub fn name(&self) -> Option<&str> {
        self.text(&["name"])
    }

    /// データの作成日（`core:creationDate`、`YYYY-MM-DD` 形式）。
    pub fn creation_date(&self) -> Option<&str> {
        self.text(&["creationDate"])
    }

    /// 交通施設の区分（`tran:class`）。
    ///
    /// 要素がない場合や [`TranClass`] にない標準外コードの場合は `None` を返す
    /// （生の値は [`Self::element`] から取得できる）。
    pub fn class(&self) -> Option<TranClass> {
        self.text(&["class"]).and_then(|t| t.parse().ok())
    }

    /// 道路の種別（`tran:Road` 直下の `tran:function`）。
    ///
    /// 地物が `Road` 以外の場合、要素がない場合、または [`TranFunction`] にない標準外コードの場合は
    /// `None` を返す（生の値は [`Self::element`] から取得できる）。
    /// [`Some(TranFunction::Unknown)`](TranFunction::Unknown) は、データ側で `9020`（不明）が
    /// 明示されている場合に返る。
    pub fn function(&self) -> Option<TranFunction> {
        self.is_road()
            .then(|| self.text(&["function"]))
            .flatten()
            .and_then(|t| t.parse().ok())
    }

    /// 鉄道の種別（`tran:Railway` 直下の `tran:function`）。
    ///
    /// 地物が `Railway` 以外の場合、要素がない場合、または [`RailwayFunction`] にない標準外コードの場合は
    /// `None` を返す（生の値は [`Self::element`] から取得できる）。
    pub fn railway_function(&self) -> Option<RailwayFunction> {
        self.is_feature("Railway")
            .then(|| self.text(&["function"]))
            .flatten()
            .and_then(|t| t.parse().ok())
    }

    /// 広場の種別（`tran:Square` 直下の `tran:function`）。
    ///
    /// 地物が `Square` 以外の場合、要素がない場合、または [`SquareFunction`] にない標準外コードの場合は
    /// `None` を返す（生の値は [`Self::element`] から取得できる）。
    pub fn square_function(&self) -> Option<SquareFunction> {
        self.is_feature("Square")
            .then(|| self.text(&["function"]))
            .flatten()
            .and_then(|t| t.parse().ok())
    }

    /// 徒歩道の種別（`tran:Track` 直下の `tran:function`）。
    ///
    /// 地物が `Track` 以外の場合、要素がない場合、または [`TrackFunction`] にない標準外コードの場合は
    /// `None` を返す（生の値は [`Self::element`] から取得できる）。
    pub fn track_function(&self) -> Option<TrackFunction> {
        self.is_feature("Track")
            .then(|| self.text(&["function"]))
            .flatten()
            .and_then(|t| t.parse().ok())
    }

    /// 道路の用途（`tran:Road` 直下の `tran:usage`）。
    ///
    /// 複数指定されることがあるためイテレータで返す。
    /// 地物が `Road` 以外の場合や [`TranUsage`] にない標準外コードはスキップされる
    /// （生の値は [`Self::element`] から取得できる）。
    pub fn usages(&self) -> impl Iterator<Item = TranUsage> + '_ {
        self.is_road()
            .then_some(self.element.children.iter())
            .into_iter()
            .flatten()
            .filter(|c| c.local_name() == "usage")
            .filter_map(|c| c.text.parse().ok())
    }

    /// 道路の区間区分（`uro:roadStructureAttribute/uro:RoadStructureAttribute/uro:sectionType`）。
    ///
    /// 要素がない場合や [`RoadSectionType`] にない標準外コードの場合は `None` を返す
    /// （生の値は [`Self::element`] から取得できる）。
    pub fn section_type(&self) -> Option<RoadSectionType> {
        self.structure_attr("sectionType")
            .and_then(|t| t.parse().ok())
    }

    /// 道路の幅員区分（`uro:roadStructureAttribute/uro:RoadStructureAttribute/uro:widthType`）。
    ///
    /// 要素がない場合や [`RoadWidthType`] にない標準外コードの場合は `None` を返す
    /// （生の値は [`Self::element`] から取得できる）。
    pub fn width_type(&self) -> Option<RoadWidthType> {
        self.structure_attr("widthType")
            .and_then(|t| t.parse().ok())
    }

    /// 道路の幅員（`uro:roadStructureAttribute/uro:RoadStructureAttribute/uro:width`、単位: m）。
    pub fn width(&self) -> Option<f64> {
        self.structure_attr("width").and_then(|t| t.parse().ok())
    }

    /// 道路の上下線合計の車線数（`uro:roadStructureAttribute/uro:RoadStructureAttribute/uro:numberOfLanes`）。
    pub fn number_of_lanes(&self) -> Option<u32> {
        self.structure_attr("numberOfLanes")
            .and_then(|t| t.parse().ok())
    }

    /// 道路モデルの LOD 詳細区分（`uro:lodType`）。
    ///
    /// 複数指定されることがあるためイテレータで返す。
    /// [`RoadLodType`] にない標準外コードはスキップされる
    /// （生の値は [`Self::element`] から取得できる）。
    pub fn lod_types(&self) -> impl Iterator<Item = RoadLodType> + '_ {
        self.quality_element()
            .into_iter()
            .flat_map(|q| q.children.iter())
            .filter(|c| c.local_name() == "lodType")
            .filter_map(|c| c.text.parse().ok())
    }

    fn is_road(&self) -> bool {
        self.is_feature("Road")
    }

    fn is_feature(&self, name: &str) -> bool {
        self.element.local_name() == name
    }

    fn text(&self, path: &[&str]) -> Option<&str> {
        self.element.get(path).map(|e| e.text.as_str())
    }

    fn structure_attr(&self, name: &str) -> Option<&str> {
        self.text(&["roadStructureAttribute", "RoadStructureAttribute", name])
    }

    fn quality_element(&self) -> Option<&Element> {
        // i-UR のバージョンで、品質属性を囲む要素の名前が違う。
        self.element
            .get(&["tranDataQualityAttribute", "DataQualityAttribute"])
            .or_else(|| {
                self.element
                    .get(&["roadDataQualityAttribute", "RoadDataQualityAttribute"])
            })
    }
}

impl Attribute for TranAttribute {
    const FEATURES: &'static [&'static str] = &["Road", "Railway", "Square", "Track"];
}

impl From<Element> for TranAttribute {
    fn from(element: Element) -> Self {
        Self { element }
    }
}
