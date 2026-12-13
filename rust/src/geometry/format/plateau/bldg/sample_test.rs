//! 過去に不具合が出た建築物の実データ（`assets/plateau/bldg`）のスナップショット。

use alloc::vec::Vec;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use hashbrown::HashSet;
use insta::glob;

use super::super::test::{counts_snapshot, ids_snapshot};
use super::{BldgAttribute as Attribute, BldgClass, BldgFile, BldgUsage, Lod1HeightType};
use crate::{CoverRangeIds, CoverSingleIds, SingleId};

const Z: u8 = 23;

/// 型付きアクセサの値をまとめたスナップショット用の構造体。
#[derive(Debug)]
#[allow(dead_code)]
struct BldgAttribute<'a> {
    gml_id: Option<&'a str>,
    building_id: Option<&'a str>,
    city_code: Option<&'a str>,
    prefecture_code: Option<&'a str>,
    class: Option<BldgClass>,
    usage: Option<BldgUsage>,
    measured_height: Option<f64>,
    lod1_height_type: Option<Lod1HeightType>,
}

fn typed(a: &Attribute) -> BldgAttribute<'_> {
    BldgAttribute {
        gml_id: a.gml_id(),
        building_id: a.building_id(),
        city_code: a.city_code(),
        prefecture_code: a.prefecture_code(),
        class: a.class(),
        usage: a.usage(),
        measured_height: a.measured_height(),
        lod1_height_type: a.lod1_height_type(),
    }
}

fn bldg(path: &Path) -> BldgFile {
    BldgFile::from_reader(BufReader::new(File::open(path).unwrap())).unwrap()
}

#[test]
fn bldg_single() {
    glob!("../../../../../../assets/plateau/bldg", "*.gml", |path| {
        let file = bldg(path);
        insta::assert_snapshot!(ids_snapshot(file.cover_single_ids(Z).unwrap()));
    });
}

#[test]
fn bldg_range() {
    glob!("../../../../../../assets/plateau/bldg", "*.gml", |path| {
        let file = bldg(path);
        insta::assert_snapshot!(ids_snapshot(file.cover_range_ids(Z).unwrap()));
    });
}

#[test]
fn bldg_range_expands_to_single() {
    glob!("../../../../../../assets/plateau/bldg", "*.gml", |path| {
        let file = bldg(path);
        let single: HashSet<SingleId> = file.cover_single_ids(Z).unwrap().collect();
        let range: HashSet<SingleId> = file
            .cover_range_ids(Z)
            .unwrap()
            .flat_map(|r| r.single_ids().collect::<Vec<_>>())
            .collect();
        assert!(single == range, "{}", path.display());
    });
}

#[test]
fn bldg_single_with_attr() {
    glob!("../../../../../../assets/plateau/bldg", "*.gml", |path| {
        let file = bldg(path);
        insta::assert_snapshot!(counts_snapshot(
            file.buildings.iter().map(|b| &b.attribute),
            file.cover_single_ids_with_value(Z).unwrap(),
            typed,
        ));
    });
}

#[test]
fn bldg_range_with_attr() {
    glob!("../../../../../../assets/plateau/bldg", "*.gml", |path| {
        let file = bldg(path);
        insta::assert_snapshot!(counts_snapshot(
            file.buildings.iter().map(|b| &b.attribute),
            file.cover_range_ids_with_value(Z).unwrap(),
            typed,
        ));
    });
}

#[test]
fn bldg_non_standard_class_code_falls_back_to_element() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../assets/plateau/bldg/48317504_bldg_6697_op.gml");
    let file = bldg(&path);

    let tanks: Vec<_> = file
        .buildings
        .iter()
        .filter(|b| b.attribute.element.get(&["class"]).map(|e| e.text.as_str()) == Some("4231"))
        .collect();
    assert_eq!(tanks.len(), 15);
    for tank in tanks {
        assert_eq!(tank.attribute.class(), None);
    }
}
