use {
    crate::{
        Error,
        character::{Character, HexadecimalDigit},
        constants::NUM_PIECES,
        piece::Piece,
    },
    std::net::Ipv6Addr,
};

/// An IPv6 address reader.
pub(crate) struct Reader {
    /// The inner state of the reader.
    inner: Inner,
}

/// The inner state machine of a [`Reader`].
enum Inner {
    /// A newly initialized reader begins here.
    Initialized,
    /// We are in the process of reading a leading `::` sequence.
    StartCompression,
    /// We are in the process of reading a piece.
    InProgress {
        /// The segments of the address.
        segments: Segments,
        /// The current segment that we are reading.
        curr: usize,
        /// The piece that is currently being processed.
        piece: Option<Piece>,
        /// Indicates whether the address began with a leading zero truncator.
        leading_shorthand: bool,
    },
    /// An [`Ipv6Addr`] was parsed.
    Finished { addr: Ipv6Addr },
}

type Segments = [u16; 8];

impl Reader {
    /// Returns a new reader.
    pub(crate) const fn new() -> Self {
        Self {
            inner: Inner::Initialized,
        }
    }

    /// Pushes the provided [`Character`] onto the reader.
    ///
    /// Returns an error if this sequence of characters is not a valid IPv6 address.
    pub(crate) const fn push(&mut self, character: Character) -> Result<(), Error> {
        let Self { inner } = self;

        let res = match character {
            Character::Colon => Self::push_colon(inner),
            Character::Hex(digit) => Self::push_digit(inner, digit),
        };

        if let err @ Err(_) = res {
            return err;
        }

        Ok(())
    }

    /// Pushes a `:` onto the reader.
    ///
    /// Returns an error if a `:` is not a valid character at this position of the address.
    const fn push_colon(inner: &mut Inner) -> Result<(), Error> {
        use Inner::*;
        *inner = match inner {
            // If the first character we find is a `:`, we should expect a leading `::` sequence.
            Initialized => StartCompression,
            // Once a `::` sequence has been read, we mark the reader as "in progress".
            StartCompression => Inner::InProgress {
                segments: [0_u16; NUM_PIECES],
                curr: 0,
                piece: Some(Piece::new()),
                leading_shorthand: true,
            },
            InProgress {
                segments,
                curr,
                piece,
                leading_shorthand,
            } => match piece.as_mut() {
                // If there is not a `Piece` in place, we previously encountered all four digits.
                // In that case, initialize a new "piece", to prepare for subsequent digits in the
                // next segment.
                None => {
                    *piece = Some(Piece::new());
                    return Ok(());
                }
                // If there is a non-empty piece, we finished reading a truncated segment. Mark it
                // as finished, and prepare for the next piece of the address.
                Some(p) if !p.is_empty() => {
                    let segment = p.finish();
                    segments[*curr] = segment;
                    *curr += 1;
                    *piece = Some(Piece::new());
                    return Ok(());
                }
                // If there's an empty piece in place, we have found a trailing `::` sequence to
                // elide trailing zeroes. This is valid, so long as we did not previously observe
                // a leading `::` sequence.
                Some(_) => {
                    if *leading_shorthand {
                        return Err(Error::Shorthand);
                    } else {
                        let addr = Ipv6Addr::from_segments(*segments);
                        Finished { addr }
                    }
                }
            },
            // An address is too long if we previously finished and are still receiving data.
            Finished { .. } => return Err(Error::TooLong),
        };

        Ok(())
    }

    /// Pushes a hexadecimal digit onto the reader.
    ///
    /// Returns an error if a digit is not a valid character at this position of the address.
    const fn push_digit(inner: &mut Inner, digit: HexadecimalDigit) -> Result<(), Error> {
        use Inner::*;
        *inner = match inner {
            // The first character was a digit. We are now in progress.
            Initialized => {
                let mut piece = Piece::new();
                piece.push(digit);
                Inner::InProgress {
                    segments: [0_u16; NUM_PIECES],
                    curr: 0,
                    piece: Some(piece),
                    leading_shorthand: false,
                }
            }
            // A single leading `:` is invalid.
            StartCompression => return Err(Error::Shorthand),
            // We are reading an address. Push the digit onto the current piece.
            InProgress {
                segments,
                curr,
                piece,
                leading_shorthand: _,
            } => {
                // If there is not a piece currently in place, this segment is too long.
                let Some(p) = piece else {
                    return Err(Error::SegmentTooLong);
                };
                // If the piece is done, we are on to the next segment.
                if let Some(segment) = p.push(digit) {
                    segments[*curr] = segment;
                    *piece = None;
                    *curr += 1;
                }
                // If we have read all of our pieces, mark this reader as finished.
                if *curr == NUM_PIECES {
                    let addr = Ipv6Addr::from_segments(*segments);
                    Finished { addr }
                } else {
                    return Ok(());
                }
            }
            // An address is too long if we previously finished and are still receiving data.
            Finished { .. } => return Err(Error::TooLong),
        };

        Ok(())
    }

