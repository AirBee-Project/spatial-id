use super::SquareFunction;

#[test]
fn square_function_codes_roundtrip() {
    let cases = [
        (1, SquareFunction::StationSquare),
        (2, SquareFunction::VehicleTerminal),
        (3, SquareFunction::TrafficSquare),
    ];

    for (code, expected) in cases {
        assert_eq!(SquareFunction::try_from(code), Ok(expected));
        assert_eq!(code.to_string().parse(), Ok(expected));
        assert_eq!(expected.code(), code);
    }
}

#[test]
fn square_function_rejects_unknown_and_invalid() {
    assert!(SquareFunction::try_from(0).is_err());
    assert!(SquareFunction::try_from(4).is_err());
    assert!("".parse::<SquareFunction>().is_err());
    assert!("駅前広場".parse::<SquareFunction>().is_err());
}
