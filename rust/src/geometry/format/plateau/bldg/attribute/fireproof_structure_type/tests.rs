use alloc::string::ToString;

use super::FireproofStructureType;

#[test]
fn fireproof_structure_type_codes_roundtrip() {
    for (code, expected) in [
        (1001, FireproofStructureType::Fireproof),
        (1002, FireproofStructureType::SemiFireproof),
        (1003, FireproofStructureType::Miscellaneous),
        (1011, FireproofStructureType::Unknown),
    ] {
        assert_eq!(FireproofStructureType::try_from(code), Ok(expected));
        assert_eq!(expected.code(), code);
        assert_eq!(
            code.to_string().parse::<FireproofStructureType>(),
            Ok(expected)
        );
    }
}

#[test]
fn fireproof_structure_type_rejects_unknown_and_invalid() {
    assert_eq!(FireproofStructureType::try_from(9999), Err(()));
    assert_eq!("9999".parse::<FireproofStructureType>(), Err(()));
    assert_eq!("invalid".parse::<FireproofStructureType>(), Err(()));
}