    /// Returns the address.
    pub(crate) const fn finish(self) -> Result<Ipv6Addr, Error> {
        use Inner::*;
        let Self { inner } = self;
        match inner {
            // If the address already filled the reader, return the address.
            Finished { addr } => Ok(addr),
            // If we are still "in progress", we have some additional inspection to perform.
            InProgress {
                mut segments,
                mut curr,
                mut piece,
                leading_shorthand,
            } => {
                // Check what data has been read into the current piece.
                match piece.take() {
                    // If nothing is here, we already finished reading it.
                    None => {}
                    // If we found a `:` but no trailing piece, this isn't a valid address.
                    Some(p) if p.is_empty() => return Err(Error::TooShort),
                    // Otherwise, put the last piece into position.
                    Some(p) => {
                        let segment = p.finish();
                        segments[curr] = segment;
                        curr += 1;
                    }
                }
                // Now, check how many pieces have been read, to figure out whether we need to
                // shift the segments over to account for a leading `::` shorthand sequence.
                match curr {
                    // We can't have 8 segments *and* a `::` sequence.
                    NUM_PIECES if leading_shorthand => Err(Error::Shorthand),
                    // If we have 8 segments, we can return the address.
                    NUM_PIECES => Ok(Ipv6Addr::from_segments(segments)),
                    curr => {
                        // Shift the pieces over as needed if the address began with `::`.
                        let amt = NUM_PIECES - curr;
                        let segments = Self::shift_values_right(segments, amt);
                        let addr = Ipv6Addr::from_segments(segments);
                        Ok(addr)
                    }
                }
            }
            // An empty reader cannot return an address.
            Initialized => Err(Error::IsEmpty),
            // A single `:` is not a valid IPv6 address.
            StartCompression => Err(Error::TooShort),
        }
    }

    /// Shifts the values in an array of [`Segments`] right by `amt` positions.
    ///
    /// # Panics
    ///
    /// In debug builds, this function panics if `amt` is 8 or more, or 0.
    ///
    /// In debug builds, panics if any non-zero values would be shifted out-of-bounds.
    const fn shift_values_right(segments: Segments, amt: usize) -> Segments {
        debug_assert!(
            amt < NUM_PIECES,
            "can't shift segments 8 or more positions."
        );
        debug_assert!(amt > 0, "shifting 0 positions is a no-op, likely a bug.");

        let mut out = [0; NUM_PIECES];
        let (mut i_orig, mut i_shifted) = (0, amt);
        while i_shifted < NUM_PIECES {
            out[i_shifted] = segments[i_orig];
            i_orig += 1;
            i_shifted += 1;
        }

        #[cfg(debug_assertions)]
        while i_orig < NUM_PIECES {
            debug_assert!(
                segments[i_orig] == 0,
                "non-zero value shifted out-of-bounds, likely a bug."
            );
            i_orig += 1;
        }

        out
    }
}

#[cfg(test)]
mod reader_tests {
    use super::*;

    /// Testing interfaces for use in unit tests.
    impl Reader {
        /// Pushes an unparsed [`char`] onto the reader.
        ///
        /// # Panics
        ///
        /// This is a helper for tests. It panics if provided an invalid character that does not
        /// parse into a valid [`Character`].
        fn push_char(&mut self, c: char) -> Result<(), Error> {
            let character = Character::from_char(c).unwrap();
            self.push(character)
        }

        /// Returns `Some(true)` if this reader encountered a leading `::` sequence.
        ///
        /// Returns `None` if that is not known yet, or if the address was already parsed.
        fn leading_shorthand(&self) -> Option<bool> {
            let Self { inner } = self;
            match inner {
                Inner::Initialized => None,
                Inner::StartCompression => None,
                Inner::InProgress {
                    leading_shorthand, ..
                } => Some(*leading_shorthand),
                Inner::Finished { addr: _ } => None,
            }
        }

        /// Returns the segment at the provided position.
        ///
        /// Returns `None` if that is not known yet, or if the address was already parsed.
        fn get_segment(&self, i: usize) -> Option<u16> {
            let Self { inner } = self;
            match inner {
                Inner::Initialized => None,
                Inner::StartCompression => None,
                Inner::InProgress { segments, .. } => Some(segments[i]),
                Inner::Finished { .. } => None,
            }
        }
    }

    /// Show that we can read an example address from RFC4291 § 2.2.
    #[test]
    fn reads_simple_example_address() {
        const INPUT: &str = "ABCD:EF01:2345:6789:ABCD:EF01:2345:6789";
        let mut reader = Reader::new();
        for (i, c) in INPUT.chars().enumerate() {
            println!("i={i} c={c}");
            reader.push_char(c).unwrap();
        }
        assert_eq!(reader.finish().unwrap(), INPUT.parse::<Ipv6Addr>().unwrap());
    }

