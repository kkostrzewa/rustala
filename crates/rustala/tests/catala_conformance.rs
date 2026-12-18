//! Catala's own tests of exceptions and default logic, ported to Rustala.
//!
//! Source: https://github.com/CatalaLang/catala (Apache-2.0), commit
//! a7142e887b2e3d72ea75768249263248944abc54, folders `tests/exception`,
//! `tests/default`, `tests/enum`, and the division tests in `tests/arithmetic`,
//! `tests/dec` and `tests/money`. Each module names the file it ports.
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
use rustala::{rustala, Decimal, Integer, Money};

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

/// tests/enum/good/simple.catala_en
mod enum_simple {
    use super::*;
    rustala! {
      declaration enumeration E:
        -- Case1 content integer
        -- Case2

      declaration scope A:
        context output x content E
        context output y content integer

      scope A:
        definition x equals Case1 content 2
        definition y equals match x with pattern
          -- Case1 content i : 42
          -- Case2 : 43
    }

    #[test]
    fn catala() {
        let out = a(&AIn { x: None, y: None }).unwrap();
        assert_eq!(out.x, E::Case1(2.into()));
        assert_eq!(out.y, 42.into());
    }

    #[test]
    fn derived() {
        assert_eq!(a(&AIn { x: Some(E::Case2), y: None }).unwrap().y, 43.into());
    }
}

/// tests/enum/good/disambiguated_cases.catala_en
mod enum_disambiguated_cases {
    use super::*;
    rustala! {
      declaration enumeration E:
        -- Case1

      declaration enumeration F:
        -- Case1 content integer
        -- Case2

      declaration scope A:
        context output e content E
        context output f content F
        context output x content integer

      scope A:
        definition e equals E.Case1
        definition f equals F.Case1 content 2
        definition x equals match f with pattern
          -- F.Case1 content i : i
          -- Case2 : 3
    }

    #[test]
    fn catala() {
        let out = a(&AIn { e: None, f: None, x: None }).unwrap();
        assert_eq!(out.e, E::Case1);
        assert_eq!(out.f, F::Case1(2.into()));
        assert_eq!(out.x, 2.into());
    }
}

/// tests/enum/good/quick_pattern_check.catala_en
mod enum_quick_pattern_check {
    use super::*;
    rustala! {
      declaration enumeration E:
        -- Case1 content integer
        -- Case2

      declaration scope A:
        context output x content E
        context output y content boolean
        context output z content boolean

      scope A:
        definition x equals Case1 content 2
        definition y equals x with pattern Case1
        definition z equals x with pattern Case2
    }

    #[test]
    fn catala() {
        let out = a(&AIn { x: None, y: None, z: None }).unwrap();
        assert_eq!(out.x, E::Case1(2.into()));
        assert!(out.y);
        assert!(!out.z);
    }
}

/// tests/enum/good/wildcard.catala_en
#[allow(non_camel_case_types)]
mod enum_wildcard {
    use super::*;
    rustala! {
      declaration enumeration E:
        -- Case1 content integer
        -- Case2
        -- Case3

      declaration scope Simple_case:
        context output x content E
        context output y content integer

      scope Simple_case:
        definition x equals Case1 content 2
        definition y equals match x with pattern
          -- Case2 : 42
          -- anything : 31

      declaration scope Simple_case_2:
        context output x content E
        context output y content integer

      scope Simple_case_2:
        definition x equals Case3
        definition y equals match x with pattern
          -- Case2 : 42
          -- Case1 content i : i
          -- anything : 31
    }

    #[test]
    fn catala() {
        let out = simple_case(&Simple_caseIn { x: None, y: None }).unwrap();
        assert_eq!((out.x, out.y), (E::Case1(2.into()), 31.into()));
        let out = simple_case_2(&Simple_case_2In { x: None, y: None }).unwrap();
        assert_eq!((out.x, out.y), (E::Case3, 31.into()));
    }

    #[test]
    fn derived() {
        let y = |x| simple_case_2(&Simple_case_2In { x: Some(x), y: None }).unwrap().y;
        assert_eq!(y(E::Case1(7.into())), 7.into());
        assert_eq!(y(E::Case2), 42.into());
    }
}

/// tests/enum/bad/useless_wildcard.catala_en: an unreachable wildcard is
/// only a warning in Catala (Rustala does not warn), and the program runs.
mod enum_useless_wildcard {
    use super::*;
    rustala! {
      declaration enumeration E:
        -- Case1
        -- Case2

      declaration scope A:
        context output x content E
        context output y content integer

      scope A:
        definition x equals Case1
        definition y equals match x with pattern
          -- Case1 : 42
          -- Case2 : 42
          -- anything : 31
    }

