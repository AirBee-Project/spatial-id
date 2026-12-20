use alloc::string::ToString;

use super::RoadWidthType;

#[test]
fn road_width_type_codes_roundtrip() {
    for (code, expected) in [
        (1, RoadWidthType::AtLeast15m),
        (2, RoadWidthType::From6mTo15m),
        (3, RoadWidthType::From4mTo6m),
        (4, RoadWidthType::Under4m),
    ] {
        assert_eq!(RoadWidthType::try_from(code), Ok(expected));
        assert_eq!(expected.code(), code);
        assert_eq!(code.to_string().parse::<RoadWidthType>(), Ok(expected));
    }
}

#[test]
fn road_width_type_rejects_unknown_and_invalid() {
    assert_eq!(RoadWidthType::try_from(9), Err(()));
    assert_eq!("9".parse::<RoadWidthType>(), Err(()));
    assert_eq!("invalid".parse::<RoadWidthType>(), Err(()));
}
