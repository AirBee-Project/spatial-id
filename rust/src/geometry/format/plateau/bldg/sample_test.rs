//! 過去に不具合が出た建築物の実データ（`assets/plateau/bldg`）のスナップショット。

use alloc::vec::Vec;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use hashbrown::HashSet;
use insta::glob;

use super::super::test::{counts_snapshot, ids_snapshot};
use super::{BldgAttribute as Attribute, BldgFile, BldgUsage};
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
    usage: Option<BldgUsage>,
    measured_height: Option<f64>,
}

fn typed(a: &Attribute) -> BldgAttribute<'_> {
    BldgAttribute {
        gml_id: a.gml_id(),
        building_id: a.building_id(),
        city_code: a.city_code(),
        prefecture_code: a.prefecture_code(),
        usage: a.usage(),
        measured_height: a.measured_height(),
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
