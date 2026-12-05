use super::*;

/// We can generate an arbitrary hexadecimal digit.
impl Arbitrary for HexadecimalDigit {
    type Parameters = ();
    type Strategy = HexadecimalDigitStrategy;
    fn arbitrary_with((): Self::Parameters) -> Self::Strategy {
        HexadecimalDigitStrategy {}
    }
}

/// A strategy for generating a [`HexadecimalDigit`].
#[derive(Debug)]
pub(crate) struct HexadecimalDigitStrategy {}

/// A [`ValueTree`] created by [`HexadecimalDigitStrategy`].
#[derive(Debug)]
pub(crate) struct HexadecimalDigitValueTree {
    digit: HexadecimalDigit,
}

impl Strategy for HexadecimalDigitStrategy {
    type Tree = HexadecimalDigitValueTree;
    type Value = HexadecimalDigit;
    fn new_tree(&self, runner: &mut TestRunner) -> strategy::NewTree<Self> {
        use rand::RngExt;
        let rng = runner.rng();

        let value: u8 = rng.random_range(0..16);
        let digit = HexadecimalDigit::from_u8(value).unwrap();

        Ok(HexadecimalDigitValueTree { digit })
    }
}

impl ValueTree for HexadecimalDigitValueTree {
    type Value = HexadecimalDigit;
    fn current(&self) -> Self::Value {
        self.digit
    }

    fn simplify(&mut self) -> bool {
        use HexadecimalDigit::*;
        let mut out = true;
        let new = match self.digit {
            Zero => {
                out = false; // There is no more simplification to perform.
                Zero
            }
            One => Zero,
            Two => One,
            Three => Two,
            Four => Three,
            Five => Four,
            Six => Five,
            Seven => Six,
            Eight => Seven,
            Nine => Eight,
            Ten => Nine,
            Eleven => Ten,
            Twelve => Eleven,
            Thirteen => Twelve,
            Fourteen => Thirteen,
            Fifteen => Fourteen,
        };
        self.digit = new;
        out
    }

    fn complicate(&mut self) -> bool {
        use HexadecimalDigit::*;
        let mut out = true;
        let new = match self.digit {
            Zero => One,
            One => Two,
            Two => Three,
            Three => Four,
            Four => Five,
            Five => Six,
            Six => Seven,
            Seven => Eight,
            Eight => Nine,
            Nine => Ten,
            Ten => Eleven,
            Eleven => Twelve,
            Twelve => Thirteen,
            Thirteen => Fourteen,
            Fourteen => Fifteen,
            Fifteen => {
                out = false; // There is no more complication to perform.
                Fifteen
            }
        };
        self.digit = new;
        out
    }
}

/// Checks that [`HexadecimalDigitStrategy`] and [`HexadecimalDigitValueTree`] properly walk the
/// values that a hexadecimal value can represent.
#[test]
fn hexadecimal_digit_strategy_check_can_simplify_and_complicate() {
    let mut runner = TestRunner::new(test_runner::Config::default());
    let mut strategy = HexadecimalDigitStrategy {}.new_tree(&mut runner).unwrap();

    for _ in 0..15 {
        if !strategy.simplify() {
            break;
        }
    }
    assert!(!strategy.simplify(), "can simplify back to zero");
    assert_eq!(strategy.current(), HexadecimalDigit::Zero);

    for i in 0..15 {
        let digit = strategy.current();
        assert_eq!(digit.to_digit(), i);
        assert!(strategy.complicate(), "can complicate i={i}");
    }

    assert!(!strategy.complicate(), "cannot continue to complicate");
    assert_eq!(strategy.current(), HexadecimalDigit::Fifteen);
    assert!(!strategy.complicate(), "cannot continue to complicate");
    assert_eq!(strategy.current(), HexadecimalDigit::Fifteen);

    for i in 0..15 {
        let digit = strategy.current();
        let expected = 15 - i;
        assert_eq!(digit.to_digit(), expected);
        assert!(strategy.simplify(), "can simplify i={i}");
    }

    assert!(!strategy.simplify(), "cannot continue to simplify");
    assert_eq!(strategy.current(), HexadecimalDigit::Zero);
    assert!(!strategy.simplify(), "cannot continue to simplify");
    assert_eq!(strategy.current(), HexadecimalDigit::Zero);
}

/// Checks that [`HexadecimalDigitStrategy`] creates [`HexadecimalDigitValueTree`]s that start at
/// a random hexadecimal value.
#[test]
fn hexadecimal_digit_strategy_check_has_random_initial_value() {
    use std::collections::HashMap;
    const ALOT: usize = 512;

    let mut runner = TestRunner::new(test_runner::Config::default());

    let mut values = HashMap::<HexadecimalDigit, u8>::new();
    for _ in 0..ALOT {
        let strategy = HexadecimalDigitStrategy {}.new_tree(&mut runner).unwrap();
        let initial = strategy.current();
        let value = values.entry(initial).or_default();
        *value += 1;
    }

    // Show that we generated at least one of each digit.
    use HexadecimalDigit::*;
    for digit in [
        Zero, One, Two, Three, Four, Five, Six, Seven, Eight, Nine, Ten, Eleven, Twelve, Thirteen,
        Fourteen, Fifteen,
    ] {
        assert!(
            values[&digit] > 0,
            "strategy did not generate a value tree at {digit:?}"
        );
    }
}
