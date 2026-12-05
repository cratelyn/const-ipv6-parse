use crate::{character::HexadecimalDigit, constants::MAX_HEX_IN_PIECE};

/// A "piece" of an IPv6 address.
///
/// As we walk the contents of the address, we want to hang on to the characters that we have seen
/// as we proceed, since each piece of the address might contain 1-4 hexadecimal values. This type
/// helps us manage that state.
pub(crate) struct Piece {
    chars: [HexadecimalDigit; MAX_HEX_IN_PIECE],
    curr: usize,
}

impl Piece {
    /// Returns a new, empty reader.
    pub(crate) const fn new() -> Self {
        Self {
            chars: [HexadecimalDigit::Zero; MAX_HEX_IN_PIECE],
            curr: 0,
        }
    }

    /// Returns true if this reader has not been fed any digits yet.
    pub(crate) const fn is_empty(&self) -> bool {
        self.curr == 0
    }

    /// Pushes the next hex digit onto the reader.
    ///
    /// This returns a `u16` if the piece is now complete.
    ///
    /// # Panics
    ///
    /// This panics if it is called after returning `Some(_)`.
    pub(crate) const fn push(&mut self, digit: HexadecimalDigit) -> Option<u16> {
        let Self { chars, curr } = self;

        if *curr >= MAX_HEX_IN_PIECE {
            panic!("cannot call 'PieceReader::push()' five times");
        }

        chars[*curr] = digit;
        *curr += 1;

        if *curr == MAX_HEX_IN_PIECE {
            Some(self.finish())
        } else {
            None
        }
    }

    /// Returns this piece as a [`u16`].
    pub(crate) const fn finish(&self) -> u16 {
        let Self { chars, curr } = self;

        // If no bytes were read, we can spare the effort of calculating an output.
        assert!(*curr <= MAX_HEX_IN_PIECE, "a IPv6 address piece is 16-bits");
        if *curr == 0 {
            return 0;
        }

        // Map our "digits" back into bytes, and determine the right "slot" for each digit, so
        // that we properly account for leading zeroes.
        let [a, b, c, d] = *chars;
        let bytes = match *curr {
            1 => [0, 0, 0, a.to_digit()],
            2 => [0, 0, a.to_digit(), b.to_digit()],
            3 => [0, a.to_digit(), b.to_digit(), c.to_digit()],
            4 => [a.to_digit(), b.to_digit(), c.to_digit(), d.to_digit()],
            // Safety: We asserted above that 0 < curr <= 4.
            _ => unsafe { std::hint::unreachable_unchecked() },
        };
        let [a, b, c, d] = bytes;

        // Finally, write the bits from each hexadecimal digit to our 16-bit output.
        let mut out = 0000_u16;
        out |= (a as u16) << 12;
        out |= (b as u16) << 8;
        out |= (c as u16) << 4;
        out |= d as u16;

        out
    }
}

#[cfg(test)]
mod piece_reader_tests {
    use super::*;

    impl Piece {
        /// Test convenience, wraps `push()` but accepts a `char` argument.
        fn push_char(&mut self, c: char) -> Option<u16> {
            let digit = HexadecimalDigit::from_char(c).unwrap();
            self.push(digit)
        }
    }

    /// Show that the "piece reader" returns a number after pushing four hexadecimal characters.
    #[test]
    fn push_returns_some_on_fourth_call() {
        let mut reader = Piece::new();
        assert!(reader.push_char('A').is_none());
        assert!(reader.push_char('B').is_none());
        assert!(reader.push_char('C').is_none());
        let piece = reader
            .push_char('D')
            .expect("should return a piece on the fourth call");
        assert_eq!(format!("{piece:#06X?}"), "0xABCD");
    }

    /// Prove that we can read a piece like `ABC`, representing a truncated piece `0ABC`.
    #[test]
    fn can_finish_a_three_digit_piece() {
        let mut reader = Piece::new();
        assert!(reader.push_char('A').is_none());
        assert!(reader.push_char('B').is_none());
        assert!(reader.push_char('C').is_none());
        let piece = reader.finish();
        assert_eq!(format!("{piece:#06X?}"), "0x0ABC");
    }

    /// Prove that we can read a piece like `AB`, representing a truncated piece `00AB`.
    #[test]
    fn can_finish_a_two_digit_piece() {
        let mut reader = Piece::new();
        assert!(reader.push_char('A').is_none());
        assert!(reader.push_char('B').is_none());
        let piece = reader.finish();
        assert_eq!(format!("{piece:#06X?}"), "0x00AB");
    }

    /// Prove that we can read a piece like `A`, representing a truncated piece `000A`.
    #[test]
    fn can_finish_a_one_digit_piece() {
        let mut reader = Piece::new();
        assert!(reader.push_char('A').is_none());
        let piece = reader.finish();
        // To make diagnosing test failures easier, this is written so that we compare the number
        // to its string representation as a hexadecimal number. A note on format arguments:
        // `#X` prints the number as uppercase hexadecimal.
        // `06` includes leading zeroes so that we emit six characters (including `0x`)
        assert_eq!(format!("{piece:#06X?}"), "0x000A");
    }

    /// Show that the "piece reader" returns a number after pushing four hexadecimal characters.
    #[test]
    #[should_panic]
    fn push_returns_some_on_fifth_call() {
        let mut reader = Piece::new();
        assert!(reader.push_char('A').is_none());
        assert!(reader.push_char('B').is_none());
        assert!(reader.push_char('C').is_none());
        reader
            .push_char('D')
            .expect("should return a piece on the fourth call");
        // Here, we expect that a fifth call to `push_char()` will panic.
        reader.push_char('E');
    }
}
