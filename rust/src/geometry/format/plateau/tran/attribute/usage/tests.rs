use alloc::string::ToString;

use super::TranUsage;

#[test]
fn tran_usage_codes_roundtrip() {
    for (code, expected) in [
        (1, TranUsage::PrimaryEmergencyTransportRoad),
        (2, TranUsage::SecondaryEmergencyTransportRoad),
        (3, TranUsage::TertiaryEmergencyTransportRoad),
        (4, TranUsage::UnspecifiedEmergencyTransportRoad),
        (5, TranUsage::EvacuationRoute),
    ] {
        assert_eq!(TranUsage::try_from(code), Ok(expected));
        assert_eq!(expected.code(), code);
        assert_eq!(code.to_string().parse::<TranUsage>(), Ok(expected));
    }
}

#[test]
fn tran_usage_rejects_unknown_and_invalid() {
    assert_eq!(TranUsage::try_from(99), Err(()));
    assert_eq!("99".parse::<TranUsage>(), Err(()));
    assert_eq!("invalid".parse::<TranUsage>(), Err(()));
}
