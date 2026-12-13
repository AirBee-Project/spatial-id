use super::TrackFunction;

#[test]
fn track_function_codes_roundtrip() {
    let cases = [(1, TrackFunction::Footpath), (2, TrackFunction::GardenPath)];

    for (code, expected) in cases {
        assert_eq!(TrackFunction::try_from(code), Ok(expected));
        assert_eq!(code.to_string().parse(), Ok(expected));
        assert_eq!(expected.code(), code);
    }
}

#[test]
fn track_function_rejects_unknown_and_invalid() {
    assert!(TrackFunction::try_from(0).is_err());
    assert!(TrackFunction::try_from(3).is_err());
    assert!("".parse::<TrackFunction>().is_err());
    assert!("徒歩道".parse::<TrackFunction>().is_err());
}
