use super::*;

// --------------------------------------------------------------------------------------------

/// Generate a unit test that performs a round trip.
macro_rules! round_trip_test {
    (
        // The name of the unit test.
        $test_name:ident,
        // The input, an Ipv6Addr.
        $input:expr
    ) => {
        #[test]
        fn $test_name() {
            let input: std::net::Ipv6Addr = $input;
            let output = parse(input.to_string().as_str())
                .expect("should succeed when parsing a valid address");
            assert_eq!(input, output, "round trip parse test failed");
        }
    };
}

round_trip_test!(parses_localhost, Ipv6Addr::LOCALHOST);

// --------------------------------------------------------------------------------------------

/// Generate a unit test that parses a known-good string.
///
/// Checks that the parsed version matches the outcome of parsing the address using
/// `std::net::Ipv6Addr::from_str`
macro_rules! valid_string_parse_test {
    {
        // The name of the unit test.
        name: $test_name:ident,
        // One or more strings containing invalid IPv6 addresses.
        $(
            $input:expr
        )+
    } => {
        #[test]
        fn $test_name() {
            $(
                let input: &str = $input;
                println!("parsing '{input}'");
                let parsed = parse(input).expect("should succeed parsing a valid address");
                let expected = input.parse::<std::net::Ipv6Addr>().unwrap();
                assert_eq!(parsed, expected, "incorrectly parsed address");
            )+
        }
    };
}

valid_string_parse_test! {
    name: parses_loopback,
    "0:0:0:0:0:0:0:1"
    "0000:0000:0000:0000:0000:0000:0000:0001"
    "::0:0:0:0:0:0:1"
    "::0:0:0:0:0:1"
    "::0:0:0:0:1"
    "::0:0:0:1"
    "::0:0:1"
    "::0:1"
    "::1"
}

valid_string_parse_test! {
    name: parses_example_string,
    "ABCD:EF01:2345:6789:ABCD:EF01:2345:6789"
}

// Parse an address from RFC 4291 that includes segments with elided leading zeroes.
valid_string_parse_test! {
    name: parses_addresses_ending_with_shorted_pieces,
    "2001:DB8:0:0:8:800:200C:417A"
}

valid_string_parse_test! {
    name: parses_example_strings_with_elided_leading_zeroes,
    "::EF01:2345:6789:ABCD:EF01:2345:6789"
    "::2345:6789:ABCD:EF01:2345:6789"
    "::6789:ABCD:EF01:2345:6789"
    "::ABCD:EF01:2345:6789"
    "::EF01:2345:6789"
    "::2345:6789"
    "::6789"
}

valid_string_parse_test! {
    name: parses_example_strings_with_elided_trailing_zeroes,
    "EF01:2345:6789:ABCD:EF01:2345:6789::"
    "2345:6789:ABCD:EF01:2345:6789::"
    "6789:ABCD:EF01:2345:6789::"
    "ABCD:EF01:2345:6789::"
    "EF01:2345:6789::"
    "2345:6789::"
    "6789::"
}

// --------------------------------------------------------------------------------------------

/// Generate a unit test that parses a known-good string.
macro_rules! invalid_string_parse_test {
    {
        // The name of the unit test.
        name: $test_name:ident,
        // One or more strings containing invalid IPv6 addresses.
        $(
            $input:expr
        )+
    } => {
        #[test]
        fn $test_name() {
            $(
                {
                    let input: &str = $input;
                    parse(input).expect_err("should fail when parsing an invalid address");
                }
            )+
        }
    };
}

invalid_string_parse_test! {
    name: leading_and_trailing_segments_cannot_be_used_at_once,
    "::DB8:0:0:8:800:200C::"
    "::EF01:2345:6789:ABCD:EF01:2345::"
    "::2345:6789:ABCD:EF01:2345::"
    "::6789:ABCD:EF01:2345::"
    "::ABCD:EF01:2345::"
    "::ABCD:EF01::"
    "::ABCD::"
}

invalid_string_parse_test! {
    name: unicode_is_not_accepted,
    "ÁBCD:EF01:2345:6789:ABCD:EF01:2345:6789"
    "😈"
}

invalid_string_parse_test! {
    name: whitespace_is_not_accepted,
    " ABCD:EF01:2345:6789:ABCD:EF01:2345:6789"
    "ABCD:EF01:2345:6789:ABCD:EF01:2345:6789 "
    "ABCD :EF01:2345:6789:ABCD:EF01:2345:6789"
    "ABCD: EF01:2345:6789:ABCD:EF01:2345:6789"
    "ABCD:EF01 :2345:6789:ABCD:EF01:2345:6789"
    "ABCD:EF01: 2345:6789:ABCD:EF01:2345:6789"
    "                                        "
}

invalid_string_parse_test! {
    name: too_long_strings_are_rejected,
 // "ABCD:EF01:2345:6789:ABCD:EF01:2345:6789" <- Valid length, for reference.
    "ABCD:EF01:2345:6789:ABCD:EF01:2345:67890"
    "ABCD:EF01:2345:6789:ABCD:EF01:2345:6789:"
    "ABCD:EF01:2345:6789:ABCD:EF01:2345:6789:AB"
    "ABCD:EF01:2345:6789:ABCD:EF01:2345:6789:ABC"
    "ABCD:EF01:2345:6789:ABCD:EF01:2345:6789:ABCD"
}
