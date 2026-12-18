//! Default-logic behaviour and expression features of `rustala!`.

use rustala::runtime::Error;
use rustala::{rustala, Money};

rustala! {
  declaration scope Benefit:
    input income content money
    input children content integer
    input disabled content boolean
    internal base content money
    output amount content money
    output eligible content boolean

  /// ## Article 1
  /// The amount is the base, unless article 2 or article 3 says otherwise.
  /// It is defined before the base it uses: order does not matter.
  scope Benefit:
    label art1 definition amount equals base
    definition eligible equals income < $20,000 and not (children = 0)

  /// ## Article 2
  /// The base is $1,000.50 per child, and $250 more for a disabled person.
  scope Benefit:
    definition base equals
      $1,000.50 * (if disabled then 1.0 else 1.0) * 1.0
        + (if disabled then $250 else $0)

  /// ## Article 3
  /// With more than two children the amount doubles.
  scope Benefit:
    label art3 exception art1 definition amount
      under condition children > 2
      consequence equals base * 2.0

  /// ## Article 4
  /// With more than five children the amount is $10,000.
  scope Benefit:
    exception art3 definition amount
      under condition children > 5
      consequence equals $10,000

  /// ## Article 5
  /// With an income above $1,000,000 nothing is paid.
  scope Benefit:
    exception art1 definition amount
      under condition income > $1,000,000
      consequence equals $0
}

fn run(income: &str, children: i64, disabled: bool) -> Result<BenefitOut, Error> {
    benefit(&BenefitIn {
        income: income.parse().unwrap(),
        children: children.into(),
        disabled,
    })
}

#[test]
fn base_case_reads_a_later_definition() {
    let out = run("$10,000", 1, false).unwrap();
    assert_eq!(out.amount, Money::from_cents(100_050));
    assert!(out.eligible);
}

#[test]
fn literals_and_if_then_else() {
    assert_eq!(run("$10,000", 1, true).unwrap().amount.to_string(), "$1,250.50");
}

#[test]
fn exception_and_nested_exception() {
    assert_eq!(run("$10,000", 3, false).unwrap().amount.to_string(), "$2,001.00");
    assert_eq!(run("$10,000", 6, false).unwrap().amount.to_string(), "$10,000.00");
}

#[test]
fn boolean_operators() {
    assert!(!run("$10,000", 0, false).unwrap().eligible);
    assert!(!run("$30,000", 1, false).unwrap().eligible);
}

#[test]
fn two_exceptions_to_the_same_label_conflict_and_name_their_articles() {
    let err = run("$2,000,000", 3, false).unwrap_err();
    let Error::Conflict { variable, applicable } = &err else { panic!("expected a conflict, got {err:?}") };
    assert_eq!(*variable, "amount");
    let headings: Vec<&str> = applicable.iter().map(|i| i.law.lines().next().unwrap()).collect();
    assert_eq!(headings, ["## Article 3", "## Article 5"]);
    assert!(applicable.iter().all(|i| i.file.ends_with("semantics.rs") && i.line > 0));
    let message = err.to_string();
    assert!(message.contains("## Article 3 [label art3]"), "{message}");
}

#[test]
fn source_lines_point_at_the_rustala_definitions() {
    let err = run("$2,000,000", 3, false).unwrap_err();
    let Error::Conflict { applicable, .. } = err else { unreachable!() };
    let source = include_str!("semantics.rs");
    let line_of = |needle: &str| source.lines().position(|l| l.trim_start().starts_with(needle)).unwrap() as u32 + 1;
    assert_eq!(applicable[0].line, line_of("label art3 exception art1"));
    assert_eq!(applicable[1].line, line_of("exception art1 definition amount"));
}
