use alloc::string::ToString;

use super::DistrictsAndZonesType;

#[test]
fn districts_and_zones_type_codes_roundtrip() {
    for (code, expected) in [
        (0, DistrictsAndZonesType::Undesignated),
        (
            1,
            DistrictsAndZonesType::Category1LowRiseExclusiveResidential,
        ),
        (
            2,
            DistrictsAndZonesType::Category2LowRiseExclusiveResidential,
        ),
        (
            3,
            DistrictsAndZonesType::Category1MediumHighRiseExclusiveResidential,
        ),
        (
            4,
            DistrictsAndZonesType::Category2MediumHighRiseExclusiveResidential,
        ),
        (5, DistrictsAndZonesType::Category1Residential),
        (6, DistrictsAndZonesType::Category2Residential),
        (7, DistrictsAndZonesType::QuasiResidential),
        (8, DistrictsAndZonesType::RuralResidential),
        (9, DistrictsAndZonesType::NeighborhoodCommercial),
        (10, DistrictsAndZonesType::Commercial),
        (11, DistrictsAndZonesType::QuasiIndustrial),
        (12, DistrictsAndZonesType::Industrial),
        (13, DistrictsAndZonesType::ExclusiveIndustrial),
        (14, DistrictsAndZonesType::SpecialUseDistrict),
        (15, DistrictsAndZonesType::SpecialUseRestrictionDistrict),
        (16, DistrictsAndZonesType::ExceptionalFloorAreaRatioDistrict),
        (
            17,
            DistrictsAndZonesType::HighRiseResidentialAttractionDistrict,
        ),
        (18, DistrictsAndZonesType::HeightControlDistrict),
        (19, DistrictsAndZonesType::HighLevelUseDistrict),
        (20, DistrictsAndZonesType::SpecifiedBlock),
        (21, DistrictsAndZonesType::SpecialUrbanRenaissanceDistrict),
        (22, DistrictsAndZonesType::ResidentialAdjustmentArea),
        (23, DistrictsAndZonesType::SpecifiedUseAttractionDistrict),
        (24, DistrictsAndZonesType::FirePreventionDistrict),
        (25, DistrictsAndZonesType::QuasiFirePreventionDistrict),
        (
            26,
            DistrictsAndZonesType::SpecifiedDisasterPreventionBlockImprovementDistrict,
        ),
        (27, DistrictsAndZonesType::LandscapeDistrict),
        (28, DistrictsAndZonesType::ScenicDistrict),
        (29, DistrictsAndZonesType::ParkingPlaceDevelopmentDistrict),
        (30, DistrictsAndZonesType::PortZone),
        (
            31,
            DistrictsAndZonesType::SpecialHistoricLandscapePreservationDistrict,
        ),
        (
            32,
            DistrictsAndZonesType::Category1HistoricLandscapePreservationDistrict,
        ),
        (
            33,
            DistrictsAndZonesType::Category2HistoricLandscapePreservationDistrict,
        ),
        (34, DistrictsAndZonesType::GreenSpaceConservationArea),
        (
            35,
            DistrictsAndZonesType::SpecialGreenSpaceConservationDistrict,
        ),
        (36, DistrictsAndZonesType::GreeningArea),
        (37, DistrictsAndZonesType::DistributionBusinessDistrict),
        (38, DistrictsAndZonesType::ProductiveGreenLandDistrict),
        (
            39,
            DistrictsAndZonesType::PreservationDistrictForGroupsOfTraditionalBuildings,
        ),
        (40, DistrictsAndZonesType::AircraftNoisePreventionDistrict),
        (
            41,
            DistrictsAndZonesType::SpecialAircraftNoisePreventionDistrict,
        ),
        (
            42,
            DistrictsAndZonesType::ResidentialEnvironmentImprovementUseAttractionDistrict,
        ),
    ] {
        assert_eq!(DistrictsAndZonesType::try_from(code), Ok(expected));
        assert_eq!(expected.code(), code);
        assert_eq!(
            code.to_string().parse::<DistrictsAndZonesType>(),
            Ok(expected)
        );
    }
}

#[test]
fn districts_and_zones_type_rejects_unknown_and_invalid() {
    assert_eq!(DistrictsAndZonesType::try_from(99), Err(()));
    assert_eq!("99".parse::<DistrictsAndZonesType>(), Err(()));
    assert_eq!("invalid".parse::<DistrictsAndZonesType>(), Err(()));
}
