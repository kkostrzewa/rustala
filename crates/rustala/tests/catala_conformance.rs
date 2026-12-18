//! Catala's own tests of exceptions and default logic, ported to Rustala.
//!
//! Source: https://github.com/CatalaLang/catala (Apache-2.0), commit
//! a7142e887b2e3d72ea75768249263248944abc54, folders `tests/exception` and
//! `tests/default`. Each module names the file it ports.
//!
//! Assertions marked "Catala:" check the result recorded in that file's
//! `catala test-scope` output. Assertions marked "derived:" check inputs the
//! Catala test does not run; their expected values are worked out by hand
//! from Catala's rules.
//!
//! Catala tests that call a scope from a `#[test]` scope (`f scope Foo`,
//! `definition f.y equals 2`) are ported as Rust calls with the same inputs,
//! since Rustala has no scope calls yet. Programs Catala rejects before
//! running are in `compile_fail/catala_*.rs`.

use rustala::runtime::Error;
use rustala::{rustala, Decimal, Money};

fn conflict_lines(err: Error) -> Vec<u32> {
    match err {
        Error::Conflict { applicable, .. } => applicable.iter().map(|i| i.line).collect(),
        other => panic!("expected a conflict, got {other:?}"),
    }
}

/// tests/exception/good/exception.catala_en
mod exception {
    use super::*;
    rustala! {
      declaration scope A:
        context output x content integer
      scope A:
        label base_x
        definition x equals 0
        exception base_x
        definition x under condition 42 = 42 consequence equals 1
    }

    #[test]
    fn catala() {
        assert_eq!(a(&AIn { x: None }).unwrap().x, 1.into());
    }
}

/// tests/exception/good/exceptions_squared.catala_en
mod exceptions_squared {
    use super::*;
    rustala! {
      declaration scope A:
        context output x content integer
      scope A:
        label base_x
        definition x equals 0
        label exception_x
        exception base_x
        definition x equals 1
        exception exception_x
        definition x equals 2
    }

    #[test]
    fn catala() {
        assert_eq!(a(&AIn { x: None }).unwrap().x, 2.into());
    }
}

/// tests/exception/good/duplicate_labels.catala_en
mod duplicate_labels {
    use super::*;
    rustala! {
      declaration scope A:
        context output x content integer
        context output y content integer
      scope A:
        label base_x
        definition x under condition y >= 0 consequence equals -1
        label base_x
        definition x under condition y <= 0 consequence equals 1
        exception base_x
        definition x under condition y = 0 consequence equals 0
        definition y equals 0
    }

    #[test]
    fn catala() {
        let out = a(&AIn { x: None, y: None }).unwrap();
        assert_eq!((out.x, out.y), (0.into(), 0.into()));
    }

    #[test]
    fn derived() {
        // y = 3: only the first base_x definition applies.
        assert_eq!(a(&AIn { x: None, y: Some(3.into()) }).unwrap().x, (-1).into());
        // y = -3: only the second.
        assert_eq!(a(&AIn { x: None, y: Some((-3).into()) }).unwrap().x, 1.into());
        // The caller's value for a context variable wins.
        assert_eq!(a(&AIn { x: Some(7.into()), y: None }).unwrap().x, 7.into());
    }
}

/// tests/exception/good/grouped_exceptions.catala_en
///
/// Catala defines `person` with a structure literal, which Rustala cannot
/// parse yet, so the test passes the same person as the context value.
mod grouped_exceptions {
    use super::*;
    rustala! {
      declaration structure Person:
        data age content integer
        data disabled content boolean

      declaration scope Benefit:
        context output person content Person
        context output benefit content money

      /// ## Article 1
      /// If the person is less than 25 years old, then the benefit is $1000.
      scope Benefit:
        label benefits_base_case
        definition benefit under condition person.age <= 25 consequence equals $1000

      /// ## Article 2
      /// If the person is more than 25 years old, then the benefit is $500.
      scope Benefit:
        label benefits_base_case
        definition benefit under condition person.age > 25 consequence equals $500

      /// ## Article 3
      /// If the person is disabled, the benefit is equal to $2000.
      scope Benefit:
        exception benefits_base_case
        definition benefit under condition person.disabled consequence equals $2000
    }

    fn benefit_for(age: i64, disabled: bool) -> Money {
        let person = Person { age: age.into(), disabled };
        benefit(&BenefitIn { person: Some(person), benefit: None }).unwrap().benefit
    }

    #[test]
    fn catala() {
        assert_eq!(benefit_for(26, true).to_string(), "$2,000.00");
    }

    #[test]
    fn derived() {
        assert_eq!(benefit_for(20, false).to_string(), "$1,000.00");
        assert_eq!(benefit_for(30, false).to_string(), "$500.00");
    }
}

