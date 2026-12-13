use alloc::string::ToString;

use super::AreaClassificationType;

#[test]
fn area_classification_type_codes_roundtrip() {
    for (code, expected) in [
        (22, AreaClassificationType::UrbanizationPromotionArea),
        (23, AreaClassificationType::UrbanizationControlArea),
    ] {
        assert_eq!(AreaClassificationType::try_from(code), Ok(expected));
        assert_eq!(expected.code(), code);
        assert_eq!(
            code.to_string().parse::<AreaClassificationType>(),
            Ok(expected)
        );
    }
}

#[test]
fn area_classification_type_rejects_unknown_and_invalid() {
    assert_eq!(AreaClassificationType::try_from(99), Err(()));
    assert_eq!("99".parse::<AreaClassificationType>(), Err(()));
    assert_eq!("invalid".parse::<AreaClassificationType>(), Err(()));
}
