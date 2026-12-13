use alloc::string::ToString;

use super::BldgUsage;

#[test]
fn bldg_usage_codes_roundtrip() {
    for (code, expected) in [
        (401, BldgUsage::Business),
        (402, BldgUsage::Commercial),
        (403, BldgUsage::Hotel),
        (404, BldgUsage::CommercialComplex),
        (411, BldgUsage::Residential),
        (412, BldgUsage::Apartment),
        (413, BldgUsage::CommercialResidential),
        (414, BldgUsage::CommercialApartment),
        (415, BldgUsage::WorkshopResidential),
        (421, BldgUsage::Public),
        (422, BldgUsage::EducationAndWelfare),
        (431, BldgUsage::TransportAndWarehouse),
        (441, BldgUsage::Factory),
        (451, BldgUsage::AgricultureForestryFishery),
        (452, BldgUsage::Utility),
        (453, BldgUsage::Defense),
        (454, BldgUsage::Miscellaneous),
        (461, BldgUsage::Unknown),
    ] {
        assert_eq!(BldgUsage::try_from(code), Ok(expected));
        assert_eq!(expected.code(), code);
        assert_eq!(code.to_string().parse::<BldgUsage>(), Ok(expected));
    }
}

#[test]
fn bldg_usage_rejects_unknown_and_invalid() {
    assert_eq!(BldgUsage::try_from(999), Err(()));
    assert_eq!("999".parse::<BldgUsage>(), Err(()));
    assert_eq!("invalid".parse::<BldgUsage>(), Err(()));
}
