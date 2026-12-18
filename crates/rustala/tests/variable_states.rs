//! Variable states beyond Catala's tests.

use rustala::runtime::Error;
use rustala::{rustala, Integer, Money};

/// The first state of an input is what the caller gives; later states are
/// defined in the scope. `input output` returns the last state.
mod input_states {
    use super::*;
    rustala! {
      declaration scope Tax:
        input output income content money
          state declared
          state capped
          state rounded
        output declared_income content money

      scope Tax:
        definition income state capped equals
          if income > $1,000 then $1,000 else income
        definition income state rounded equals income - $0.50
        definition declared_income equals income state declared

      declaration scope Caller:
        input amount content money
        output result content money

      scope Caller:
        definition result equals (output of Tax with { -- income: amount }).income
    }

    #[test]
    fn states_apply_in_order() {
        let out = tax(&TaxIn { income: Money::from_cents(250_000) }).unwrap();
        assert_eq!(out.income, Money::from_cents(99_950));
        assert_eq!(out.declared_income, Money::from_cents(250_000));
    }

    #[test]
    fn output_of_sets_the_first_state() {
        let out = caller(&CallerIn { amount: Money::from_cents(10_000) }).unwrap();
        assert_eq!(out.result, Money::from_cents(9_950));
    }
}

/// A condition with states: each state is false unless a rule says otherwise.
mod condition_states {
    use super::*;
    rustala! {
      declaration scope Eligibility:
        input age content integer
        input student content boolean
        output eligible condition
          state by_age
          state final

      scope Eligibility:
        rule eligible state by_age under condition age >= 18 consequence fulfilled
        rule eligible state final under condition eligible and not student consequence fulfilled
    }

    #[test]
    fn each_state_reads_the_previous_one() {
        let run = |age: i64, student| eligibility(&EligibilityIn { age: Integer::from(age), student }).unwrap().eligible;
        assert!(run(20, false));
        assert!(!run(20, true));
        assert!(!run(10, false));
    }
}

/// A function with states: inside a later state, the name calls the
/// previous state's function.
mod function_states {
    use super::*;
    rustala! {
      declaration scope F:
        output f content integer depends on x content integer
          state base
          state doubled
        output result content integer

      scope F:
        definition f of x state base equals x + 1
        definition f of x state doubled equals (f of x) * 2
        definition result equals (f of 3) + (f state base of 3)
    }

    #[test]
    fn calls_resolve_to_states() {
        // (3 + 1) * 2 + (3 + 1)
        assert_eq!(f(&FIn {}).unwrap().result, 12.into());
    }
}

/// Exceptions, assertions and a name bound by `let` that hides the variable.
mod mixed {
    use super::*;
    rustala! {
      declaration scope A:
        input big content boolean
        output x content integer
          state start
          state end

      scope A:
        label base definition x state start equals 1
        exception base definition x state start under condition big consequence equals 100
        definition x state end equals let x equals x + 1 in x * 10
        assertion x state start < x
    }

    #[test]
    fn works() {
        assert_eq!(a(&AIn { big: false }).unwrap().x, 20.into());
        assert_eq!(a(&AIn { big: true }).unwrap().x, 1010.into());
    }
}

/// An intermediate state with no applicable definition is an error, named
/// as Catala names the state.
mod missing {
    use super::*;
    rustala! {
      declaration scope A:
        input on content boolean
        output x content integer
          state first
          state second

      scope A:
        definition x state first under condition on consequence equals 1
        definition x state second equals x + 1
    }

    #[test]
    fn names_the_state() {
        match a(&AIn { on: false }) {
            Err(Error::NoDefinitionApplies { variable }) => assert_eq!(variable, "x@first"),
            other => panic!("expected no definition, got {other:?}"),
        }
    }
}
