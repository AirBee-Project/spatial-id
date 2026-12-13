use alloc::string::ToString;

use super::Lod1HeightType;

#[test]
fn lod1_height_type_codes_roundtrip() {
    for (code, expected) in [
        (0, Lod1HeightType::DefaultValue),
        (1, Lod1HeightType::PointCloudMax),
        (2, Lod1HeightType::PointCloudMedian),
        (3, Lod1HeightType::PointCloudMean),
        (4, Lod1HeightType::PointCloudMode),
        (5, Lod1HeightType::PointCloudMin),
        (6, Lod1HeightType::AerialPhotoMax),
        (7, Lod1HeightType::BuildingCertification),
        (8, Lod1HeightType::UrbanPlanSurveyHeight),
        (9, Lod1HeightType::EstimatedFromStoreys),
        (10, Lod1HeightType::Drawing),
    ] {
        assert_eq!(Lod1HeightType::try_from(code), Ok(expected));
        assert_eq!(expected.code(), code);
        assert_eq!(code.to_string().parse::<Lod1HeightType>(), Ok(expected));
    }
}

#[test]
fn lod1_height_type_rejects_unknown_and_invalid() {
    assert_eq!(Lod1HeightType::try_from(99), Err(()));
    assert_eq!("99".parse::<Lod1HeightType>(), Err(()));
    assert_eq!("invalid".parse::<Lod1HeightType>(), Err(()));
}
