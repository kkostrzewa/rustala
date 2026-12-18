//! Scope blocks under a condition: `scope S under condition c:`. Catala's
//! test suite has none; the expected values follow Catala's desugaring
//! (compiler/desugared/from_surface.ml, `merge_conditions` and
//! `process_assert`): `c` is and-ed with each definition's own condition,
//! and an assertion becomes `if c then assertion else true`.

use rustala::runtime::Error;
use rustala::{rustala, Integer};

rustala! {
  declaration scope Benefit:
    input age content integer
    input income content money
    output amount content money
    output eligible condition
    internal adult condition

  scope Benefit:
    rule adult under condition age >= 18 consequence fulfilled
    definition amount equals $0

  scope Benefit under condition adult:
    exception definition amount under condition income < $1,000 consequence equals $500
    rule eligible fulfilled
    assertion income >= $0

  scope Benefit under condition adult and income >= $1,000:
    exception definition amount equals $100
}

fn run(age: i64, income_cents: i64) -> Result<BenefitOut, Error> {
    benefit(&BenefitIn { age: Integer::from(age), income: rustala::Money::from_cents(income_cents) })
}

#[test]
fn definitions_apply_only_under_the_block_condition() {
    let child = run(10, 0).unwrap();
    assert_eq!((child.amount, child.eligible), (rustala::Money::from_cents(0), false));
    let poor = run(30, 50_000).unwrap();
    assert_eq!((poor.amount, poor.eligible), (rustala::Money::from_cents(50_000), true));
    let rich = run(30, 500_000).unwrap();
    assert_eq!((rich.amount, rich.eligible), (rustala::Money::from_cents(10_000), true));
}

#[test]
fn assertions_are_checked_only_under_the_block_condition() {
    // A child's negative income passes: the assertion is under `adult`.
    assert!(run(10, -100).is_ok());
    assert!(matches!(run(30, -100), Err(Error::AssertionFailed { .. })));
}
