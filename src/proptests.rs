use crate::proptest::*;
use ::proptest::prelude::*;

/// A property test that shows `Piece` can parse any valid IPv6 segments can be parsed.
mod piece {
    use super::*;
    use crate::piece::Piece;

    proptest! {
        #[test]
        fn can_parse_all_valid_segments(
            segment in any::<Ipv6AddrSegment>()
        ) {
            can_parse_all_valid_segments_(segment);
        }
    }

    fn can_parse_all_valid_segments_(segment: Ipv6AddrSegment) {
        let expected = segment.to_u16();
        let value: u16 = {
            let segment = segment.to_string();
            let mut piece = Piece::new();
            for c in segment.chars() {
                piece.push_char(c);
            }
            piece.finish()
        };
        assert_eq!(value, expected, "reader did not parse segment correctly");
    }
}
