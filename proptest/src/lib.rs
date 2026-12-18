//! Property testing facilities.
//!
//! This submodule contains interfaces used for writing property tests with the [`proptest`] crate.

/// Strategy implementations for generating arbitrary IPv6 addresses.
mod address;
pub use self::address::*;

/// Strategy implementations for generating arbitrary IPv6 address pieces.
mod piece;
pub use self::piece::*;

/// Constants used elsewhere throughout this library.
mod constants {
    /// An IPv6 address contains up to eight 16-bit "pieces".
    ///
    /// Shorthand allows for leading zeroes to be elided using `::`, but we may expect to encounter up
    /// to this many distinct pieces of hexadecimal data.
    pub(crate) const NUM_PIECES: usize = 8;
}
