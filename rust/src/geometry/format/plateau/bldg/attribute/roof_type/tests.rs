use alloc::string::ToString;

use super::RoofType;

#[test]
fn roof_type_codes_roundtrip() {
    for (code, expected) in [
        (1, RoofType::Gable),
        (2, RoofType::Hip),
        (3, RoofType::Pyramidal),
        (4, RoofType::Flat),
        (5, RoofType::Shed),
        (6, RoofType::HalfHip),
        (7, RoofType::Irimoya),
        (8, RoofType::Shikoro),
        (9, RoofType::Mansard),
        (10, RoofType::Clerestory),
        (11, RoofType::Maneki),
        (12, RoofType::LeanTo),
        (13, RoofType::Butterfly),
        (14, RoofType::Sawtooth),
        (15, RoofType::Hexagonal),
        (16, RoofType::Octagonal),
        (17, RoofType::MShaped),
        (18, RoofType::ManekiWithPentRoof),
        (19, RoofType::SplitGable),
        (20, RoofType::Overhanging),
        (21, RoofType::Gambrel),
        (22, RoofType::ClippedCorner),
        (23, RoofType::Arch),
        (24, RoofType::Dome),
        (25, RoofType::Shell),
        (26, RoofType::Catenary),
        (27, RoofType::Membrane),
        (28, RoofType::Miscellaneous),
        (9020, RoofType::Unknown),
    ] {
        assert_eq!(RoofType::try_from(code), Ok(expected));
        assert_eq!(expected.code(), code);
        assert_eq!(code.to_string().parse::<RoofType>(), Ok(expected));
    }
}

#[test]
fn roof_type_rejects_unknown_and_invalid() {
    assert_eq!(RoofType::try_from(99), Err(()));
    assert_eq!("99".parse::<RoofType>(), Err(()));
    assert_eq!("invalid".parse::<RoofType>(), Err(()));
}