    #[test]
    fn catala() {
        let out = a(&AIn { x: None, y: None }).unwrap();
        assert_eq!((out.x, out.y), (E::Case1, 42.into()));
    }
}

/// tests/enum/good/impossible.catala_en
mod enum_impossible {
    use super::*;
    rustala! {
      declaration enumeration E:
        -- Case1 content integer
        -- Case2

      declaration scope A:
        context output x content E
        context output y content integer

      scope A:
        definition x equals Case1 content 2
        definition y equals match x with pattern
          -- Case1 content i : 42
          -- Case2 : impossible
    }

    #[test]
    fn catala() {
        let out = a(&AIn { x: None, y: None }).unwrap();
        assert_eq!((out.x, out.y), (E::Case1(2.into()), 42.into()));
    }
}

/// tests/enum/bad/impossible.catala_en: reaching `impossible` is an error at
/// runtime. Catala's custom `#[error.message = ...]` attribute is left out.
mod enum_impossible_reached {
    use super::*;
    rustala! {
      declaration enumeration E:
        -- Case1 content integer
        -- Case2

      declaration scope A:
        context output x content E
        context output y content integer

      scope A:
        definition x equals Case2
        definition y equals match x with pattern
          -- Case1 content i : 42
          -- Case2 : impossible
    }

    #[test]
    fn catala() {
        let source: Vec<&str> = include_str!("catala_conformance.rs").lines().collect();
        match a(&AIn { x: None, y: None }) {
            Err(Error::Impossible { line, .. }) => {
                assert_eq!(source[line as usize - 1].trim(), "-- Case2 : impossible")
            }
            other => panic!("expected an impossible error, got {other:?}"),
        }
    }
}

/// tests/enum/good/match_params.catala_en, scope `S`. Catala's `integer of`
/// conversion is not supported yet, so the arms add values of one type only;
/// the binding forms (one variable, a tuple of variables, the whole tuple
/// and `t.N`) are the ones Catala's test uses.
mod enum_match_params {
    use super::*;
    rustala! {
      declaration enumeration Bob:
        -- Zero
        -- One content integer
        -- Two content (money, integer)
        -- Three content (decimal, money, integer)

      declaration scope S:
        context output param content Bob
        output o1 content integer
        output o2 content integer
        output o3 content money

      scope S:
        definition param equals Three content (12.12, $12.12, 12)
        definition o1 equals
          match param with pattern
          -- Zero: 0
          -- One content x: x
          -- Two content (a, x): x
          -- Three content (a, b, x): x
        definition o2 equals
          match param with pattern
          -- Zero: 0
          -- One content x: x
          -- Two content t2: t2.2
          -- Three content t3: t3.3 + t3.3
        definition o3 equals
          match param with pattern
          -- Two content (m, i): m
          -- Three content (d, m, i): m * d
          -- anything: $0
    }

    fn run(param: Option<Bob>) -> SOut {
        s(&SIn { param }).unwrap()
    }

    #[test]
    fn derived() {
        let out = run(None);
        assert_eq!(out.param, Bob::Three(("12.12".parse().unwrap(), Money::from_cents(1212), 12.into())));
        assert_eq!((out.o1, out.o2), (12.into(), 24.into()));
        // $12.12 * 12.12 = $146.8944, rounded to the cent.
        assert_eq!(out.o3, Money::from_cents(14689));
        let out = run(Some(Bob::Two((Money::from_cents(500), 6.into()))));
        assert_eq!((out.o1, out.o2, out.o3), (6.into(), 6.into(), Money::from_cents(500)));
        let out = run(Some(Bob::Zero));
        assert_eq!((out.o1, out.o2, out.o3), (0.into(), 0.into(), Money::from_cents(0)));
    }
}

/// tests/enum/good/match_params.catala_en, scope `S2`: `with pattern`, with
/// and without bindings, and `and` conditions that read the bindings.
/// Catala builds a list; Rustala has no lists, so each element is an output.
mod enum_match_params_test_pattern {
    use super::*;
    rustala! {
      declaration enumeration Bob:
        -- Zero
        -- One content integer
        -- Two content (money, integer)
        -- Three content (decimal, money, integer)

      declaration scope S2:
        internal param content Bob
        output o1 content boolean
        output o2 content boolean
        output o3 content boolean
        output o4 content boolean
        output o5 content boolean
        output o6 content boolean
        output o7 content boolean
        output o8 content boolean

      scope S2:
        definition param equals Three content (12.12, $12.12, 12)
        definition o1 equals param with pattern One
        definition o2 equals param with pattern Three
        definition o3 equals param with pattern One content x
        definition o4 equals param with pattern Three content t
        definition o5 equals param with pattern Three content t and t = (12.12, $12.12, 12)
        definition o6 equals param with pattern Three content (x, y, z) and x = 44.44
        definition o7 equals param with pattern Three content (x, y, z) and y = $12.12
        definition o8 equals param with pattern Three content (x, y, z) and y = $12.12 and x = 12.12
    }

