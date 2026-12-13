use alloc::string::ToString;

use super::BuildingStructureType;

#[test]
fn building_structure_type_codes_roundtrip() {
    for (code, expected) in [
        (601, BuildingStructureType::WoodOrEarthen),
        (602, BuildingStructureType::SteelReinforcedConcrete),
        (603, BuildingStructureType::ReinforcedConcrete),
        (604, BuildingStructureType::Steel),
        (605, BuildingStructureType::LightGaugeSteel),
        (606, BuildingStructureType::Masonry),
        (610, BuildingStructureType::NonWood),
        (611, BuildingStructureType::Unknown),
    ] {
        assert_eq!(BuildingStructureType::try_from(code), Ok(expected));
        assert_eq!(expected.code(), code);
        assert_eq!(
            code.to_string().parse::<BuildingStructureType>(),
            Ok(expected)
        );
    }
}

#[test]
fn building_structure_type_rejects_unknown_and_invalid() {
    assert_eq!(BuildingStructureType::try_from(999), Err(()));
    assert_eq!("999".parse::<BuildingStructureType>(), Err(()));
    assert_eq!("invalid".parse::<BuildingStructureType>(), Err(()));
}
