//! Sub-scopes and `output of`: cases Catala's own tests do not cover.
//! Expected values are worked out from Catala's rules.

use rustala::runtime::Error;
use rustala::{rustala, Integer};

rustala! {
  declaration scope Rate:
    input income content integer
    context threshold content integer
    output rate content integer
    output half content decimal

  scope Rate:
    definition threshold equals 100
    definition rate equals if income > threshold then 2 else 1
    definition half equals 1 / (income - 50)

  declaration scope Household:
    input income content integer
    input special condition
    r scope Rate
    output rate content integer

  scope Household:
    label base
    definition r.income under condition income >= 0 consequence equals income
    exception base
    definition r.income under condition special consequence equals 0
    definition r.threshold under condition income = 7 consequence equals 5
    definition rate equals r.rate
}

fn rate_of(income: i64, special: bool) -> Result<Integer, Error> {
    household(&HouseholdIn { income: income.into(), special }).map(|out| out.rate)
}

#[test]
fn caller_definitions_follow_default_logic() {
    assert_eq!(rate_of(150, false), Ok(2.into()));
    // The exception to `base` applies.
    assert_eq!(rate_of(150, true), Ok(1.into()));
    // The caller's `r.threshold` applies, and overrides the callee's.
    assert_eq!(rate_of(7, false), Ok(2.into()));
}

#[test]
fn a_required_input_with_no_applicable_definition_is_an_error() {
    assert_eq!(rate_of(-1, false), Err(Error::NoDefinitionApplies { variable: "r.income" }));
}

#[test]
fn errors_in_the_callee_reach_the_caller() {
    assert!(matches!(rate_of(50, false), Err(Error::DivisionByZero { .. })));
}

rustala! {
  declaration scope Flag:
    context output on condition

  scope Flag:
    rule on fulfilled

  declaration scope User:
    input off content boolean
    f scope Flag
    output on content boolean
    output direct content boolean

  scope User:
    rule f.on under condition off consequence not fulfilled
    definition on equals f.on
    definition direct equals (output of Flag with { -- on: false }).on
}

#[test]
fn context_conditions_of_sub_scopes() {
    let out = user(&UserIn { off: false }).unwrap();
    assert!(out.on);
    assert!(!out.direct);
    assert!(!user(&UserIn { off: true }).unwrap().on);
}
