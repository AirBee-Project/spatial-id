use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

use super::super::test::{city_model, sorted_ids};
use super::super::tran::test::road;
use super::{
    AreaClassificationType, BldgClass, BldgFile, BldgShape, BldgUsage, BuildingStructureType,
    DistrictsAndZonesType, FireproofStructureType, LandUseType, Lod1HeightType, LodType, RoofType,
    UrbanPlanType,
};
use crate::{CoverRangeIds, CoverSingleIds, SingleId, SpatialIdSet};

/// 緯度 `lat`、経度 139.0 付近の、底面が約 5 m 四方で高さ `h` の直方体の 6 面。
fn box_faces(lat: f64, h: f64) -> String {
    let (a, b) = (lat, lat + 0.00005);
    let (c, d) = (139.0, 139.00005);
    let ring = |pts: [(f64, f64, f64); 4]| {
        let mut s = String::from("<gml:Polygon><gml:exterior><gml:LinearRing><gml:posList>");
        for (la, lo, al) in pts.iter().chain(core::iter::once(&pts[0])) {
            s += &format!("{la} {lo} {al} ");
        }
        s + "</gml:posList></gml:LinearRing></gml:exterior></gml:Polygon>"
    };
    let faces = [
        [(a, c, 0.0), (a, d, 0.0), (b, d, 0.0), (b, c, 0.0)],
        [(a, c, h), (b, c, h), (b, d, h), (a, d, h)],
        [(a, c, 0.0), (b, c, 0.0), (b, c, h), (a, c, h)],
        [(a, d, 0.0), (a, d, h), (b, d, h), (b, d, 0.0)],
        [(a, c, 0.0), (a, c, h), (a, d, h), (a, d, 0.0)],
        [(b, c, 0.0), (b, d, 0.0), (b, d, h), (b, c, h)],
    ];
    faces.into_iter().map(ring).collect()
}

/// 直方体の 1 面だけ。閉じた立体にならない。
fn open_faces(lat: f64, h: f64) -> String {
    box_faces(lat, h)
        .split("</gml:Polygon>")
        .next()
        .unwrap()
        .to_owned()
        + "</gml:Polygon>"
}

fn lod2(faces: &str) -> String {
    format!(
        "<bldg:boundedBy><bldg:WallSurface><bldg:lod2MultiSurface><gml:MultiSurface>{faces}</gml:MultiSurface></bldg:lod2MultiSurface></bldg:WallSurface></bldg:boundedBy>"
    )
}

fn building(id: &str, lat: f64, lod1: &str, lod2: &str) -> String {
    format!(
        r#"<core:cityObjectMember><bldg:Building gml:id="{id}">
            <bldg:class codeSpace="x">3001</bldg:class>
            <bldg:usage codeSpace="x">411</bldg:usage>
            <bldg:roofType codeSpace="x">4</bldg:roofType>
            <bldg:measuredHeight uom="m">9.5</bldg:measuredHeight>
            <bldg:lod0FootPrint><gml:MultiSurface><gml:surfaceMember>
                <gml:Polygon><gml:exterior><gml:LinearRing><gml:posList>{lat} 139 0 {lat} 139.1 0 35.1 139.1 0 {lat} 139 0</gml:posList></gml:LinearRing></gml:exterior></gml:Polygon>
            </gml:surfaceMember></gml:MultiSurface></bldg:lod0FootPrint>
            <bldg:lod1Solid><gml:Solid><gml:exterior><gml:CompositeSurface>{lod1}</gml:CompositeSurface></gml:exterior></gml:Solid></bldg:lod1Solid>
            {lod2}
            <uro:buildingIDAttribute><uro:BuildingIDAttribute>
                <uro:buildingID>13101-bldg-1</uro:buildingID>
                <uro:prefecture codeSpace="x">13</uro:prefecture>
                <uro:city codeSpace="x">13101</uro:city>
            </uro:BuildingIDAttribute></uro:buildingIDAttribute>
            <uro:buildingDetailAttribute><uro:BuildingDetailAttribute>
                <uro:buildingStructureType codeSpace="x">603</uro:buildingStructureType>
                <uro:fireproofStructureType codeSpace="x">1001</uro:fireproofStructureType>
                <uro:urbanPlanType codeSpace="x">21</uro:urbanPlanType>
                <uro:areaClassificationType codeSpace="x">22</uro:areaClassificationType>
                <uro:landUseType codeSpace="x">211</uro:landUseType>
                <uro:districtsAndZonesType codeSpace="x">10</uro:districtsAndZonesType>
                <uro:districtsAndZonesType codeSpace="x">24</uro:districtsAndZonesType>
                <uro:districtsAndZonesType codeSpace="x">99</uro:districtsAndZonesType>
            </uro:BuildingDetailAttribute></uro:buildingDetailAttribute>
            <uro:bldgDataQualityAttribute><uro:DataQualityAttribute>
                <uro:lod1HeightType codeSpace="x">2</uro:lod1HeightType>
                <uro:lodType codeSpace="x">2.0</uro:lodType>
                <uro:lodType codeSpace="x">3.1</uro:lodType>
            </uro:DataQualityAttribute></uro:bldgDataQualityAttribute>
        </bldg:Building></core:cityObjectMember>"#
    )
}