    #[test]
    fn catala() {
        let o = s2(&S2In {}).unwrap();
        assert_eq!(
            [o.o1, o.o2, o.o3, o.o4, o.o5, o.o6, o.o7, o.o8],
            [false, true, false, true, true, false, true, true]
        );
    }
}

/// tests/enum/good/or_pattern.catala_en. Catala maps each pattern over a list
/// of values; Rustala has no lists, so the scope takes one value at a time.
mod enum_or_pattern {
    use super::*;
    rustala! {
      declaration enumeration E:
        -- A content integer
        -- B content integer
        -- C content (integer, money)
        -- D content (money, integer)
        -- F
        -- G

      declaration scope S:
        input v content E
        output no_binding content integer
        output swapped_binding content integer
        output swapped_money content money
        output with_wildcard content integer
        output pattern_test content boolean

      scope S:
        definition no_binding equals
          match v with pattern
          -- A or B: 1
          -- C or D or F: 2
          -- G: 3
        definition swapped_binding equals
          match v with pattern
          -- C content (x, y) or D content (y, x): x * 10
          -- A content x or B content x: x
          -- F or G: 0
        definition swapped_money equals
          match v with pattern
          -- C content (x, y) or D content (y, x): y
          -- anything: $0
        definition with_wildcard equals
          match v with pattern
          -- A or B: 1
          -- anything: 0
        definition pattern_test equals
          v with pattern (A content x or B content x) and x > 1
    }

    #[test]
    fn catala() {
        let m = |units: i64| Money::from_units(units);
        let values = [E::A(1.into()), E::B(2.into()), E::C((3.into(), m(4))), E::D((m(5), 6.into())), E::F, E::G];
        let outs: Vec<SOut> = values.into_iter().map(|v| s(&SIn { v }).unwrap()).collect();
        let col = |f: fn(&SOut) -> Integer| outs.iter().map(f).collect::<Vec<_>>();
        let ints = |xs: [i64; 6]| xs.map(Integer::from).to_vec();
        assert_eq!(col(|o| o.no_binding.clone()), ints([1, 1, 2, 2, 2, 3]));
        assert_eq!(col(|o| o.with_wildcard.clone()), ints([1, 1, 0, 0, 0, 0]));
        assert_eq!(outs.iter().map(|o| o.pattern_test).collect::<Vec<_>>(), [false, true, false, false, false, false]);
        // Catala computes `x * 10 + integer of y`: [1; 2; 34; 65; 0; 0]. Rustala
        // has no `integer of` yet, so the integer and money parts are separate
        // outputs.
        assert_eq!(col(|o| o.swapped_binding.clone()), ints([1, 2, 30, 60, 0, 0]));
        assert_eq!(outs.iter().map(|o| o.swapped_money.clone()).collect::<Vec<_>>(), [0, 0, 4, 5, 0, 0].map(m));
    }
}

/// Not from Catala's test folders, derived from its desugaring
/// (`compiler/desugared/from_surface.ml`): a pattern may bind the content of
/// a case that has none, and gets the unit value. Rustala must accept it.
mod enum_bind_unit_content {
    use super::*;
    rustala! {
      declaration enumeration E:
        -- Case1 content integer
        -- Case2
        -- Case3

      declaration scope A:
        input e content E
        output y content integer

      scope A:
        definition y equals match e with pattern
          -- Case1 content i : i
          -- Case2 content x or Case3 content x : 0
    }

    #[test]
    fn derived() {
        assert_eq!(a(&AIn { e: E::Case1(5.into()) }).unwrap().y, 5.into());
        assert_eq!(a(&AIn { e: E::Case3 }).unwrap().y, 0.into());
    }
}

