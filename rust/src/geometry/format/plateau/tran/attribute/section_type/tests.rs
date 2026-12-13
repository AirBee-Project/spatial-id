use alloc::string::ToString;

use super::RoadSectionType;

#[test]
fn road_section_type_codes_roundtrip() {
    for (code, expected) in [
        (1, RoadSectionType::EarthworkOrNormal),
        (2, RoadSectionType::Viaduct),
        (3, RoadSectionType::Bridge),
        (4, RoadSectionType::Intersection),
        (5, RoadSectionType::Underpass),
        (6, RoadSectionType::Tunnel),
    ] {
        assert_eq!(RoadSectionType::try_from(code), Ok(expected));
        assert_eq!(expected.code(), code);
        assert_eq!(code.to_string().parse::<RoadSectionType>(), Ok(expected));
    }
}

#[test]
fn road_section_type_rejects_unknown_and_invalid() {
    assert_eq!(RoadSectionType::try_from(9), Err(()));
    assert_eq!("9".parse::<RoadSectionType>(), Err(()));
    assert_eq!("invalid".parse::<RoadSectionType>(), Err(()));
}
