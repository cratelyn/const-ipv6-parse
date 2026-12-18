use {
    const_ipv6_parse_proptest::*,
    proptest::{prelude::*, test_runner::TestCaseResult},
};

/// A property test that shows [`parse()`][crate::parse] handles all valid values.
mod address {
    use super::*;

    proptest! {
        #[test]
        fn can_parse_all_valid_addresses(
            addr in any::<const_ipv6_parse_proptest::Ipv6Addr>()
        ) {
            can_parse_all_valid_addresses_(addr)?
        }
    }

    fn can_parse_all_valid_addresses_(addr: const_ipv6_parse_proptest::Ipv6Addr) -> TestCaseResult {
        let addr = addr.to_string();
        println!("parsing addr='{addr}'");
        let parsed = crate::parse(&addr);

        prop_assert!(
            parsed.is_ok(),
            "should not fail to parse a valid IPv6 address"
        );
        let actual = parsed.unwrap();
        let expected = addr.parse::<std::net::Ipv6Addr>().unwrap();
        prop_assert_eq!(
            actual,
            expected,
            "results in same outcome as std::std::parse()"
        );

        Ok(())
    }
}

/// A property test that shows `Piece` can parse any valid IPv6 segments can be parsed.
mod piece {
    use super::*;
    use crate::piece::Piece;

    proptest! {
        #[test]
        fn can_parse_all_valid_segments(
            segment in any::<Ipv6AddrSegment>()
        ) {
            can_parse_all_valid_segments_(segment)?
        }
    }

    fn can_parse_all_valid_segments_(segment: Ipv6AddrSegment) -> TestCaseResult {
        let expected = segment.to_u16();
        let value: u16 = {
            let segment = segment.to_string();
            let mut piece = Piece::new();
            for c in segment.chars() {
                piece.push_char(c);
            }
            piece.finish()
        };
        prop_assert_eq!(value, expected, "reader did not parse segment correctly");
        Ok(())
    }
}
