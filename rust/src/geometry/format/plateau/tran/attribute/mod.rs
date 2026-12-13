mod class;

pub use class::TranClass;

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

    /// 交通施設の区分（`tran:class`）。
    ///
    /// 要素がない場合や [`TranClass`] にない標準外コードの場合は `None` を返す
    /// （生の値は [`Self::element`] から取得できる）。
    pub fn class(&self) -> Option<TranClass> {
        self.text(&["class"]).and_then(|t| t.parse().ok())
    }

    fn text(&self, path: &[&str]) -> Option<&str> {
        self.element.get(path).map(|e| e.text.as_str())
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
