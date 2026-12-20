use super::RailwayFunction;

#[test]
fn railway_function_codes_roundtrip() {
    let cases = [
        ("01", RailwayFunction::OrdinaryRailway),
        ("02", RailwayFunction::Subway),
        ("03", RailwayFunction::Tramway),
        ("04", RailwayFunction::Monorail),
        ("05", RailwayFunction::SpecialRailway),
        ("06", RailwayFunction::Ropeway),
    ];

    for (code, expected) in cases {
        assert_eq!(code.parse(), Ok(expected));
        assert_eq!(expected.code(), code);
    }
}

#[test]
fn railway_function_rejects_unknown_and_invalid() {
    assert!("1".parse::<RailwayFunction>().is_err());
    assert!("07".parse::<RailwayFunction>().is_err());
    assert!("".parse::<RailwayFunction>().is_err());
    assert!("普通鉄道".parse::<RailwayFunction>().is_err());
}