#[test]
fn bldg_reads_attributes_and_lod1_solid() {
    let file: BldgFile = city_model(&building("b1", 35.0, &box_faces(35.0, 10.0), ""))
        .parse()
        .unwrap();

    assert_eq!(file.buildings.len(), 1);
    let attribute = &file.buildings[0].attribute;
    assert_eq!(attribute.gml_id(), Some("b1"));
    assert_eq!(attribute.class(), Some(BldgClass::OrdinaryBuilding));
    assert_eq!(attribute.usage(), Some(BldgUsage::Residential));
    assert_eq!(attribute.roof_type(), Some(RoofType::Flat));
    assert_eq!(
        attribute.structure_type(),
        Some(BuildingStructureType::ReinforcedConcrete)
    );
    assert_eq!(
        attribute.fireproof_structure_type(),
        Some(FireproofStructureType::Fireproof)
    );
    assert_eq!(
        attribute.urban_plan_type(),
        Some(UrbanPlanType::UrbanPlanningArea)
    );
    assert_eq!(
        attribute.area_classification_type(),
        Some(AreaClassificationType::UrbanizationPromotionArea)
    );
    assert_eq!(
        attribute.land_use_type(),
        Some(LandUseType::ResidentialLand)
    );
    assert_eq!(
        attribute.districts_and_zones_types().collect::<Vec<_>>(),
        [
            DistrictsAndZonesType::Commercial,
            DistrictsAndZonesType::FirePreventionDistrict,
        ]
    );
    assert_eq!(attribute.measured_height(), Some(9.5));
    assert_eq!(attribute.building_id(), Some("13101-bldg-1"));
    assert_eq!(attribute.prefecture_code(), Some("13"));
    assert_eq!(attribute.city_code(), Some("13101"));
    assert_eq!(
        attribute.lod1_height_type(),
        Some(Lod1HeightType::PointCloudMedian)
    );
    assert_eq!(
        attribute.lod_types().collect::<Vec<_>>(),
        [LodType::Lod2_0, LodType::Lod3_1]
    );
    assert!(matches!(file.buildings[0].shape, BldgShape::Solid(_)));
    assert!(file.cover_single_ids(24).unwrap().next().is_some());
}

#[test]
fn bldg_falls_back_to_lod1_when_lod2_is_open() {
    let lod1_only: BldgFile = city_model(&building("b1", 35.0, &box_faces(35.0, 10.0), ""))
        .parse()
        .unwrap();
    let with_open_lod2: BldgFile = city_model(&building(
        "b1",
        35.0,
        &box_faces(35.0, 10.0),
        &lod2(&open_faces(35.0, 20.0)),
    ))
    .parse()
    .unwrap();

    assert_eq!(
        sorted_ids(with_open_lod2.cover_single_ids(24).unwrap()),
        sorted_ids(lod1_only.cover_single_ids(24).unwrap())
    );
}

