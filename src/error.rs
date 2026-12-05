use std::{error, fmt};

/// An error.
#[non_exhaustive]
#[derive(Debug)]
pub enum Error {
    InvalidCharacter(char),
    IsEmpty,
    IsNotAscii,
    TooShort,
    TooLong,
    Shorthand,
    SegmentTooLong,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCharacter(c) => f.write_fmt(format_args!("invalid character '{}'", c)),
            Self::IsEmpty => f.write_str("address is empty"),
            Self::IsNotAscii => f.write_str("address is not ascii"),
            Self::TooShort => f.write_str("address is too short"),
            Self::TooLong => f.write_str("address is too long"),
            Self::Shorthand => f.write_str("invalid use of '::' shorthand"),
            Self::SegmentTooLong => f.write_str("address segment too long"),
        }
    }
}

impl error::Error for Error {}
