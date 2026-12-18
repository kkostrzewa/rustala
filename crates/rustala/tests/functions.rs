//! Functions (`depends on`) beyond what Catala's own tests check.

use rustala::runtime::Error;
use rustala::{rustala, Decimal, Func, Integer};

rustala! {
  declaration enumeration Status:
    -- Single
    -- Couple content integer

  declaration scope Callee:
    context output f content integer depends on x content integer
    output at_minus_one content integer
    output at_two content integer

  scope Callee:
    definition f of x equals x + 1
    definition at_minus_one equals f of -1
    definition at_two equals f of 2

  /// A caller's definition of a `context` function applies to some
  /// arguments; the callee's own definition applies to the others.
  declaration scope Caller:
    sub scope Callee
    output at_minus_one content integer
    output at_two content integer
    internal times_seven content integer depends on x content integer
    output whole content integer

  scope Caller:
    definition times_seven of x equals x * 7
    definition sub.f of x under condition x > 0 consequence equals x * 100
    definition at_minus_one equals sub.at_minus_one
    definition at_two equals sub.at_two
    definition whole equals (output of Callee with { -- f: times_seven }).at_minus_one

  /// Labels, exceptions, a match on a parameter and a sub-scope read from
  /// inside a function.
  declaration scope Allowance:
    sub scope Callee
    internal rate content integer
    output amount content integer depends on status content Status, children content integer
    output for_couple content integer

  scope Allowance:
    definition rate equals 10
    label base
    definition amount of status, children equals
      match status with pattern
      -- Single : rate * children
      -- Couple content income : rate * children + income
    exception base
    definition amount of status, children under condition children >= 3
      consequence equals sub.at_two * children
    definition for_couple equals amount of Couple content 5, 1

  declaration scope Lazy:
    output f content decimal depends on x content integer
    output g content integer depends on x content integer

  scope Lazy:
    definition f of x equals 1 / x
    definition g of x under condition x > 0 consequence equals x
}

#[test]
fn context_function_falls_back_per_argument() {
    let out = caller(&CallerIn {}).unwrap();
    assert_eq!(out.at_two, Integer::from(200));
    assert_eq!(out.at_minus_one, Integer::from(0));
    // A function passed whole with `output of ... with` applies everywhere.
    assert_eq!(out.whole, Integer::from(-7));
}

#[test]
fn context_function_from_rust() {
    let only_positive = Func::new(|x: Integer| Ok((x > 0.into()).then(|| x * 10)));
    let out = callee(&CalleeIn { f: Some(only_positive) }).unwrap();
    assert_eq!(out.at_two, Integer::from(20));
    assert_eq!(out.at_minus_one, Integer::from(0));
    assert_eq!(out.f.call(3.into()), Ok(30.into()));
}

#[test]
fn exceptions_and_patterns_in_functions() {
    let out = allowance(&AllowanceIn {}).unwrap();
    assert_eq!(out.for_couple, Integer::from(15));
    assert_eq!(out.amount.call((Status::Single, 2.into())), Ok(20.into()));
    assert_eq!(out.amount.call((Status::Single, 3.into())), Ok(9.into()));
}

#[test]
fn errors_happen_when_called() {
    let out = lazy(&LazyIn {}).unwrap();
    assert_eq!(out.f.call(4.into()), Ok("0.25".parse::<Decimal>().unwrap()));
    assert!(matches!(out.f.call(0.into()), Err(Error::DivisionByZero { .. })));
    assert_eq!(out.g.call(0.into()), Err(Error::NoDefinitionApplies { variable: "g" }));
}