/// tests/exception/good/groups_of_exceptions.catala_en
mod groups_of_exceptions {
    use super::*;
    rustala! {
      declaration scope Foo:
        input y content integer
        output x content integer

      scope Foo:
        label base definition x under condition
          y = 0
        consequence equals 0

        label base definition x under condition
          y = 1
        consequence equals 1

        label intermediate exception base definition x under condition
          y = 2
        consequence equals 2

        label intermediate exception base definition x under condition
          y = 3
        consequence equals 3

        exception intermediate definition x under condition
          y = 4
        consequence equals 4

        exception intermediate definition x under condition
          y = 5
        consequence equals 5
    }

    fn x_for(y: i64) -> Result<rustala::Integer, Error> {
        foo(&FooIn { y: y.into() }).map(|out| out.x)
    }

    #[test]
    fn catala() {
        assert_eq!(x_for(2).unwrap(), 2.into());
    }

    #[test]
    fn derived() {
        for y in 0..=5 {
            assert_eq!(x_for(y).unwrap(), y.into());
        }
        assert_eq!(x_for(6), Err(Error::NoDefinitionApplies { variable: "x" }));
    }
}

/// tests/exception/good/same_label_two_variables.catala_en
mod same_label_two_variables {
    use super::*;
    rustala! {
      declaration scope A:
        context output x content integer
        context output y content integer
        context output z content integer
      scope A:
        label base
        definition x equals -1
        label base
        definition y equals 1
        exception base
        definition x under condition z = 0 consequence equals 0
        definition z equals 0
    }

    #[test]
    fn catala() {
        let out = a(&AIn { x: None, y: None, z: None }).unwrap();
        assert_eq!((out.x, out.y, out.z), (0.into(), 1.into(), 0.into()));
    }
}

/// tests/exception/good/split_unlabeled_exception.catala_en
mod split_unlabeled_exception {
    use super::*;
    rustala! {
      declaration scope A:
        context output x content integer
      scope A:
        definition x equals 0
      scope A:
        exception
        definition x equals 1
    }

    #[test]
    fn catala() {
        assert_eq!(a(&AIn { x: None }).unwrap().x, 1.into());
    }
}

/// tests/exception/good/two_exceptions_same_outcome.catala_en
mod two_exceptions_same_outcome {
    use super::*;
    rustala! {
      declaration scope A:
        output x content integer
        internal y content integer
        internal z content integer
      scope A:
        label base
        definition x equals -1
        definition y equals 0
        definition z equals 0
        exception base
        definition x under condition y = 0 consequence equals 0
        exception base
        definition x under condition z = 0 consequence equals 0
    }

    #[test]
    fn catala() {
        assert_eq!(a(&AIn {}).unwrap().x, 0.into());
    }
}

/// tests/exception/good/two_unlabeled_exceptions.catala_en
mod two_unlabeled_exceptions {
    use super::*;
    rustala! {
      declaration scope A:
        context output x content integer
        context output y content integer
      scope A:
        definition x equals 0
        exception
        definition x equals 1
        definition y equals 2
        exception
        definition y equals 3
    }

    #[test]
    fn catala() {
        let out = a(&AIn { x: None, y: None }).unwrap();
        assert_eq!((out.x, out.y), (1.into(), 3.into()));
    }
}

/// tests/exception/good/unlabeled_exception.catala_en
mod unlabeled_exception {
    use super::*;
    rustala! {
      declaration scope A:
        context output x content integer
      scope A:
        definition x equals 0
        exception
        definition x equals 1
    }

    #[test]
    fn catala() {
        assert_eq!(a(&AIn { x: None }).unwrap().x, 1.into());
    }
}

/// tests/exception/good/unsorted_unlabeled_exceptions.catala_en
mod unsorted_unlabeled_exceptions {
    use super::*;
    rustala! {
      declaration scope A:
        context output x content integer
        context output y content integer
      scope A:
        exception
        definition x equals 1
        exception
        definition y equals 2
        definition x equals 0
        definition y equals 3
    }

    #[test]
    fn catala() {
        let out = a(&AIn { x: None, y: None }).unwrap();
        assert_eq!((out.x, out.y), (1.into(), 2.into()));
    }
}

/// tests/exception/good/context_with_default.catala_en
///
/// Catala's `Bar` overrides `foo.x` under a condition that never holds, so
/// `Foo`'s own rule applies; here the caller passes no override.
mod context_with_default {
    use super::*;
    rustala! {
      declaration scope Foo:
        context output x condition
      scope Foo:
        rule x fulfilled
    }

    #[test]
    fn catala() {
        assert!(foo(&FooIn { x: None }).unwrap().x);
    }

    #[test]
    fn derived() {
        assert!(!foo(&FooIn { x: Some(false) }).unwrap().x);
    }
}

/// A `condition` with no applicable rule is false. Not from Catala's test
/// folders: derived from the meaning of `condition`.
mod condition_defaults_to_false {
    use super::*;
    rustala! {
      declaration scope A:
        input n content integer
        output big condition
        output small condition
      scope A:
        rule big under condition n > 10 consequence fulfilled
        label base rule small under condition n < 5 consequence fulfilled
        exception base rule small under condition n = 0 consequence not fulfilled
    }

