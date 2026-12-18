use proptest::{
    arbitrary::Arbitrary,
    strategy::{self, Strategy, ValueTree},
    test_runner::{TestRng, TestRunner},
};

impl Arbitrary for Ipv6AddrSegment {
    type Parameters = ();
    type Strategy = Ipv6AddrSegmentStrategy;
    fn arbitrary_with((): Self::Parameters) -> Self::Strategy {
        Ipv6AddrSegmentStrategy {}
    }
}

/// A structure representing an arbitrary IPv6 address segment.
///
/// This consists of a `u16` value, and the number of leading zeroes to print the value with.
#[derive(Debug)]
pub struct Ipv6AddrSegment {
    leading_zeroes: u8,
    segment: u16,
}

/// A strategy for generating text segments of an IPv6 address.
///
/// This will generate values between `0` and `FFFF`, with and without leading zeroes.
#[derive(Debug)]
pub struct Ipv6AddrSegmentStrategy {}

/// A value tree for exploring the value space of IPv6 address segments.
#[derive(Debug)]
pub struct Ipv6AddrSegmentValueTree {
    /// The number of leading zeroes to print the segment with.
    leading_zeroes: u8,
    /// The address segment in `u16`-form.
    segment: u16,
    /// An RNG for shrinking values.
    rng: TestRng,
}

impl Strategy for Ipv6AddrSegmentStrategy {
    type Tree = Ipv6AddrSegmentValueTree;
    type Value = Ipv6AddrSegment;
    fn new_tree(&self, runner: &mut TestRunner) -> strategy::NewTree<Self> {
        use rand::RngExt;

        let rng = runner.rng();
        let leading_zeroes: u8 = rng.random_range(0..=3);
        let segment: u16 = rng.random();

        Ok(Ipv6AddrSegmentValueTree {
            leading_zeroes,
            segment,
            rng: runner.new_rng(),
        })
    }
}

impl ValueTree for Ipv6AddrSegmentValueTree {
    type Value = Ipv6AddrSegment;

    fn current(&self) -> Self::Value {
        let Self {
            leading_zeroes,
            segment,
            rng: _,
        } = *self;

        Ipv6AddrSegment {
            leading_zeroes,
            segment,
        }
    }

    fn simplify(&mut self) -> bool {
        use rand::RngExt;
        let Self {
            leading_zeroes,
            segment,
            rng,
        } = self;

        if rng.random_bool(Self::P_LEADING_ZERO) {
            if *leading_zeroes == 0 {
                return false;
            } else {
                *leading_zeroes -= 1;
                return true;
            }
        }

        if *segment == 0 {
            return false;
        } else {
            *segment -= 1;
            return true;
        }
    }

    fn complicate(&mut self) -> bool {
        use rand::RngExt;
        let Self {
            leading_zeroes,
            segment,
            rng,
        } = self;

        if rng.random_bool(Self::P_LEADING_ZERO) {
            if *leading_zeroes == 3 {
                return false;
            } else {
                *leading_zeroes += 1;
                return true;
            }
        }

        if *segment == u16::MAX {
            return false;
        } else {
            *segment += 1;
            return true;
        }
    }
}

impl Ipv6AddrSegmentValueTree {
    // One way to simplify or complicate a segment is to display fewer leading zeroes.
    //
    // We should generally refrain from doing this too often however, so we weight this to only
    // be perturbed 01% of the time.
    const P_LEADING_ZERO: f64 = 0.01;
}

impl Ipv6AddrSegment {
    /// Returns the segment as a u16.
    pub fn to_u16(&self) -> u16 {
        self.segment
    }
}

impl std::fmt::Display for Ipv6AddrSegment {
    /// Convert a generated segment into a string with the prescribed number of leading zeroes.
    ///
    /// # Panics
    ///
    /// In debug builds, this function panics if more than 3 leading zeroes
    /// are set, which likely indicates a bug.
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let Self {
            segment,
            leading_zeroes,
        } = self;

        match leading_zeroes {
            0 => f.write_fmt(format_args!("{segment:X}")),
            1 => f.write_fmt(format_args!("{segment:02X}")),
            2 => f.write_fmt(format_args!("{segment:03X}")),
            3 => f.write_fmt(format_args!("{segment:04X}")),
            _ => panic!("cannot include more than 3 leading zeroes"),
        }
    }
}

#[test]
fn ipv6_addr_segment_generates_strings() {
    // Turn `0` into a string with 0-3 leading zeroes.
    assert_eq!(
        Ipv6AddrSegment {
            segment: 0,
            leading_zeroes: 0
        }
        .to_string(),
        "0"
    );
    assert_eq!(
        Ipv6AddrSegment {
            segment: 0,
            leading_zeroes: 1
        }
        .to_string(),
        "00"
    );
    assert_eq!(
        Ipv6AddrSegment {
            segment: 0,
            leading_zeroes: 2
        }
        .to_string(),
        "000"
    );
    assert_eq!(
        Ipv6AddrSegment {
            segment: 0,
            leading_zeroes: 3
        }
        .to_string(),
        "0000"
    );

    // Turn `F` into a string with 0-3 leading zeroes.
    assert_eq!(
        Ipv6AddrSegment {
            segment: 0x000F,
            leading_zeroes: 0
        }
        .to_string(),
        "F"
    );
    assert_eq!(
        Ipv6AddrSegment {
            segment: 0x000F,
            leading_zeroes: 1
        }
        .to_string(),
        "0F"
    );
    assert_eq!(
        Ipv6AddrSegment {
            segment: 0x000F,
            leading_zeroes: 2
        }
        .to_string(),
        "00F"
    );
    assert_eq!(
        Ipv6AddrSegment {
            segment: 0x000F,
            leading_zeroes: 3
        }
        .to_string(),
        "000F"
    );

    // Turn `F`, `FF`, `FFF`, and `FFFF` into strings with 0 leading zeroes.
    assert_eq!(
        Ipv6AddrSegment {
            segment: 0x000F,
            leading_zeroes: 0
        }
        .to_string(),
        "F"
    );
    assert_eq!(
        Ipv6AddrSegment {
            segment: 0x00FF,
            leading_zeroes: 0
        }
        .to_string(),
        "FF"
    );
    assert_eq!(
        Ipv6AddrSegment {
            segment: 0x0FFF,
            leading_zeroes: 0
        }
        .to_string(),
        "FFF"
    );
    assert_eq!(
        Ipv6AddrSegment {
            segment: 0xFFFF,
            leading_zeroes: 0
        }
        .to_string(),
        "FFFF"
    );
}

#[test]
#[should_panic]
fn ipv6_addr_segment_generates_strings_with_up_to_three_leading_zeroes() {
    Ipv6AddrSegment {
        segment: 0x0000,
        leading_zeroes: 4,
    }
    .to_string();
}
