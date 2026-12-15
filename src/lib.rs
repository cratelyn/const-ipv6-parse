//! Compile-time [`Ipv6Addr`] parsing.
//!
//! See [`parse()`] and [`parse_static()`] for more.
//!
//! # Examples
//!
//! This can parse an IPv6 address at compile time.
//!
//! ```
//! const IP: std::net::Ipv6Addr = const_ipv6_parse::parse_static("2001:DB8:0:0:8:800:200C:417A");
//! ```
//!
//! Shorthand form with leading zeroes elided is supported.
//!
//! ```
//! const LOOPBACK: std::net::Ipv6Addr = const_ipv6_parse::parse_static("::1");
//! ```
//!
//! Eliding trailing zeroes is also supported.
//!
//! ```
//! const LOOPBACK: std::net::Ipv6Addr = const_ipv6_parse::parse_static("2001:DB8::");
//! ```

/// Parsing errors.
///
/// See [`Error`] for more.
mod error;

/// An IPv6 address [`Reader`][reader::Reader].
///
/// This reader reads characters one at a time, until an IPv6 address has been read.
mod reader;

/// Facilities for reading a "piece" of an IPv6 address.
///
/// See [`Piece`][piece::Piece].
mod piece;

/// Types representing individual characters characters in an IPv6 address.
///
/// See [`Character`][character::Character] and [`HexadecimalDigit`][character::HexadecimalDigit].
mod character;

/// Integration test suite.
#[cfg(test)]
mod tests;

/// Property testing facilities.
///
/// This submodule contains interfaces used for writing property tests with the [`proptest`] crate.
#[cfg(test)]
mod proptest;

/// Property test suite.
#[cfg(test)]
mod proptests;

pub use self::error::Error;

use {
    self::{character::Character, reader::Reader},
    std::net::Ipv6Addr,
};

/// Parses an [`Ipv6Addr`] from a slice of bytes.
///
/// # Panics
///
/// This function panics if it is provided a string that is not a valid string representation of
/// an [`Ipv6Addr`]. To parse an address without panicking in the result of an error, use
/// [`parse()`].
pub const fn parse_static(addr: &str) -> Ipv6Addr {
    match parse(addr) {
        Ok(ip) => ip,
        _ => panic!("invalid IPv6 address"),
    }
}

/// Parses an [`Ipv6Addr`] from a slice of bytes.
pub const fn parse(addr: &str) -> Result<Ipv6Addr, Error> {
    // First, perform some simple validity checks.
    //
    // We can dismiss any strings with unicode, empty strings, or anything that seems obviously too
    // short, or too long.
    let addr = match addr {
        addr if addr.is_empty() => {
            return Err(Error::IsEmpty);
        }
        addr if addr.len() < constants::MIN_LEN => {
            return Err(Error::TooShort);
        }
        addr if addr.len() > constants::MAX_LEN => {
            return Err(Error::TooLong);
        }
        _ => {
            // Confirm that this provided string is an ASCII string, and convert it into bytes.
            //
            // NB: We do this so that we can freely index into the string. We cannot do that
            // generally for Unicode strings, but we confirmed above that this is an ASCII string.
            // This is helpful since we are in `const` time, and don't have access to niceties
            // like `str::chars()`.
            let addr = addr.as_bytes();
            if addr.is_ascii() {
                addr
            } else {
                return Err(Error::IsNotAscii);
            }
        }
    };

    // Now, it's time to read the address. Parse each character, then push it onto our reader.
    let mut reader = Reader::new();
    let mut i = 0_usize;
    while i < addr.len() {
        let character = match Character::from_char(addr[i] as char) {
            Ok(c) => c,
            Err(err) => return Err(err),
        };
        match reader.push(character) {
            Ok(()) => {}
            Err(err) => return Err(err),
        };
        i += 1;
    }

    // Return the address that we parsed.
    reader.finish()
}

/// Constants used elsewhere throughout this library.
mod constants {
    /// An IPv6 address contains up to eight 16-bit "pieces".
    ///
    /// Shorthand allows for leading zeroes to be elided using `::`, but we may expect to encounter up
    /// to this many distinct pieces of hexadecimal data.
    pub(crate) const NUM_PIECES: usize = 8;

    /// Each "piece" in an IPv6 address is 16-bits. This means a piece can consist of up to four
    /// hexadecimal characters.
    pub(crate) const MAX_HEX_IN_PIECE: usize = 4;

    /// The unspecified address is the minimum length of a string that we can accept.
    pub(crate) const MIN_LEN: usize = "::".len();

    /// A full address with no pieces elided or shorted is the longest string that we can accept.
    pub(crate) const MAX_LEN: usize = "0000:0000:0000:0000:0000:0000:0000:0000".len();
}
