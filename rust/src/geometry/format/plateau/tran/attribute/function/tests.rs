use alloc::string::ToString;

use super::TranFunction;

#[test]
fn tran_function_codes_roundtrip() {
    for (code, expected) in [
        (1, TranFunction::Expressway),
        (2, TranFunction::NationalHighway),
        (3, TranFunction::PrefecturalRoad),
        (4, TranFunction::MunicipalRoad),
        (10, TranFunction::BuildingStandardsAct42_1_2),
        (11, TranFunction::BuildingStandardsAct42_1_3),
        (12, TranFunction::BuildingStandardsAct42_1_4),
        (13, TranFunction::BuildingStandardsAct42_1_5),
        (14, TranFunction::BuildingStandardsAct42_2),
        (15, TranFunction::BuildingStandardsAct43_2Proviso),
        (9000, TranFunction::Unsurveyed),
        (9010, TranFunction::NotApplicable),
        (9020, TranFunction::Unknown),
    ] {
        assert_eq!(TranFunction::try_from(code), Ok(expected));
        assert_eq!(expected.code(), code);
        assert_eq!(code.to_string().parse::<TranFunction>(), Ok(expected));
    }
}

#[test]
fn tran_function_rejects_unknown_and_invalid() {
    assert_eq!(TranFunction::try_from(999), Err(()));
    assert_eq!("999".parse::<TranFunction>(), Err(()));
    assert_eq!("invalid".parse::<TranFunction>(), Err(()));
}