    /// Show that we can read a address that elides some leading zeroes.
    #[test]
    fn reads_simple_address_with_leading_zeroes_elided() -> Result<(), Error> {
        const INPUT: &str = "::ABCD:EF01:2345:6789:ABCD:EF01:2345";
        let mut reader = Reader::new();
        for c in INPUT.chars() {
            reader.push_char(c)?;
        }
        assert_eq!(reader.finish().unwrap(), INPUT.parse::<Ipv6Addr>().unwrap());
        Ok(())
    }

    /// Show that we can read a address that elides some trailing zeroes.
    #[test]
    fn reads_simple_address_with_trailing_zeroes_elided() -> Result<(), Error> {
        const INPUT: &str = "ABCD:EF01:2345:6789:ABCD:EF01:2345::";
        let mut reader = Reader::new();
        for c in INPUT.chars() {
            reader.push_char(c)?;
        }
        assert_eq!(reader.finish().unwrap(), INPUT.parse::<Ipv6Addr>().unwrap());
        Ok(())
    }

    /// Show that we can read a piece of an address.
    #[test]
    fn reads_one_piece() -> Result<(), Error> {
        {
            let mut reader = Reader::new();
            reader.push_char('1')?;
            reader.push_char('2')?;
            reader.push_char('3')?;
            assert_eq!(reader.get_segment(0), Some(0x0000)); // piece is still in progress...
            reader.push_char('4')?;
            assert_eq!(reader.get_segment(0), Some(0x1234)); // piece has been read!
        }
        {
            let mut reader = Reader::new();
            reader.push_char('1')?;
            reader.push_char('2')?;
            reader.push_char('3')?;
            assert_eq!(reader.get_segment(0), Some(0x0000)); // piece is still in progress...
            reader.push_char(':')?;
            assert_eq!(reader.get_segment(0), Some(0x0123)); // piece has been read!
        }
        {
            let mut reader = Reader::new();
            reader.push_char('1')?;
            assert_eq!(reader.get_segment(0), Some(0x0000)); // piece is still in progress...
            reader.push_char(':')?;
            assert_eq!(reader.get_segment(0), Some(0x0001)); // piece has been read!
        }
        Ok(())
    }

    /// Show that we identify a leading `::` sequence.
    #[test]
    fn identifies_leading_shorthand_indicator() -> Result<(), Error> {
        {
            let mut reader = Reader::new();
            assert_eq!(reader.leading_shorthand(), None);
            reader.push_char('0')?;
            assert_eq!(reader.leading_shorthand(), Some(false));
        }
        {
            let mut reader = Reader::new();
            assert_eq!(reader.leading_shorthand(), None);
            reader.push_char(':')?;
            assert_eq!(reader.leading_shorthand(), None);
            reader.push_char(':')?;
            assert_eq!(reader.leading_shorthand(), Some(true));
        }
        Ok(())
    }

    /// Reject an address that is missing its final piece.
    #[test]
    fn reject_address_with_missing_final_piece() -> Result<(), Error> {
        const INPUT: &str = "ABCD:EF01:2345:6789:ABCD:EF01:2345:";
        let mut reader = Reader::new();
        for c in INPUT.chars() {
            reader.push_char(c)?;
        }
        reader.finish().unwrap_err();
        Ok(())
    }
}

#[cfg(test)]
mod shift_values_right_tests {
    use super::Reader;

    #[test]
    fn shift_7_segments_by_1() {
        let input = [1, 2, 3, 4, 5, 6, 7, 0_u16];
        let shifted = Reader::shift_values_right(input, 1);
        assert_eq!(shifted, [0, 1, 2, 3, 4, 5, 6, 7]);
    }

    #[test]
    fn shift_1_segments_by_7() {
        let input = [1, 0, 0, 0, 0, 0, 0, 0_u16];
        let shifted = Reader::shift_values_right(input, 7);
        assert_eq!(shifted, [0, 0, 0, 0, 0, 0, 0, 1]);
    }

    #[test]
    fn shift_4_segments_by_4() {
        let input = [1, 2, 3, 4, 0, 0, 0, 0_u16];
        let shifted = Reader::shift_values_right(input, 4);
        assert_eq!(shifted, [0, 0, 0, 0, 1, 2, 3, 4]);
    }

    #[test]
    #[should_panic]
    fn shift_7_segments_by_2_panics() {
        let input = [1, 2, 3, 4, 5, 6, 7, 0_u16];
        let _ = Reader::shift_values_right(input, 2);
    }

    #[test]
    #[should_panic]
    fn shift_1_segments_by_8_panics() {
        let input = [1, 0, 0, 0, 0, 0, 0, 0_u16];
        let _ = Reader::shift_values_right(input, 8);
    }

    #[test]
    #[should_panic]
    fn shift_1_segments_by_0_panics() {
        let input = [1, 0, 0, 0, 0, 0, 0, 0_u16];
        let _ = Reader::shift_values_right(input, 0);
    }
}