    #[test]
    fn derived() {
        let at = |n: i64| {
            let out = a(&AIn { n: n.into() }).unwrap();
            (out.big, out.small)
        };
        assert_eq!(at(20), (true, false));
        assert_eq!(at(7), (false, false));
        assert_eq!(at(3), (false, true));
        assert_eq!(at(0), (false, false));
    }
}

/// tests/exception/good/double_definition.catala_en and
/// tests/default/good/multiple_definitions.catala_en: identical definitions
/// (Catala warns; Rustala cannot warn from a macro yet).
mod double_definition {
    use super::*;
    rustala! {
      declaration scope A:
        output x content integer
      scope A:
        definition x equals 1
        definition x equals 1
    }

    #[test]
    fn catala() {
        assert_eq!(a(&AIn {}).unwrap().x, 1.into());
    }
}

/// tests/default/good/no_conflict.catala_en
mod no_conflict {
    use super::*;
    rustala! {
      declaration scope B:
        output r content integer
      scope B:
        label e1
        definition r
        equals
          1
        label e2 exception e1
        definition r
        under condition 0 < 0
        consequence equals
          2
        label e3 exception e1
        definition r
        under condition 0 >= 0
        consequence equals
          3
    }

    #[test]
    fn catala() {
        assert_eq!(b(&BIn {}).unwrap().r, 3.into());
    }
}

/// tests/default/good/undef_internal.catala_en: an internal variable that is
/// never defined and never read is accepted (Catala warns).
mod undef_internal {
    use super::*;
    rustala! {
      declaration scope A:
        context x content integer
        internal y content integer
        output z content integer
      scope A:
        definition z equals x
    }

    #[test]
    fn catala() {
        assert_eq!(a(&AIn { x: Some(42.into()) }).unwrap().z, 42.into());
    }
}

/// tests/exception/bad/two_exceptions.catala_en: two exceptions with
/// different results conflict at runtime.
mod two_exceptions {
    use super::*;
    rustala! {
      declaration scope A:
        output x content integer
      scope A:
        label base_x
        definition x equals 0
        exception base_x
        definition x equals 1
        exception base_x
        definition x equals 2
    }

    #[test]
    fn catala() {
        let source: Vec<&str> = include_str!("catala_conformance.rs").lines().collect();
        let lines = conflict_lines(a(&AIn {}).unwrap_err());
        // Both exceptions are reported, each at its `exception` line, followed by its definition.
        assert_eq!(lines.len(), 2);
        let text = |n: u32| source[n as usize - 1].trim();
        assert_eq!([text(lines[0]), text(lines[1])], ["exception base_x"; 2]);
        assert_eq!([text(lines[0] + 1), text(lines[1] + 1)], ["definition x equals 1", "definition x equals 2"]);
    }
}

/// tests/default/bad/conflict.catala_en
mod conflict {
    use super::*;
    rustala! {
      declaration scope A:
        output x content integer
      scope A:
        definition x under condition true consequence equals 1
        definition x under condition true consequence equals 0
    }

    #[test]
    fn catala() {
        assert_eq!(conflict_lines(a(&AIn {}).unwrap_err()).len(), 2);
    }
}

/// tests/default/bad/empty_with_rules.catala_en
mod empty_with_rules {
    use super::*;
    rustala! {
      declaration scope A:
        output x content integer
        output y content integer
      scope A:
        definition y equals 1
        definition x under condition y = 2 consequence equals 1
        definition x under condition y = 3 consequence equals 1
        definition x under condition y = 4 consequence equals 1
    }

    #[test]
    fn catala() {
        assert_eq!(a(&AIn {}), Err(Error::NoDefinitionApplies { variable: "x" }));
    }
}

/// tests/exception/bad/multi_same_result.catala_en: definitions with the
/// same consequence are merged, so only different consequences conflict.
mod multi_same_result {
    use super::*;
    rustala! {
      declaration scope A:
        input case content integer
        output taux content decimal
      scope A:
        definition taux
        under condition case = 1
        consequence equals 50%
        definition taux
        under condition case = 2
        consequence equals 30% // <- no conflict expected here
        definition taux
        under condition case = 3
        consequence equals 40% // <- no conflict expected here
        definition taux
        under condition case = 4
        consequence equals 50%
        definition taux
        under condition case = 5
        consequence equals 30%
        definition taux
        under condition case = 6
        consequence equals 30% // <- this line
        definition taux
        under condition case > 5
        consequence equals 40% // <- and this one conflict when case = 6
    }

    fn taux_for(case: i64) -> Result<Decimal, Error> {
        a(&AIn { case: case.into() }).map(|out| out.taux)
    }

    #[test]
    fn catala() {
        assert_eq!(conflict_lines(taux_for(6).unwrap_err()).len(), 2);
    }

    #[test]
    fn derived() {
        let pct = Decimal::percent;
        assert_eq!(taux_for(1).unwrap(), pct(50));
        assert_eq!(taux_for(2).unwrap(), pct(30));
        assert_eq!(taux_for(3).unwrap(), pct(40));
        assert_eq!(taux_for(7).unwrap(), pct(40));
    }
}
