use super::RoadLodType;

#[test]
fn road_lod_type_codes_roundtrip() {
    for (code, expected) in [
        ("3.0", RoadLodType::Lod3_0),
        ("3.1", RoadLodType::Lod3_1),
        ("3.2", RoadLodType::Lod3_2),
        ("3.3", RoadLodType::Lod3_3),
        ("3.4", RoadLodType::Lod3_4),
    ] {
        assert_eq!(expected.code(), code);
        assert_eq!(code.parse::<RoadLodType>(), Ok(expected));
    }
}

#[test]
fn road_lod_type_rejects_unknown_and_invalid() {
    assert_eq!("2.0".parse::<RoadLodType>(), Err(()));
    assert_eq!("invalid".parse::<RoadLodType>(), Err(()));
}
