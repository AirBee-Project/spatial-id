use alloc::string::ToString;

use super::TranClass;

#[test]
fn tran_class_codes_roundtrip() {
    for (code, expected) in [
        (1020, TranClass::Track),
        (1040, TranClass::Road),
        (1060, TranClass::Railway),
        (1070, TranClass::Waterway),
        (1080, TranClass::Subway),
        (1090, TranClass::Miscellaneous),
    ] {
        assert_eq!(TranClass::try_from(code), Ok(expected));
        assert_eq!(expected.code(), code);
        assert_eq!(code.to_string().parse::<TranClass>(), Ok(expected));
    }
}

#[test]
fn tran_class_rejects_unknown_and_invalid() {
    assert_eq!(TranClass::try_from(9999), Err(()));
    assert_eq!("9999".parse::<TranClass>(), Err(()));
    assert_eq!("invalid".parse::<TranClass>(), Err(()));
}
