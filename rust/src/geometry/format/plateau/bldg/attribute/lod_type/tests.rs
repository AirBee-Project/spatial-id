use super::LodType;

#[test]
fn lod_type_codes_roundtrip() {
    for (code, expected) in [
        ("2.0", LodType::Lod2_0),
        ("2.1", LodType::Lod2_1),
        ("2.2", LodType::Lod2_2),
        ("3.0", LodType::Lod3_0),
        ("3.1", LodType::Lod3_1),
        ("3.2", LodType::Lod3_2),
        ("3.3", LodType::Lod3_3),
        ("4.0", LodType::Lod4_0),
        ("4.1", LodType::Lod4_1),
        ("4.2", LodType::Lod4_2),
    ] {
        assert_eq!(expected.code(), code);
        assert_eq!(code.parse::<LodType>(), Ok(expected));
    }
}

#[test]
fn lod_type_rejects_unknown_and_invalid() {
    assert_eq!("1.0".parse::<LodType>(), Err(()));
    assert_eq!("invalid".parse::<LodType>(), Err(()));
}
