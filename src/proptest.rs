use proptest::{
    strategy::{self, Strategy},
    test_runner::TestRunner,
};

#[derive(Debug)]
pub struct ValidIpv6AddrStrStrategy {}

/// A strategy for generating text segments of an IPv6 address.
///
/// This will generate values between `0` and `FFFF`, with and without leading zeroes.
#[derive(Debug)]
pub struct ValidIpv6AddrSegmentStrategy {}

impl Strategy for ValidIpv6AddrStrStrategy {
    type Tree = ();
    type Value = String;
    fn new_tree(&self, runner: &mut TestRunner) -> strategy::NewTree<Self> {
        todo!()
    }
}
