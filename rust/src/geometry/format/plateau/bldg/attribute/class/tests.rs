use alloc::string::ToString;

use super::BldgClass;

#[test]
fn bldg_class_codes_roundtrip() {
    for (code, expected) in [
        (3000, BldgClass::Unclassified),
        (3001, BldgClass::OrdinaryBuilding),
        (3002, BldgClass::RobustBuilding),
        (3003, BldgClass::OrdinaryWallLess),
        (3004, BldgClass::RobustWallLess),
        (9999, BldgClass::Unknown),
    ] {
        assert_eq!(BldgClass::try_from(code), Ok(expected));
        assert_eq!(expected.code(), code);
        assert_eq!(code.to_string().parse::<BldgClass>(), Ok(expected));
    }
}

#[test]
fn bldg_class_rejects_unknown_and_invalid() {
    assert_eq!(BldgClass::try_from(1234), Err(()));
    assert_eq!("1234".parse::<BldgClass>(), Err(()));
    assert_eq!("invalid".parse::<BldgClass>(), Err(()));
}
