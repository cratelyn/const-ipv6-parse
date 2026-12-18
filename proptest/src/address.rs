use {
    crate::{
        constants::NUM_PIECES,
        piece::{Ipv6AddrSegment, Ipv6AddrSegmentStrategy},
    },
    proptest::{
        arbitrary::Arbitrary,
        strategy::{NewTree, Strategy, ValueTree},
        test_runner::TestRunner,
    },
};

impl Arbitrary for Ipv6Addr {
    type Parameters = ();
    type Strategy = Ipv6AddrStrategy;
    fn arbitrary_with((): Self::Parameters) -> Self::Strategy {
        let repeater = || proptest::arbitrary::any::<Ipv6AddrSegment>();
        let strategies: [Ipv6AddrSegmentStrategy; NUM_PIECES] = std::iter::repeat_with(repeater)
            .take(NUM_PIECES)
            .collect::<Vec<_>>()
            .try_into()
            .expect("should collect 8 strategies");

        Self::Strategy { strategies }
    }
}

/// A structure representing a collection of 8 arbitrary IPv6 address segments.
#[derive(Debug)]
pub struct Ipv6Addr {
    segments: [Ipv6AddrSegment; NUM_PIECES],
}

/// A strategy for generating arbitrary IPv6 addresses.
#[derive(Debug)]
pub struct Ipv6AddrStrategy {
    strategies: [<Ipv6AddrSegment as Arbitrary>::Strategy; NUM_PIECES],
}

/// A value tree for exploring the value space of IPv6 addresses.
pub struct Ipv6AddrValueTree {
    trees: [<Ipv6AddrSegmentStrategy as Strategy>::Tree; NUM_PIECES],
}

impl std::fmt::Display for Ipv6Addr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        const COLON: &str = ":";
        let Self { segments } = self;

        let s = segments
            .into_iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>()
            .join(COLON);
        f.write_str(&s)
    }
}

impl Strategy for Ipv6AddrStrategy {
    type Tree = Ipv6AddrValueTree;
    type Value = Ipv6Addr;

    fn new_tree(&self, runner: &mut TestRunner) -> NewTree<Self> {
        let Self { strategies } = self;

        let mut trees = Vec::with_capacity(NUM_PIECES);
        for s in strategies {
            let tree = s.new_tree(runner)?;
            trees.push(tree);
        }
        let trees = trees.try_into().unwrap();

        Ok(Self::Tree { trees })
    }
}

impl ValueTree for Ipv6AddrValueTree {
    type Value = Ipv6Addr;

    fn current(&self) -> Self::Value {
        let Self { trees } = self;

        let mut segments = Vec::with_capacity(NUM_PIECES);
        for t in trees {
            let s = t.current();
            segments.push(s);
        }
        let segments = segments.try_into().unwrap();

        Self::Value { segments }
    }

    fn simplify(&mut self) -> bool {
        false
    }

    fn complicate(&mut self) -> bool {
        false
    }
}
