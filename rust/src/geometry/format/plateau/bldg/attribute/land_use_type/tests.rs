use alloc::string::ToString;

use super::LandUseType;

#[test]
fn land_use_type_codes_roundtrip() {
    for (code, expected) in [
        (201, LandUseType::RiceField),
        (202, LandUseType::OtherAgriculturalLand),
        (203, LandUseType::Forest),
        (204, LandUseType::Water),
        (205, LandUseType::OtherNaturalLand),
        (211, LandUseType::ResidentialLand),
        (212, LandUseType::CommercialLand),
        (213, LandUseType::IndustrialLand),
        (214, LandUseType::PublicFacilityLand),
        (215, LandUseType::RoadLand),
        (216, LandUseType::TransportFacilityLand),
        (217, LandUseType::PublicOpenSpace),
        (218, LandUseType::OtherPublicFacilityLand),
        (219, LandUseType::AgricultureForestryFisheryLand),
        (220, LandUseType::GolfCourse),
        (221, LandUseType::SolarPowerPlant),
        (222, LandUseType::SurfaceParking),
        (223, LandUseType::OtherUrbanLand),
        (224, LandUseType::UnderutilizedLand),
        (231, LandUseType::Unknown),
        (251, LandUseType::HabitableLand),
        (252, LandUseType::NonHabitableLand),
        (260, LandUseType::AgriculturalLand),
        (261, LandUseType::BuildingLand),
        (262, LandUseType::RoadAndRailwayLand),
        (263, LandUseType::OpenSpace),
    ] {
        assert_eq!(LandUseType::try_from(code), Ok(expected));
        assert_eq!(expected.code(), code);
        assert_eq!(code.to_string().parse::<LandUseType>(), Ok(expected));
    }
}

#[test]
fn land_use_type_rejects_unknown_and_invalid() {
    assert_eq!(LandUseType::try_from(999), Err(()));
    assert_eq!("999".parse::<LandUseType>(), Err(()));
    assert_eq!("invalid".parse::<LandUseType>(), Err(()));
}
