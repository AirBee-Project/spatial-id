//! 過去に不具合が出た交通の実データ（`assets/plateau/tran`）のスナップショット。

use alloc::vec::Vec;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use insta::glob;

use super::super::test::{counts_snapshot, ids_snapshot};
use super::{TranAttribute as Attribute, TranClass, TranFile, TranFunction, TranUsage};
use crate::CoverSingleIds;

const Z: u8 = 24;

/// 型付きアクセサの値をまとめたスナップショット用の構造体。
#[derive(Debug)]
#[allow(dead_code)]
struct TranAttribute<'a> {
    gml_id: Option<&'a str>,
    class: Option<TranClass>,
    function: Option<TranFunction>,
    usages: Vec<TranUsage>,
}

fn typed(a: &Attribute) -> TranAttribute<'_> {
    TranAttribute {
        gml_id: a.gml_id(),
        class: a.class(),
        function: a.function(),
        usages: a.usages().collect(),
    }
}

fn tran(path: &Path) -> TranFile {
    TranFile::from_reader(BufReader::new(File::open(path).unwrap())).unwrap()
}

#[test]
fn tran_single() {
    glob!("../../../../../../assets/plateau/tran", "*.gml", |path| {
        let file = tran(path);
        insta::assert_snapshot!(ids_snapshot(file.cover_single_ids(Z).unwrap()));
    });
}

#[test]
fn tran_single_with_attr() {
    glob!("../../../../../../assets/plateau/tran", "*.gml", |path| {
        let file = tran(path);
        insta::assert_snapshot!(counts_snapshot(
            file.transportations.iter().map(|t| &t.attribute),
            file.cover_single_ids_with_value(Z).unwrap(),
            typed,
        ));
    });
}

#[test]
fn tran_non_standard_section_type_falls_back_to_element() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../assets/plateau/tran/39272533_tran_6697_op.gml");
    let file = tran(&path);

    let raw_nines: Vec<_> = file
        .transportations
        .iter()
        .filter(|t| {
            t.attribute
                .element
                .get(&[
                    "roadStructureAttribute",
                    "RoadStructureAttribute",
                    "sectionType",
                ])
                .map(|e| e.text.as_str())
                == Some("9")
        })
        .collect();
    assert!(!raw_nines.is_empty());
    for road in raw_nines {
        assert_eq!(road.attribute.section_type(), None);
    }
}

#[test]
fn tran_reads_scalar_attributes_from_samples() {
    let sample_52384698 = tran(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/plateau/tran/52384698_tran_6697_op.gml"),
    );
    assert!(
        sample_52384698
            .transportations
            .iter()
            .any(|t| t.attribute.name() == Some("3896号線"))
    );
    assert!(
        sample_52384698
            .transportations
            .iter()
            .any(|t| t.attribute.width() == Some(12.4))
    );
    assert!(
        sample_52384698
            .transportations
            .iter()
            .any(|t| t.attribute.number_of_lanes() == Some(2))
    );

    let sample_53371031 = tran(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../assets/plateau/tran/53371031_tran_6697_op.gml"),
    );
    assert!(
        sample_53371031
            .transportations
            .iter()
            .any(|t| t.attribute.name() == Some("塚原坂下線"))
    );
    assert!(
        sample_53371031
            .transportations
            .iter()
            .all(|t| t.attribute.creation_date() == Some("2023-03-24"))
    );
}