#[test]
fn bldg_covers_surfaces_when_no_lod_is_closed() {
    let file: BldgFile = city_model(&building(
        "open",
        35.0,
        &open_faces(35.0, 10.0),
        &lod2(&open_faces(35.0, 20.0)),
    ))
    .parse()
    .unwrap();

    // 最も高い LOD（LOD2）の面だけが残る。
    let BldgShape::Surfaces(surfaces) = &file.buildings[0].shape else {
        panic!("closed solid was not expected");
    };
    assert_eq!(surfaces.len(), 1);
    let single = sorted_ids(file.cover_single_ids(24).unwrap());
    assert!(!single.is_empty());
    let range = sorted_ids(
        file.cover_range_ids(24)
            .unwrap()
            .flat_map(|r| r.single_ids().collect::<Vec<_>>()),
    );
    assert_eq!(range, single);
}

#[test]
fn bldg_ignores_other_features() {
    let file: BldgFile = city_model(&road("r1", "<tran:class>市町村道</tran:class>", ""))
        .parse()
        .unwrap();
    assert!(file.buildings.is_empty());
}

#[test]
fn bldg_file_covers_every_building() {
    let file: BldgFile = city_model(
        &(building("b1", 35.0, &box_faces(35.0, 10.0), "")
            + &building("b2", 35.001, &box_faces(35.001, 30.0), "")),
    )
    .parse()
    .unwrap();

    let mut expected: Vec<(SingleId, String)> = file
        .buildings
        .iter()
        .flat_map(|b| {
            let id = b.attribute.gml_id().unwrap().to_owned();
            b.shape
                .cover_single_ids(24)
                .unwrap()
                .map(move |s| (s, id.clone()))
        })
        .collect();
    expected.sort();
    let mut actual: Vec<(SingleId, String)> = file
        .cover_single_ids_with(24, |a| a.gml_id().unwrap().to_owned())
        .unwrap()
        .collect();
    actual.sort();
    assert_eq!(actual, expected);

    // 2 棟は離れていて値が衝突しないので、各 ID の値は 1 通りに決まる。
    let map = file
        .cover_map_with(24, |a| a.gml_id().unwrap().to_owned())
        .unwrap();
    for (id, value) in &expected {
        assert!(map.get(*id).all(|(_, v)| v == value));
    }
    let covered: SpatialIdSet = map.into();
    let expected_set: SpatialIdSet = expected.iter().map(|(id, _)| *id).collect();
    assert_eq!(covered, expected_set);

    let from_ranges = sorted_ids(
        file.cover_range_ids(24)
            .unwrap()
            .flat_map(|r| r.single_ids().collect::<Vec<_>>()),
    );
    assert_eq!(
        from_ranges,
        sorted_ids(expected.into_iter().map(|(id, _)| id))
    );
}

#[test]
fn bldg_keeps_all_attributes_without_geometry() {
    let extra = r#"<gml:name>A&amp;B &#x3042;</gml:name>
        <bldg:storeysAboveGround>3</bldg:storeysAboveGround>
        <uro:largeCustomerFacilityAttribute><uro:LargeCustomerFacilityAttribute>
            <uro:class codeSpace="lcf">1</uro:class>
        </uro:LargeCustomerFacilityAttribute></uro:largeCustomerFacilityAttribute>"#;
    let xml = building("b1", 35.0, &box_faces(35.0, 10.0), "")
        .replace("<bldg:class", &format!("{extra}<bldg:class"));
    let file: BldgFile = city_model(&xml).parse().unwrap();
    let attribute = &file.buildings[0].attribute;
    let element = &attribute.element;

    assert_eq!(element.local_name(), "Building");
    assert_eq!(element.attribute("id"), Some("b1"));
    assert_eq!(element.get(&["name"]).unwrap().text, "A&B あ");
    assert_eq!(element.get(&["storeysAboveGround"]).unwrap().text, "3");
    let class = element.get(&["class"]).unwrap();
    assert_eq!(
        (class.text.as_str(), class.attribute("codeSpace")),
        ("3001", Some("x"))
    );
    // 同じローカル名の別の要素に、型付きのアクセサが上書きされない。
    assert_eq!(attribute.class(), Some(BldgClass::OrdinaryBuilding));
    assert!(element.get(&["largeCustomerFacilityAttribute"]).is_some());
    // 形状は木に入れない。
    assert!(element.get(&["lod0FootPrint"]).is_none());
    assert!(element.get(&["lod1Solid"]).is_none());
}
