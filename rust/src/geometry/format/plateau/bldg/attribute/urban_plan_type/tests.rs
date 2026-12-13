use alloc::string::ToString;

use super::UrbanPlanType;

#[test]
fn urban_plan_type_codes_roundtrip() {
    for (code, expected) in [
        (21, UrbanPlanType::UrbanPlanningArea),
        (26, UrbanPlanType::QuasiUrbanPlanningArea),
        (27, UrbanPlanType::OutsideUrbanPlanningArea),
    ] {
        assert_eq!(UrbanPlanType::try_from(code), Ok(expected));
        assert_eq!(expected.code(), code);
        assert_eq!(code.to_string().parse::<UrbanPlanType>(), Ok(expected));
    }
}

#[test]
fn urban_plan_type_rejects_unknown_and_invalid() {
    assert_eq!(UrbanPlanType::try_from(99), Err(()));
    assert_eq!("99".parse::<UrbanPlanType>(), Err(()));
    assert_eq!("invalid".parse::<UrbanPlanType>(), Err(()));
}