/// tests/arithmetic/good/priorities.catala_en. Catala's `assertion v = 3` is
/// checked in Rust, since Rustala has no `assertion` yet.
mod arithmetic_priorities {
    use super::*;
    rustala! {
      declaration scope A:
        output w content integer
        output x content integer
        output y content integer
        output z content decimal
        output v content integer

      scope A:
        definition w equals 4 - 2 - 2
        definition x equals 4 - (2 - 2)
        definition y equals 4 - 2 - -2
        definition z equals 200 / 2 * 4.0 - 50.0 / - (5.0 - 20 / 2)
        definition v equals (4 - (2 - 2)) - 1
    }

    #[test]
    fn catala() {
        let out = a(&AIn {}).unwrap();
        assert_eq!((out.w, out.x, out.y, out.v), (0.into(), 4.into(), 4.into(), 3.into()));
        assert_eq!(out.z, "390.0".parse().unwrap());
    }
}

/// tests/dec/good/simple.catala_en. Catala prints `z = 19.377,955…` and
/// `k = 0.333,333…`; Rustala keeps the exact fractions.
mod dec_simple {
    use super::*;
    rustala! {
      declaration scope A:
        context output x content decimal
        context output y content decimal
        context output z content decimal
        output k content decimal

      scope A:
        definition x equals 84.648665
        definition y equals 4.368297
        definition z equals x / y
        definition k equals 1/3
    }

    #[test]
    fn catala() {
        let out = a(&AIn { x: None, y: None, z: None }).unwrap();
        assert_eq!(out.x, "84.648665".parse().unwrap());
        assert_eq!(out.y, "4.368297".parse().unwrap());
        let ratio = |n: &str, d: &str| &n.parse::<Decimal>().unwrap() / &d.parse::<Decimal>().unwrap();
        assert_eq!(out.z, ratio("84648665", "4368297"));
        assert_eq!(out.k, ratio("1", "3"));
    }
}

/// tests/dec/good/infinite_precision.catala_en. Catala prints `a = -0.000,000…`.
mod dec_infinite_precision {
    use super::*;
    rustala! {
      declaration scope A:
        context output x content decimal
        context output y content decimal
        context output z content decimal
        context output a content decimal

      scope A:
        definition x equals 84.64866565265689623
        definition y equals - 4.36829778705320654980
        definition z equals 654265429805103220650980650.5705405106540
        definition a equals x / (y * (x + y) * (x * x * z * z))
    }

    #[test]
    fn catala() {
        let out = a(&AIn { x: None, y: None, z: None, a: None }).unwrap();
        assert_eq!(out.y, "-4.36829778705320654980".parse().unwrap());
        let zero: Decimal = "0".parse().unwrap();
        let minus_millionth: Decimal = "-0.000001".parse().unwrap();
        assert!(out.a < zero && out.a > minus_millionth, "a = {}", out.a);
    }
}

/// tests/money/good/simple.catala_en
mod money_simple {
    use super::*;
    rustala! {
      declaration scope A:
        context output x content money
        context output y content money
        context output z content money

      scope A:
        definition x equals $123.54
        definition y equals $8548,650.96
        definition z equals $250,000,000 * ((x / y) * 0.2 %)
    }

    #[test]
    fn catala() {
        let out = a(&AIn { x: None, y: None, z: None }).unwrap();
        assert_eq!(out.x, Money::from_cents(12354));
        assert_eq!(out.y, Money::from_cents(854_865_096));
        assert_eq!(out.z, Money::from_cents(723));
    }
}

/// tests/arithmetic/bad/division_by_zero.catala_en. Catala runs these
/// programs and fails with "a value is being used as denominator in a
/// division and it computed to zero", so Rustala must compile them and
/// return an error.
mod division_by_zero {
    use super::*;
    rustala! {
      declaration scope Int:
        output i content decimal

      scope Int:
        definition i equals 1 / 0

      declaration scope Dec:
        output i content decimal

      scope Dec:
        definition i equals 1.0 / 0.0

      declaration scope Money:
        output i content decimal

      scope Money:
        definition i equals $10.0 / $0.0
    }

    fn line_of(result: Result<Decimal, Error>) -> String {
        let source: Vec<&str> = include_str!("catala_conformance.rs").lines().collect();
        match result {
            Err(Error::DivisionByZero { line, .. }) => source[line as usize - 1].trim().to_string(),
            other => panic!("expected division by zero, got {other:?}"),
        }
    }

    #[test]
    fn catala() {
        assert_eq!(line_of(int(&IntIn {}).map(|o| o.i)), "definition i equals 1 / 0");
        assert_eq!(line_of(dec(&DecIn {}).map(|o| o.i)), "definition i equals 1.0 / 0.0");
        assert_eq!(line_of(money(&MoneyIn {}).map(|o| o.i)), "definition i equals $10.0 / $0.0");
    }
}
