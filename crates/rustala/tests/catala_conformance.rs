//! Catala's own tests of exceptions and default logic, ported to Rustala.
//!
//! Source: https://github.com/CatalaLang/catala (Apache-2.0), commit
//! a7142e887b2e3d72ea75768249263248944abc54, folders `tests/exception`,
//! `tests/default`, `tests/enum`, `tests/scope`, `tests/func`, the division tests in
//! `tests/arithmetic`, `tests/dec` and `tests/money`, and the sub-scope tests
//! in `tests/io`, `tests/struct`, `tests/trace` and `tests/name_resolution`,
//! and the top-level definition tests of `tests/name_resolution`, `tests/trace`,
//! `tests/scope` and `tests/func`, the date tests of `tests/date`,
//! `tests/typing/good/overload`, `tests/name_resolution/good/keywords`,
//! `tests/stdlib/date`, `tests/stdlib/monthyear`, `tests/stdlib/period`,
//! `tests/stdlib/money`, `tests/stdlib/rational` and
//! `tests/date/good/jour_de_la_semaine`, and the assertion tests of `tests/assertions`,
//! `tests/trace`, `tests/dec` and `tests/money`, and the list tests of
//! `tests/array`, `tests/tuples`, `tests/stdlib/list` and `tests/func`, and the
//! polymorphism (`anything of type t`) tests of `tests/typing`.
//! Each module names the file it ports.
//!
//! Assertions marked "Catala:" check the result recorded in that file's
//! `catala test-scope` output. Assertions marked "derived:" check inputs the
//! Catala test does not run; their expected values are worked out by hand
//! from Catala's rules.
//!
//! A Catala `assertion` is ported as is: the scope returns
//! `Error::AssertionFailed` if it does not hold, so a test that the scope
//! returns `Ok` checks it. Programs Catala rejects before running are in
//! `compile_fail/catala_*.rs`.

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

      declaration scope Test:
        f scope Foo
        output x content integer

      scope Test:
        definition f.y equals 2
        definition x equals f.x
    }

    fn x_for(y: i64) -> Result<rustala::Integer, Error> {
        foo(&FooIn { y: y.into() }).map(|out| out.x)
    }

    #[test]
    fn catala() {
        assert_eq!(test(&TestIn {}).unwrap().x, 2.into());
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
/// `Bar` overrides `foo.x` under a condition that never holds, so `Foo`'s
/// own rule applies.
mod context_with_default {
    use super::*;
    rustala! {
      declaration scope Foo:
        context output x condition

      declaration scope Bar:
        foo scope Foo

      scope Foo:
        rule x fulfilled

      scope Bar:
        rule foo.x under condition 1 = 2 consequence fulfilled
        assertion foo.x
    }

    #[test]
    fn catala() {
        assert!(bar(&BarIn {}).is_ok());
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
        input x content integer
        internal y content integer
        output z content integer
      scope A:
        definition z equals x

      declaration scope Test:
        output a scope A

      scope Test:
        definition a.x equals 42
    }

    #[test]
    fn catala() {
        assert_eq!(test(&TestIn {}).unwrap().a, A { z: 42.into() });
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

      declaration scope Test:
        output a scope A

      scope Test:
        definition a.case equals 6
    }

    fn taux_for(case: i64) -> Result<Decimal, Error> {
        a(&AIn { case: case.into() }).map(|out| out.taux)
    }

    #[test]
    fn catala() {
        assert_eq!(conflict_lines(test(&TestIn {}).unwrap_err()).len(), 2);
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

/// tests/arithmetic/good/priorities.catala_en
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
        assertion v = 3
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

/// tests/scope/good/art191_fix_record_name_confusion.catala_en. Catala only
/// typechecks it; derived: `ScopeB.a` is `scopeA.a`, true.
mod art191_fix_record_name_confusion {
    use super::*;
    rustala! {
      declaration scope ScopeA:
        output a content boolean

      declaration scope ScopeB:
        output a content boolean
        scopeA scope ScopeA

      scope ScopeA:
        definition a equals true

      scope ScopeB:
        definition a equals scopeA.a
    }

    #[test]
    fn derived() {
        assert!(scope_b(&ScopeBIn {}).unwrap().a);
    }
}

/// tests/scope/good/grand_parent_caller.catala_en
mod grand_parent_caller {
    use super::*;
    rustala! {
      declaration scope A:
        context output x content integer

      declaration scope B:
        a scope A
        context output y1 content integer
        context output y2 content integer

      declaration scope C:
        b scope B
        context output z1 content integer
        context output z2 content integer

      scope A:
        definition x equals 0

      scope B:
        definition a.x equals y1
        definition y1 equals 1
        definition y2 equals a.x

      scope C:
        definition b.y1 equals z1
        definition z1 equals 2
        definition z2 equals b.y2
    }

    #[test]
    fn catala() {
        assert_eq!(a(&AIn { x: None }).unwrap().x, 0.into());
        let out = b(&BIn { y1: None, y2: None }).unwrap();
        assert_eq!((out.y1, out.y2), (1.into(), 1.into()));
        let out = c(&CIn { z1: None, z2: None }).unwrap();
        assert_eq!((out.z1, out.z2), (2.into(), 2.into()));
    }
}

/// tests/scope/good/local_capture_subscope.catala_en, scope `S`: a local
/// variable named like a sub-scope hides it.
mod local_capture_subscope {
    use super::*;
    rustala! {
      declaration scope A:
        output ao content integer

      declaration scope S:
        a scope A
        output so content integer

      scope A:
        definition ao equals 99

      scope S:
        definition so equals
            let a equals A { -- ao: 42 } in
            a.ao
    }

    #[test]
    fn catala() {
        assert_eq!(s(&SIn {}).unwrap().so, 42.into());
    }
}

/// tests/scope/good/local_capture_subscope.catala_en, scope `S2`: two
/// sub-scopes of the same scope get their own inputs. Catala does not run
/// it; derived from the definitions.
mod local_capture_subscope_2 {
    use super::*;
    rustala! {
      declaration scope A2:
        input output io content integer
        output x content integer

      declaration scope S2:
        a scope A2
        b scope A2
        output c1 content integer
        output c2 content integer

      scope A2:
        definition x equals 0

      scope S2:
        definition a.io equals 1
        definition b.io equals 2
        definition c1 equals a.io
        definition c2 equals b.io
    }

    #[test]
    fn derived() {
        let out = s2(&S2In {}).unwrap();
        assert_eq!((out.c1, out.c2), (1.into(), 2.into()));
    }
}

/// tests/scope/good/out_sub_scope.catala_en
mod out_sub_scope {
    use super::*;
    rustala! {
      declaration scope A:
        input i content integer
        output o content integer
        input output io content integer

      declaration scope B:
        output a scope A
        output b content integer

      scope A:
        definition o equals i

      scope B:
        definition a.i equals 99
        definition a.io equals 100
        definition b equals a.o
    }

    #[test]
    fn catala() {
        let out = b(&BIn {}).unwrap();
        assert_eq!(out.a, A { o: 99.into(), io: 100.into() });
        assert_eq!(out.b, 99.into());
    }
}

/// tests/scope/good/scope_call.catala_en
mod scope_call {
    use super::*;
    rustala! {
      declaration scope SubFoo:
        input x content integer
        input y content integer
        output z1 content integer
        output z2 content integer

      declaration scope Foo:
        output example content integer

      scope SubFoo:
        definition z1 equals x + y
        definition z2 equals x - y

      scope Foo:
        definition example equals
          if true or false then
            let results_foo equals output of SubFoo with { -- x: 1 -- y: 2 } in
            results_foo.z1 + 1 * (output of SubFoo with { -- x: 10 -- y: 20 }).z2
          else 0
    }

    #[test]
    fn catala() {
        assert_eq!(foo(&FooIn {}).unwrap().example, (-7).into());
    }
}

/// tests/scope/good/scope_call2.catala_en: `output of` without `with`, and
/// overriding a `context` variable.
mod scope_call2 {
    use super::*;
    rustala! {
      declaration scope Toto:
        context bar content integer
        output foo content integer

      scope Toto:
        definition bar equals 1
        definition foo equals 1212 + bar

      declaration scope Titi:
        output fizz content Toto
        output fuzz content Toto
        toto scope Toto

      scope Titi:
        definition toto.bar equals 44
        definition fizz equals output of Toto
        definition fuzz equals output of Toto with {--bar: 111}
    }

    #[test]
    fn catala() {
        let out = titi(&TitiIn {}).unwrap();
        assert_eq!(out.fizz, Toto { foo: 1213.into() });
        assert_eq!(out.fuzz, Toto { foo: 1323.into() });
    }
}

/// tests/scope/good/scope_struct.catala_en: building a scope's result as a
/// structure.
mod scope_struct {
    use super::*;
    rustala! {
      declaration scope SubFoo:
        input x content integer
        input y content integer
        output z1 content integer
        output z2 content integer

      declaration scope Foo:
        output example content SubFoo

      scope SubFoo:
        definition z1 equals x + y
        definition z2 equals x - y

      scope Foo:
        definition example equals
            let results_foo equals output of SubFoo with { -- x: 1 -- y: 2 } in
            SubFoo {
              -- z1: results_foo.z1 + 1
              -- z2: results_foo.z2 + 1
            }
    }

    #[test]
    fn catala() {
        assert_eq!(foo(&FooIn {}).unwrap().example, SubFoo { z1: 4.into(), z2: 0.into() });
    }
}

/// tests/scope/good/sub_scope.catala_en
mod sub_scope {
    use super::*;
    rustala! {
      declaration scope A:
        context output a content integer
        context output b content boolean
        context output a_base content integer

      declaration scope B:
        context output a content integer
        context output b content boolean
        scopeA scope A
        scopeAbis scope A

      scope A:
        definition a_base equals 1
        definition a equals -1
        definition b equals a > 0

      scope B:
        definition a equals 42
        definition b equals scopeA.b
        definition scopeA.a under condition a > 0 consequence equals scopeAbis.a_base
    }

    #[test]
    fn catala() {
        let out = a(&AIn { a: None, b: None, a_base: None }).unwrap();
        assert_eq!((out.a, out.b, out.a_base), ((-1).into(), false, 1.into()));
        let out = b(&BIn { a: None, b: None }).unwrap();
        assert_eq!((out.a, out.b), (42.into(), true));
    }

    #[test]
    fn derived() {
        // When the caller's definition of `scopeA.a` does not apply, `A`'s own does.
        let out = b(&BIn { a: Some(0.into()), b: None }).unwrap();
        assert!(!out.b);
    }
}

/// tests/scope/good/sub_sub_scope.catala_en
mod sub_sub_scope {
    use super::*;
    rustala! {
      declaration scope A:
        context output x content integer
        context output u content boolean

      declaration scope B:
        a1 scope A
        a2 scope A
        context output y content integer

      declaration scope C:
        a scope A
        b scope B
        context output z content integer

      scope A:
       definition x equals 0
       definition u equals true

      scope B:
        definition a2.x under condition a1.u consequence equals 1
        definition y under condition a2.x = 1 consequence equals 1
        definition y under condition a2.x + 1 = 2 consequence equals 1

      scope C:
        definition a.x equals 2
        definition b.y equals 3
        definition z equals 2
    }

    #[test]
    fn catala() {
        let out = a(&AIn { x: None, u: None }).unwrap();
        assert_eq!((out.x, out.u), (0.into(), true));
        assert_eq!(b(&BIn { y: None }).unwrap().y, 1.into());
        assert_eq!(c(&CIn { z: None }).unwrap().z, 2.into());
    }
}

/// tests/io/good/subscope.catala_en
mod io_subscope {
    use super::*;
    rustala! {
      declaration scope A:
        context a content integer
        input b content integer
        output c content integer
        internal d content integer

      declaration scope B:
        a scope A

      scope A:
        definition a equals 0
        definition c equals b + d
        definition d equals 1 + a

      scope B:
        definition a.b equals 2
        assertion a.c = 3
    }

    #[test]
    fn catala() {
        assert!(b(&BIn {}).is_ok());
    }
}

/// tests/io/good/condition_only_input.catala_en: an input `condition` the
/// caller does not define is false.
mod condition_only_input {
    use super::*;
    rustala! {
      declaration scope A:
        input x condition
        output y content integer

      declaration scope B:
        a scope A

      scope A:
        definition y equals if x then 0 else 1

      scope B:
        assertion a.y = 1
    }

    #[test]
    fn catala() {
        assert!(b(&BIn {}).is_ok());
    }
}

/// tests/struct/good/nested3.catala_en
mod struct_nested3 {
    use super::*;
    rustala! {
      declaration structure S:
        data x content integer
        data y content boolean

      declaration structure T:
        data a content S
        data b content S

      declaration scope A:
        context output t content T

      declaration scope B:
        context output t content T
        a scope A
        context output out content integer

      scope A:
        definition t equals T {
          -- a : S {
            -- x : 0
            -- y : false
          }
          -- b : S {
            -- x : 1
            -- y : true
          }
        }

      scope B:
        definition t equals a.t
        definition out equals if t.a.y then t.a.x else (if t.b.y then t.b.x else 42)
    }

    #[test]
    fn catala() {
        let t = T { a: S { x: 0.into(), y: false }, b: S { x: 1.into(), y: true } };
        assert_eq!(a(&AIn { t: None }).unwrap().t, t);
        let out = b(&BIn { t: None, out: None }).unwrap();
        assert_eq!((out.t, out.out), (t, 1.into()));
    }
}

/// tests/trace/good/scopecall.catala_en, without the trace.
mod trace_scopecall {
    use super::*;
    rustala! {
      declaration scope S:
        input i content integer
        output r content integer

      scope S:
        definition r equals
          if 42 > 42 then
            -i
          else
            i

      declaration scope T:
        output result content integer

      scope T:
        definition result equals (output of S with { -- i : 123 }).r
    }

    #[test]
    fn catala() {
        assert_eq!(t(&TIn {}).unwrap().result, 123.into());
    }
}

/// tests/name_resolution/good/let_in2.catala_en: `let` shadows.
mod let_in2 {
    use super::*;
    rustala! {
      declaration scope S:
        context output a content boolean

      scope S:
         definition a equals
          let a equals false in
          let a equals a or true in
          a
    }

    #[test]
    fn catala() {
        assert!(s(&SIn { a: None }).unwrap().a);
    }
}

fn decimal(text: &str) -> Decimal {
    text.parse().unwrap()
}

/// tests/func/good/func.catala_en: a `context` function, redefined by the
/// calling scope.
mod func {
    use super::*;
    rustala! {
      /// ## Article
      declaration scope S:
        context f content integer depends on x content integer
        context b content boolean
        context output out content integer

      declaration scope R:
        s scope S
        context output r content integer

      scope S:
        definition f of x under condition (x >= x) consequence equals x + x
        definition f of x under condition not b consequence equals x * x
        definition b equals false
        definition out equals f of 5

      scope R:
        definition s.f of x equals x + x * x
        definition r equals s.out
    }

    #[test]
    fn catala() {
        assert_eq!(r(&RIn { r: None }).unwrap().r, 30.into());
    }

    /// tests/func/bad/bad_func.catala_en runs the same program's scope `S`,
    /// where both definitions of `f` apply. Catala: a conflict between lines
    /// 14 and 15, the two definitions.
    #[test]
    fn catala_bad_func() {
        let err = s(&SIn { f: None, b: None, out: None }).unwrap_err();
        let lines = conflict_lines(err);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[1], lines[0] + 1);
    }
}

/// tests/func/good/closure_conversion.catala_en: a function reading an input
/// of its scope, and functions passed to another scope, one of them top-level.
mod closure_conversion {
    use super::*;
    rustala! {
      /// ## Article
      declaration scope S:
        internal f content integer depends on y content integer
        input x content boolean
        output z content integer

      scope S:
        definition f of y equals if x then y else - y
        definition z equals f of -1

      declaration scope S2:
        output dummy content boolean
        input output cfun2 content decimal depends on x content integer

      scope S2:
        definition dummy equals false

      declaration scope S2Use:
        internal fun content decimal depends on y content integer
        output o content (S2, S2)

      declaration fun2 content decimal depends on y content integer equals y / 3

      scope S2Use:
        definition fun of y equals y / 2
        definition o equals
            (output of S2 with { -- cfun2: fun },
             output of S2 with { -- cfun2: fun2 })
    }

    // Catala's test only compiles these; the values are derived.
    #[test]
    fn derived() {
        assert_eq!(s(&SIn { x: true }).unwrap().z, (-1).into());
        assert_eq!(s(&SIn { x: false }).unwrap().z, 1.into());
        let (first, second) = s2_use(&S2UseIn {}).unwrap().o;
        assert!(!first.dummy && !second.dummy);
        assert_eq!(first.cfun2.call(5.into()), Ok(decimal("2.5")));
        assert_eq!(second.cfun2.call(6.into()), Ok(decimal("2")));
        assert_eq!(fun2(6.into()), Ok(decimal("2")));
    }
}

/// tests/func/good/closure_return.catala_en: a function as a scope's output.
mod closure_return {
    use super::*;
    rustala! {
      /// ## Article
      declaration scope S:
        output f content integer depends on y content integer
        input x content boolean

      scope S:
        definition f of y equals if x then y else - y
    }

    // derived: Catala's test only compiles it.
    #[test]
    fn derived() {
        let f = s(&SIn { x: false }).unwrap().f;
        assert_eq!(f.call(3.into()), Ok((-3).into()));
        let f = s(&SIn { x: true }).unwrap().f;
        assert_eq!(f.call(3.into()), Ok(3.into()));
    }
}

/// tests/func/good/closure_through_scope.catala_en: calling a sub-scope's
/// function output.
mod closure_through_scope {
    use super::*;
    rustala! {
      /// ## Article
      declaration scope S:
        output f content integer depends on y content integer
        input x content boolean

      declaration scope T:
        s scope S
        output y content integer

      scope S:
        definition f of y equals if x then y else - y

      scope T:
        definition s.x equals false
        definition y equals s.f of 2
    }

    #[test]
    fn catala() {
        assert_eq!(t(&TIn {}).unwrap().y, (-2).into());
    }
}

/// tests/func/good/context_func.catala_en: a caller's definition of a
/// `context` function that applies to some arguments only.
mod context_func {
    use super::*;
    rustala! {
      /// ## Test
      declaration scope A:
        context output f content integer depends on x content integer

      declaration scope B:
        input b content boolean
        a scope A

      scope A:
        definition f of x equals x + 1

      scope B:
        definition a.f of x under condition b and x > 0 consequence equals x - 1
    }

    // Catala's test only compiles it (B has no outputs). The per-argument
    // fallback it exercises is checked in tests/functions.rs.
    #[test]
    fn derived() {
        let f = a(&AIn { f: None }).unwrap().f;
        assert_eq!(f.call(1.into()), Ok(2.into()));
        b(&BIn { b: true }).unwrap();
    }
}

/// tests/func/good/param_consistency.catala_en: several definitions of a
/// function, and a function of two parameters.
mod param_consistency {
    use super::*;
    rustala! {
      declaration scope S:
        input cond content boolean
        internal f1 content decimal depends on x content integer
        output out content decimal

      scope S:
        definition f1 of x under condition cond
          consequence equals decimal of (x * 2)
        definition f1 of x under condition not cond
          consequence equals x / 2
        definition out equals f1 of 10

      declaration scope T1:
        strue scope S
        sfalse scope S
        output o1 content decimal
        output o2 content decimal

      scope T1:
        definition strue.cond equals true
        definition sfalse.cond equals false
        definition o1 equals strue.out
        definition o2 equals sfalse.out

      /// ## Multi-argument function
      declaration scope S2:
        output f content decimal depends on
          x content integer,
          y content integer

      scope S2:
        definition f of x, y equals x / y

      declaration scope T2:
        s2 scope S2
        output o content decimal

      scope T2:
        definition o equals 10.0 * s2.f of 12, 3
    }

    #[test]
    fn catala() {
        let out = t1(&T1In {}).unwrap();
        assert_eq!(out.o1, decimal("20.0"));
        assert_eq!(out.o2, decimal("5.0"));
        assert_eq!(t2(&T2In {}).unwrap().o, decimal("40.0"));
    }
}

/// tests/func/good/scope_call_func_struct_closure.catala_en: functions from
/// two different scopes stored in the same structure field.
mod scope_call_func_struct_closure {
    use super::*;
    rustala! {
      declaration structure Result:
        data r content integer depends on z content integer
        data q content integer

      declaration scope SubFoo1:
        input output x content integer
        output y content integer depends on z content integer

      declaration scope SubFoo2:
        input output x1 content integer
        input x2 content integer
        output y content integer depends on z content integer

      declaration scope Foo:
        context b content boolean
        internal r content Result
        output z content integer

      scope SubFoo1:
        definition y of z equals x + z

      scope SubFoo2:
        definition y of z equals x1 + x2 + z

      scope Foo:
        definition b equals true
        definition r equals
          if b then
            let f equals output of SubFoo1 with { -- x: 10 } in
            Result { --r: f.y --q: f.x }
          else
            let f equals output of SubFoo2 with { -- x1: 10 -- x2: 10 } in
            Result { --r: f.y --q: f.x1 }
        definition z equals r.r of 1
    }

    // derived: Catala's test only compiles it.
    #[test]
    fn derived() {
        assert_eq!(foo(&FooIn { b: None }).unwrap().z, 11.into());
        assert_eq!(foo(&FooIn { b: Some(false) }).unwrap().z, 21.into());
    }
}

/// tests/scope/good/scope_call3.catala_en: a function that calls a function
/// output of another scope.
mod scope_call3 {
    use super::*;
    rustala! {
      declaration scope HousingComputation:
        output f content integer depends on x content integer
        output result content integer

      scope HousingComputation:
        definition f of x equals (output of RentComputation).f of x
        definition result equals f of 1

      declaration scope RentComputation:
        internal g content integer depends on x content integer
        output f content integer depends on x content integer

      scope RentComputation:
        definition g of x equals x + 1
        definition f of x equals g of (x + 1)
    }

    #[test]
    fn catala() {
        let out = housing_computation(&HousingComputationIn {}).unwrap();
        assert_eq!(out.result, 3.into());
        // derived
        assert_eq!(out.f.call(10.into()), Ok(12.into()));
    }
}

/// tests/scope/good/scope_call4.catala_en: parenthesized parameters.
mod scope_call4 {
    use super::*;
    rustala! {
      declaration scope HousingComputation:
        output f1 content integer depends on (x content integer)
        output f2 content integer depends on (x content integer)
        output result1 content integer
        output result2 content integer

      scope HousingComputation:
        definition f1 of x equals (output of RentComputation).f1 of x
        definition f2 of x equals (output of RentComputation).f2 of x
        definition result1 equals f1 of 1
        definition result2 equals f2 of 1

      declaration scope RentComputation:
        internal g content integer depends on (x content integer)
        output f1 content integer depends on (x content integer)
        output f2 content integer depends on (x content integer)

      scope RentComputation:
        definition g of x equals x + 1
        definition f1 of x equals g of (x + 1)
        definition f2 of x equals g of (x + 1)
    }

    #[test]
    fn catala() {
        // Catala prints RentComputation's functions as x ↦ x + 2.
        let rent = rent_computation(&RentComputationIn {}).unwrap();
        assert_eq!(rent.f1.call(5.into()), Ok(7.into()));
        assert_eq!(rent.f2.call(5.into()), Ok(7.into()));
        // derived
        let out = housing_computation(&HousingComputationIn {}).unwrap();
        assert_eq!((out.result1, out.result2), (3.into(), 3.into()));
    }
}

/// tests/scope/good/subscope_function_arg_not_defined.catala_en: a sub-scope
/// whose `context` function the caller leaves alone.
mod subscope_function_arg_not_defined {
    use super::*;
    rustala! {
      /// ## Article
      declaration scope Callee:
        context input_v content integer depends on b content boolean
        context output output_v content integer

      declaration scope Caller:
        sub scope Callee
        context output y content integer

      scope Callee:
        definition input_v of b equals if b then 0 else 1
        definition output_v equals input_v of true + 1

      scope Caller:
        definition y equals sub.output_v
    }

    #[test]
    fn catala() {
        assert_eq!(caller(&CallerIn { y: None }).unwrap().y, 1.into());
    }
}

/// tests/scope/good/subscope_function_arg_not_defined2.catala_en: a function
/// `condition`.
mod subscope_function_arg_not_defined2 {
    use super::*;
    rustala! {
      /// ## Article
      declaration scope Callee:
        context function condition depends on x content integer
        context input_v content integer
        context output output_v condition

      declaration scope Caller:
        callee scope Callee

      scope Callee:
        rule function of x under condition x = 0 consequence fulfilled
        definition output_v equals function of input_v

      scope Caller:
        definition callee.input_v equals 0
        assertion callee.output_v
    }

    #[test]
    fn catala() {
        assert!(caller(&CallerIn {}).is_ok());
    }
}

/// tests/name_resolution/good/toplevel_defs.catala_en: top-level values and
/// functions.
mod toplevel_defs {
    use super::*;
    rustala! {
      /// ## Test basic toplevel values defs
      declaration glob1 content decimal equals 44.12

      declaration scope S:
        output a content decimal
        output b content A

      declaration structure A:
         data y content boolean
         data z content decimal

      declaration glob2 content A equals
          A { --y: glob1 >= 30.0 --z: 123.0 * 17.0 }

      scope S:
         definition a equals glob1 * glob1
         definition b equals glob2

      /// ## Test toplevel function defs
      declaration glob3 content decimal
          depends on x content money
          equals decimal of x + 10.0

      declaration scope S2:
        output a content decimal

      scope S2:
         definition a equals glob3 of $44 + 100.0

      /// ## Test function def with two args
      declaration glob4 content decimal
          depends on x content money, y content decimal
          equals decimal of x * y + 10.0

      declaration scope S3:
        output a content decimal

      scope S3:
         definition a equals 50.0 + glob4 of $44, 55.0

      /// ## Test inline defs in toplevel defs
      declaration glob5 content decimal equals
          let x equals decimal of 2 * 3.0 in
          let y equals 1000.0 in
          x * y

      declaration scope S4:
        output a content decimal

      scope S4:
         definition a equals glob5 + 1.0
    }

    #[test]
    fn catala() {
        let out = s(&SIn {}).unwrap();
        assert_eq!(out.a, decimal("1946.5744"));
        assert_eq!(out.b, A { y: true, z: decimal("2091") });
        assert_eq!(s2(&S2In {}).unwrap().a, decimal("154"));
        assert_eq!(s3(&S3In {}).unwrap().a, decimal("2480"));
        assert_eq!(s4(&S4In {}).unwrap().a, decimal("6001"));
    }

    /// Top-level definitions are Rust functions too.
    #[test]
    fn derived() {
        assert_eq!(glob1(), Ok(decimal("44.12")));
        assert_eq!(glob4(Money::from_cents(100), decimal("2")), Ok(decimal("12")));
    }
}

/// tests/name_resolution/good/toplevel_defs_simple.catala_en
mod toplevel_defs_simple {
    use super::*;
    rustala! {
      /// ## Test basic toplevel values defs
      declaration glob1 content decimal equals 44.12

      declaration scope S:
        output a content boolean

      scope S:
         definition a equals glob1 >= 30.0
    }

    #[test]
    fn catala() {
        assert!(s(&SIn {}).unwrap().a);
    }
}

/// tests/scope/good/dependency_graph_topdef.catala_en: a top-level function
/// used by a scope that another scope calls.
mod dependency_graph_topdef {
    use super::*;
    rustala! {
      declaration double content integer
        depends on x content integer
        equals x * 2

      declaration scope A:
        output a content integer

      scope A:
        definition a equals double of 21

      declaration scope B:
        output b content integer

      scope B:
        definition b equals (output of A).a + 1
    }

    // Catala's test prints only the dependency graph; the values are derived.
    #[test]
    fn derived() {
        assert_eq!(a(&AIn {}).unwrap().a, 42.into());
        assert_eq!(b(&BIn {}).unwrap().b, 43.into());
    }
}

/// tests/trace/good/funcall.catala_en, without the trace.
mod trace_funcall {
    use super::*;
    rustala! {
      declaration abs_f content integer depends on x content integer
        equals if x > 0 then x else -x

      declaration scope T:
        output result content integer

      scope T:
        definition result equals
          if 1 > 0 then
            abs_f of -42
          else
            abs_f of -32
    }

    #[test]
    fn catala() {
        assert_eq!(t(&TIn {}).unwrap().result, 42.into());
    }
}

/// tests/trace/good/exceptions.catala_en, without the trace.
mod trace_exceptions {
    use super::*;
    rustala! {
      declaration ffalse content boolean depends on x content integer equals
        false
      declaration ftrue content boolean depends on x content integer equals
        true

      declaration scope T:
        output tresult content integer

      scope T:
        label base
        definition tresult equals if ffalse of 0 then 1 else 2

        label level1
        exception base
        definition tresult under condition (ffalse of 1) consequence equals 10

        label level1
        exception base
        definition tresult under condition (ffalse of 0) consequence equals 11

        label level2
        exception level1
        definition tresult under condition (ffalse of 0) consequence equals 20
    }

    #[test]
    fn catala() {
        assert_eq!(t(&TIn {}).unwrap().tresult, 2.into());
    }
}

/// tests/trace/good/matching.catala_en, without the trace.
mod trace_matching {
    use super::*;
    rustala! {
      declaration enumeration E:
        -- A
        -- B content integer

      declaration proj content integer depends on x content E
        equals match x with pattern -- A : 0 -- B content i : i

      declaration scope T:
        output r1 content integer
        output r2 content integer

      scope T:
        definition r1 equals
          proj of A
        definition r2 equals
          proj of B content 2
    }

    #[test]
    fn catala() {
        let out = t(&TIn {}).unwrap();
        assert_eq!((out.r1, out.r2), (0.into(), 2.into()));
    }
}

/// tests/trace/good/var_context.catala_en, without the trace.
mod trace_var_context {
    use super::*;
    rustala! {
      declaration abs_f
        content integer
        depends on x content integer
        equals
          if x > 0 then x else -x

      declaration scope S:
        input i content integer
        context ic content integer
        context output oc content integer
        output sr content integer

      scope S:
        definition ic equals abs_f of 10
        definition oc equals abs_f of 100
        definition sr equals i + ic + oc

      declaration scope T:
        output r content integer

      scope T:
        definition r equals (output of S with { -- i: 1 }).sr

      declaration scope T2:
        output r content integer

      scope T2:
        definition r equals (output of S with { -- i: 2 -- ic: abs_f of 20 -- oc: 200 }).sr
    }

    #[test]
    fn catala() {
        assert_eq!(t(&TIn {}).unwrap().r, 111.into());
        assert_eq!(t2(&T2In {}).unwrap().r, 222.into());
    }
}

/// tests/name_resolution/good/unused_let_in.catala_en
mod unused_let_in {
    use super::*;
    rustala! {
      declaration scope A:
        output a content integer
        output b content integer
        output c content integer
        output d content integer

      declaration top content integer equals
        let dead_top equals 1 in
        2

      scope A:
        definition a equals
          let dead equals 1 in
          2

        definition b equals
          let alive equals 40 in
          alive + top

        definition c equals
          let (kept, dropped) equals (1, 2) in
          kept

        definition d equals
          assertion (1 + 1 = 2) in
          if false then (let forced equals 1 in impossible) else 4
    }

    #[test]
    fn catala() {
        let out = a(&AIn {}).unwrap();
        assert_eq!((out.a, out.b, out.c, out.d), (2.into(), 42.into(), 1.into(), 4.into()));
    }
}

/// The line of `catala_conformance.rs` that a date error points to, trimmed.
fn date_error_line(err: Error) -> String {
    let line = match err {
        Error::AmbiguousDateComputation { line, .. }
        | Error::UncomparableDurations { line, .. }
        | Error::DurationsNotInDays { line, .. }
        | Error::InvalidDate { line, .. } => line,
        other => panic!("expected a date error, got {other:?}"),
    };
    let source: Vec<&str> = include_str!("catala_conformance.rs").lines().collect();
    source[line as usize - 1].trim().to_string()
}

fn date(text: &str) -> rustala::Date {
    let parts: Vec<i64> = text.split('-').map(|p| p.parse().unwrap()).collect();
    rustala::Date::new(parts[0], parts[1] as u8, parts[2] as u8).unwrap()
}

fn days(n: i64) -> rustala::Duration {
    rustala::Duration::new(0, 0, n)
}

/// tests/date/good/simple.catala_en
mod date_simple {
    use super::*;
    rustala! {
      /// ## Article
      declaration scope A:
        context output x content date
        context output y content date
        context output z content duration
        output t content date

      scope A:
        definition x equals |2019-01-01|
        definition y equals |2002-09-30|
        definition z equals x - y
        definition t equals Date.last_day_of_month of x
    }

    #[test]
    fn catala() {
        let out = a(&AIn { x: None, y: None, z: None }).unwrap();
        assert_eq!(out.x, date("2019-01-01"));
        assert_eq!(out.y, date("2002-09-30"));
        assert_eq!(out.z, days(5937));
        assert_eq!(out.z.to_string(), "[5937 days]");
        assert_eq!(out.t, date("2019-01-31"));
    }

    /// derived: a caller's dates override the scope's.
    #[test]
    fn context_inputs() {
        let out = a(&AIn { x: Some(date("2024-02-10")), y: None, z: None }).unwrap();
        assert_eq!(out.z, days(7803));
        assert_eq!(out.t, date("2024-02-29"));
    }
}

/// tests/date/good/durations.catala_en
mod date_durations {
    use super::*;
    rustala! {
      /// ## Article
      declaration scope A:
        output x content date
        output y content date
        output z content boolean
        output z2 content boolean
        output z3 content duration
        output m content duration
        output m2 content duration
        output d content decimal

      scope A:
        definition x equals |2019-01-01|
        definition y equals |2002-09-30|

        definition z equals y + (x - y) = x
        definition z3 equals x - y
        definition z2 equals z3 = 5937 day

        definition m equals z3 * 2

        definition m2 equals (2 month) * 3

        definition d equals z3 / 1000 day
    }

    #[test]
    fn catala() {
        let out = a(&AIn {}).unwrap();
        assert_eq!(out.x, date("2019-01-01"));
        assert_eq!(out.y, date("2002-09-30"));
        assert!(out.z);
        assert!(out.z2);
        assert_eq!(out.z3.to_string(), "[5937 days]");
        assert_eq!(out.m.to_string(), "[11874 days]");
        assert_eq!(out.m2.to_string(), "[6 months]");
        assert_eq!(out.d, "5.937".parse().unwrap());
    }
}

/// tests/date/good/lib_use_en.catala_en
mod date_lib_use {
    use super::*;
    rustala! {
      declaration scope S:
        output a content date
        output b content (integer, integer, integer)
        output c content date
        output d content integer
        output e content integer
        output f content integer
        output g content date

      scope S:
        definition a equals Date.of_year_month_day of (2023, 2, 12)
        definition b equals Date.to_year_month_day of |2023-02-12|
        definition c equals Date.last_day_of_month of |2023-02-12|
        definition d equals Date.get_year of |2023-02-12|
        definition e equals Date.get_month of |2023-02-12|
        definition f equals Date.get_day of |2023-02-12|
        definition g equals Date.first_day_of_month of |2023-02-12|
    }

    #[test]
    fn catala() {
        let out = s(&SIn {}).unwrap();
        assert_eq!(out.a, date("2023-02-12"));
        assert_eq!(out.b, (2023.into(), 2.into(), 12.into()));
        assert_eq!(out.c, date("2023-02-28"));
        assert_eq!((out.d, out.e, out.f), (2023.into(), 2.into(), 12.into()));
        assert_eq!(out.g, date("2023-02-01"));
    }
}

/// tests/date/bad/lib_exn.catala_en. Catala runs it and fails with
/// "|0031-02-2023| is not a valid date".
mod date_lib_exn {
    use super::*;
    rustala! {
      declaration scope S:
        output a content date

      scope S:
        definition a equals Date.of_year_month_day of (31, 2, 2023)
    }

    #[test]
    fn catala() {
        let err = s(&SIn {}).unwrap_err();
        assert!(err.to_string().starts_with("|0031-02-2023| is not a valid date"), "{err}");
        assert_eq!(date_error_line(err), "definition a equals Date.of_year_month_day of (31, 2, 2023)");
    }
}

/// tests/date/good/rounding_option_en.catala_en (and rounding_option_fr,
/// the same program in French).
mod date_rounding_option {
    use super::*;
    rustala! {
      declaration scope CheckAgeIsLessThan:
        input bday content date
        input today content date
        input age content duration
        output r content boolean

      scope CheckAgeIsLessThan:
        definition r equals bday + age <= today
        date round up
        assertion |2018-05-31| - 1 month = |2018-05-01|

      declaration scope Test:
        output r content boolean

      scope Test:
        definition r equals (output of CheckAgeIsLessThan with
                            { -- bday: |2000-02-29|
                              -- today: |2018-03-01|
                              -- age: 18 year}).r
    }

    #[test]
    fn catala() {
        assert!(test(&TestIn {}).unwrap().r);
        let out = check_age_is_less_than(&CheckAgeIsLessThanIn {
            bday: date("2000-02-29"),
            today: date("2018-03-01"),
            age: rustala::Duration::new(18, 0, 0),
        })
        .unwrap();
        assert!(out.r);
    }

    /// derived: rounding up, a birthday on the 29th of February comes on the
    /// 1st of March, so the day before it the person is not yet 18.
    #[test]
    fn day_before() {
        let out = check_age_is_less_than(&CheckAgeIsLessThanIn {
            bday: date("2000-02-29"),
            today: date("2018-02-28"),
            age: rustala::Duration::new(18, 0, 0),
        })
        .unwrap();
        assert!(!out.r);
    }
}

/// tests/date/bad/rounding_option_en.catala_en (and rounding_option_fr).
/// Catala runs it and fails with "ambiguous date computation with no
/// rounding mode specified", at the `+`.
mod date_rounding_option_missing {
    use super::*;
    rustala! {
      declaration scope Test:
        internal bday content date
        internal today content date
        output ambiguous content boolean

      scope Test:
        definition bday equals |2000-02-29|
        definition today equals |2018-03-01|
        definition ambiguous equals bday + 18 year <= today
    }

    #[test]
    fn catala() {
        let err = test(&TestIn {}).unwrap_err();
        assert!(matches!(err, Error::AmbiguousDateComputation { .. }));
        assert_eq!(date_error_line(err), "definition ambiguous equals bday + 18 year <= today");
    }
}

/// tests/date/bad/uncomparable_duration.catala_en. Catala runs each scope
/// and fails with "ambiguous comparison between durations in different
/// units (e.g. months vs. days)", at the operator.
mod date_uncomparable_duration {
    use super::*;
    rustala! {
      declaration scope Lt:
        output d content boolean

      scope Lt:
        definition d equals 1 month < 2 day

      declaration scope Le:
        output d content boolean

      scope Le:
        definition d equals 1 month <= 2 day

      declaration scope Gt:
        output d content boolean

      scope Gt:
        definition d equals 1 month > 2 day

      declaration scope Ge:
        output d content boolean

      scope Ge:
        definition d equals 1 month >= 2 day
    }

    #[test]
    fn catala() {
        let errors = [lt(&LtIn {}).unwrap_err(), le(&LeIn {}).unwrap_err(), gt(&GtIn {}).unwrap_err(), ge(&GeIn {}).unwrap_err()];
        let lines: Vec<String> = errors.into_iter().map(date_error_line).collect();
        assert_eq!(
            lines,
            [
                "definition d equals 1 month < 2 day",
                "definition d equals 1 month <= 2 day",
                "definition d equals 1 month > 2 day",
                "definition d equals 1 month >= 2 day",
            ]
        );
    }
}

/// tests/typing/good/polymorphism.catala_en. `many_vars of 0` leaves the type
/// variables `a`, `d` and `e` undetermined; Rustala fixes them to `()`.
mod typing_polymorphism {
    use super::*;
    rustala! {
      declaration empty content list of anything of type t depends on x content integer equals []

      declaration t1 content list of decimal equals empty of 0

      declaration t2 content list of money equals empty of 0

      declaration not_possible content anything of type t
        depends on unit content anything of type t0
        equals content of x among [] such that 0 is minimum

      declaration identity content anything of type t
        depends on x content anything of type t
        equals x

      declaration scope S:
        output a content integer
        output b content date

      scope S:
        definition a equals identity of 12
        definition b equals identity of |2025-01-01|

      declaration pair_to_list content list of anything of type t
        depends on x content anything of type t,
                   y content anything of type t
        equals [x; y]

      declaration many_vars content (list of anything of type a,
                                     list of anything of type b,
                                     list of anything of type c,
                                     list of anything of type d,
                                     list of anything of type c,
                                     list of anything of type b,
                                     list of anything of type e)
        depends on dummy content anything of type b
        equals ([], [], [], [], [], [], [])

      declaration foo content list of date equals
        let vs equals many_vars of 0 in
        vs.3 ++ vs.5
    }

    #[test]
    fn catala() {
        assert_eq!(foo().unwrap(), Vec::<rustala::Date>::new());
        let out = s(&SIn {}).unwrap();
        assert_eq!(out.a, 12.into());
        assert_eq!(out.b, rustala::runtime::lit::date("2025", "01", "01"));
    }

    #[test]
    fn derived() {
        assert_eq!(t1().unwrap(), Vec::<Decimal>::new());
        assert_eq!(t2().unwrap(), Vec::<Money>::new());
        assert!(matches!(not_possible::<bool, Integer>(true), Err(Error::ListEmpty { .. })));
        assert_eq!(pair_to_list(true, false).unwrap(), vec![true, false]);
    }
}

/// tests/typing/good/var_loop.catala_en
mod typing_var_loop {
    use super::*;
    rustala! {
      declaration to_tuple_associated_list
        content list of (integer, anything of type t)
        depends on l content list of (integer, anything of type t)
        equals map each p among l to ((to_tuple of p.1), p.2)

      declaration to_tuple
        content integer
        depends on p content integer
        equals p

      declaration sort_
        content list of (integer, anything of type t)
        depends on p content list of (integer, anything of type t)
        equals impossible

      declaration sort_by_date
        content list of (integer, anything of type t)
        depends on l content list of (integer, anything of type t)
        equals
          sort_ of (to_tuple_associated_list of l)
    }

    #[test]
    fn derived() {
        let l: Vec<(Integer, bool)> = vec![(2.into(), true), (1.into(), false)];
        assert_eq!(to_tuple_associated_list(l.clone()).unwrap(), l);
        assert!(matches!(sort_by_date(l), Err(Error::Impossible { .. })));
    }
}

/// tests/typing/good/overload.catala_en
mod typing_overload {
    use super::*;
    rustala! {
      declaration scope S:
        internal i1 content integer
        internal i2 content integer
        internal x1 content decimal
        internal x2 content decimal
        internal m1 content money
        internal m2 content money
        internal d1 content duration
        internal d2 content duration
        internal t1 content date
        internal t2 content date
        output o_i content integer
        output o_x content decimal
        output o_m content money
        output o_d content duration
        output o_t content date
        output o_b content boolean

      scope S:
        definition i1 equals 1
        definition i2 equals 2
        definition x1 equals 3.0
        definition x2 equals 4.0
        definition m1 equals $5
        definition m2 equals $6
        definition d1 equals 7 day
        definition d2 equals 8 day
        definition t1 equals |2022-01-09|
        definition t2 equals |2022-01-10|

        definition o_i equals -i1 + i2 - i1 * i2 * (i1 + i2)
        definition o_x equals -x1 + x2 - x1 * x2 / (x1 + x2) * (i1 / i2)
        definition o_m equals -m1 + m2 - m1 * x2 / (x1 * m1 / m2) + m1 / x2 + m1 * i1 + m2 / i2
        definition o_d equals -d1 + d2 - d1 * i2
        definition o_t equals d1 + t1 + d1 + (t2 - t1)
        definition o_b equals
          i1 <  i2 and x1 <  x2 and m1 <  m2 and d1 <  d2 and t1 <  t2 and
          i1 <= i2 and x1 <= x2 and m1 <= m2 and d1 <= d2 and t1 <= t2 and
          not (
          i1 >  i2 or  x1 >  x2 or  m1 >  m2 or  d1 >  d2 or  t1 >  t2 or
          i1 >= i2 or  x1 >= x2 or  m1 >= m2 or  d1 >= d2 or  t1 >= t2
          )

        assertion o_i = -i1 +! i2 -! i1 *! i2 *! (i1 +! i2)
        assertion o_x = -.x1 +. x2 -. x1 *. x2 /. (x1 +. x2) *. (i1 /! i2)
        assertion o_m = -$m1 +$ m2 -$ m1 *$ x2 / (m1 *$ x1 /$ m2) +$ m1 / x2 + m1 * i1 + m2 / i2
        assertion o_d = -^d1 +^ d2 -^ d1 *^ i2
        assertion o_t = t1 +@ d1 +@ (t2 -@ t1) +@ d1
        assertion o_b = (
          i1 <!  i2 and x1 <.  x2 and m1 <$  m2 and d1 <^  d2 and t1 <@  t2 and
          i1 <=! i2 and x1 <=. x2 and m1 <=$ m2 and d1 <=^ d2 and t1 <=@ t2 and
          not (
          i1 >!  i2 or  x1 >.  x2 or  m1 >$  m2 or  d1 >^  d2 or  t1 >@  t2 or
          i1 >=! i2 or  x1 >=. x2 or  m1 >=$ m2 or  d1 >=^ d2 or  t1 >=@ t2
          )
        )
    }

    #[test]
    fn catala() {
        let out = s(&SIn {}).unwrap();
        assert_eq!(out.o_i, (-5).into());
        // 0.142,857… in Catala: exactly 1/7.
        assert_eq!(&out.o_x * &Decimal::percent(700), Decimal::percent(100));
        assert_eq!(out.o_m, "$2.25".parse::<Money>().unwrap());
        assert_eq!(out.o_d.to_string(), "[-13 days]");
        assert_eq!(out.o_t, date("2022-01-24"));
        assert!(out.o_b);
    }
}

/// tests/name_resolution/good/keywords.catala_en: `when` and `val` are
/// names, not keywords.
mod keywords {
    use super::*;
    rustala! {
      declaration scope Stdlib:
        input val content integer
        output when content date

      scope Stdlib:
        definition when equals val * 1 day + |1970-01-01|

      declaration scope Test:
        a scope Stdlib
        output val content date

      scope Test:
        definition a.val equals 99
        definition val equals a.when
    }

    #[test]
    fn catala() {
        assert_eq!(test(&TestIn {}).unwrap().val, date("1970-04-10"));
    }
}

/// tests/stdlib/date.catala_en, as is.
mod stdlib_date {
    use super::*;
    use rustala::runtime::stdlib::date::Month;
    rustala! {
      declaration scope Tunit:
        output d1 content date
        output d2 content date
        output d3 content date

        output all_months content list of Date.Month

      scope Tunit:
        definition d1 equals |2000-01-01|
        definition d2 equals |2010-06-06|
        definition d3 equals |2020-12-31|

        // min/max
        assertion Date.min of d1, d2 = d1 and Date.min of d2, d3 = d2
        assertion Date.max of d1, d2 = d2 and Date.max of d2, d3 = d3

        // add/sub
        assertion Date.add_round_down of |2026-05-31|, 1 month = |2026-06-30|
        assertion Date.add_round_down of |2000-02-29|, 1 year = |2001-02-28|
        assertion Date.add_round_up of |2026-05-31|, 1 month = |2026-07-01|
        assertion Date.add_round_up of |2000-02-29|, 1 year = |2001-03-01|
        assertion Date.sub_round_down of |2026-05-31|, 1 month = |2026-04-30|
        assertion Date.sub_round_down of |2000-02-29|, 1 year = |1999-02-28|
        assertion Date.sub_round_up of |2026-05-31|, 1 month = |2026-05-01|
        assertion Date.sub_round_up of |2000-02-29|, 1 year = |1999-03-01|

        // to_ymd/get_(year|month|day)
        assertion
          Date.to_year_month_day of d1 = (2000, 01, 01)
          and Date.get_year of d2 = 2010
          and Date.get_month of d3 = 12
          and Date.get_day of d2 = 6

        // (first|last)_day_of_month
        assertion
          Date.first_day_of_month of d1 = |2000-01-01|
          and Date.first_day_of_month of d2 = |2010-06-01|
          and Date.first_day_of_month of d3 = |2020-12-01|
          and Date.last_day_of_month of d1 = |2000-01-31|
          and Date.last_day_of_month of d2 = |2010-06-30|
          and Date.last_day_of_month of d3 = |2020-12-31|
          and Date.last_day_of_month of |2000-02-01| = |2000-02-29|

        // (first|last)_day_of_year
        assertion
          Date.first_day_of_year of d1 = |2000-01-01|
          and Date.first_day_of_year of d2 = |2010-01-01|
          and Date.first_day_of_year of d3 = |2020-01-01|
          and Date.last_day_of_year of d1 = |2000-12-31|
          and Date.last_day_of_year of d2 = |2010-12-31|
          and Date.last_day_of_year of d3 = |2020-12-31|

        // Months
        definition all_months equals
          [ January; February; March; April; May; June; July; August; September; October; November; December ]

        assertion (map each i among [ 1; 2; 3; 4; 5; 6; 7; 8; 9; 10; 11; 12 ] to Date.integer_to_month of i) = all_months
        assertion (map each i among all_months to Date.month_to_integer of i) = [ 1; 2; 3; 4; 5; 6; 7; 8; 9; 10; 11; 12 ]

        // is_old_enough_*
        assertion
          Date.is_old_enough_rounding_down of |2000-06-01|, 24 year, |2024-06-15| = true
          and Date.is_old_enough_rounding_down of |2000-06-01|, 24 year, |2024-05-15| = false
          and Date.is_old_enough_rounding_down of |2000-01-31|, 1 month, |2000-02-29| = true
        assertion
          Date.is_old_enough_rounding_up of |2000-06-01|, 24 year, |2024-06-15| = true
          and Date.is_old_enough_rounding_up of |2000-06-01|, 24 year, |2024-05-15| = false
          and Date.is_old_enough_rounding_up of |2000-01-31|, 1 month, |2000-02-29| = false

        // is_young_enough_*
        assertion
          Date.is_young_enough_rounding_down of |2000-06-01|, 24 year, |2024-06-15| = false
          and Date.is_young_enough_rounding_down of |2000-06-01|, 24 year, |2024-05-15| = true
          and Date.is_young_enough_rounding_down of |2000-01-31|, 1 month, |2000-02-29| = false
        assertion
          Date.is_young_enough_rounding_up of |2000-06-01|, 24 year, |2024-06-15| = false
          and Date.is_young_enough_rounding_up of |2000-06-01|, 24 year, |2024-05-15| = true
          and Date.is_young_enough_rounding_up of |2000-01-31|, 1 month, |2000-02-29| = true

        // day of week
        assertion
          Date.day_of_week of |2025-12-31| = Wednesday
          and Date.day_of_week of |2026-01-01| = Thursday
          and Date.day_of_week of |1930-09-11| = Thursday
    }

    #[test]
    fn catala() {
        let out = tunit(&TunitIn {}).unwrap();
        // derived: the months in order.
        assert_eq!(out.all_months.len(), 12);
        assert_eq!(out.all_months[0], Month::January);
        assert_eq!(out.all_months[11], Month::December);
    }
}

/// derived from tests/stdlib/date.catala_en: `Date.integer_to_month` fails, as
/// in Catala, with the invalid date `|-1--1--1|` out of 1 to 12.
mod stdlib_date_integer_to_month_error {
    use super::*;
    rustala! {
      declaration scope T:
        input i content integer
        output m content Date.Month
        output n content integer
        output is_june content boolean

      scope T:
        definition m equals Date.integer_to_month of i
        definition n equals Date.month_to_integer of m
        definition is_june equals
          match m with pattern
          -- Date.Month.June: true
          -- anything: false
    }

    #[test]
    fn derived() {
        let out = t(&TIn { i: 6.into() }).unwrap();
        assert_eq!(out.n, 6.into());
        assert!(out.is_june);
        for i in [0, 13, -1] {
            match t(&TIn { i: i.into() }).unwrap_err() {
                Error::InvalidDate { year, month, day, .. } => {
                    assert_eq!((year, month, day), ((-1).into(), (-1).into(), (-1).into()))
                }
                other => panic!("expected an invalid date, got {other:?}"),
            }
        }
    }
}

/// tests/date/good/jour_de_la_semaine.catala_fr, in English: `Date.Day_of_week`
/// is `Date.Jour_de_la_semaine` and `Date.day_of_week` is
/// `Date.jour_de_la_semaine`.
mod jour_de_la_semaine {
    use super::*;
    use rustala::runtime::stdlib::date::DayOfWeek;
    rustala! {
      declaration scope S:
        output monday content Date.Day_of_week
        output tuesday content Date.Day_of_week
        output wednesday content Date.Day_of_week
        output saturday content Date.Day_of_week
        output sunday content Date.Day_of_week

      scope S:
        definition monday equals Date.day_of_week of |2026-03-23|
        definition tuesday equals Date.day_of_week of |2026-03-24|
        definition wednesday equals Date.day_of_week of |2026-03-25|
        definition saturday equals Date.day_of_week of |2026-03-28|
        definition sunday equals Date.day_of_week of |2026-03-29|
    }

    #[test]
    fn catala() {
        let out = s(&SIn {}).unwrap();
        assert_eq!(out.monday, DayOfWeek::Monday);
        assert_eq!(out.tuesday, DayOfWeek::Tuesday);
        assert_eq!(out.wednesday, DayOfWeek::Wednesday);
        assert_eq!(out.saturday, DayOfWeek::Saturday);
        assert_eq!(out.sunday, DayOfWeek::Sunday);
        // Catala prints them by name.
        assert_eq!(out.monday.to_string(), "Monday");
    }
}

/// tests/stdlib/monthyear.catala_en, as is.
mod stdlib_monthyear {
    use super::*;
    use rustala::runtime::stdlib::date::Month;
    rustala! {
      declaration scope Tunit:
        output my1 content MonthYear.MonthYear
        output my2 content MonthYear.MonthYear
        output my3 content MonthYear.MonthYear

      scope Tunit:

        // MonthYears

        definition my1 equals MonthYear.from_date of |2000-01-01|
        definition my2 equals MonthYear.from_date of |2010-06-06|
        definition my3 equals MonthYear.from_date of |2020-12-31|

        assertion
          my1.year_number = 2000
          and my1.month_name = Date.Month.January
          and my2.year_number = 2010
          and my2.month_name = Date.Month.June
          and my3.year_number = 2020
          and my3.month_name = Date.Month.December

        // (first|last)_day_of_month
        assertion
          MonthYear.first_day_of_month of my1 = |2000-01-01|
          and MonthYear.first_day_of_month of my2 = |2010-06-01|
          and MonthYear.first_day_of_month of my3 = |2020-12-01|
          and MonthYear.last_day_of_month of my1 = |2000-01-31|
          and MonthYear.last_day_of_month of my2 = |2010-06-30|
          and MonthYear.last_day_of_month of my3 = |2020-12-31|

        // is_(before|after|in)_the_month
        assertion
          not (MonthYear.is_before_the_month of my2, |2060-10-10|)
          and not (MonthYear.is_before_the_month of my2, |2010-06-01|)
          and (MonthYear.is_before_the_month of my2, |2010-05-10|)
        assertion
          MonthYear.is_after_the_month of my2, |2060-10-10|
          and not (MonthYear.is_after_the_month of my2, |2010-06-01|)
          and not (MonthYear.is_after_the_month of my2, |2010-05-10|)
        assertion
          not (MonthYear.is_in_the_month of my2, |2060-10-10|)
          and (MonthYear.is_in_the_month of my2, |2010-06-01|)
          and (MonthYear.is_in_the_month of my2, |2010-06-30|)
          and not (MonthYear.is_in_the_month of my2, |2010-05-10|)

        // is_(before|after)_the_month
        assertion
          not (MonthYear.is_before_the_month of my2, |2060-10-10|)
          and not (MonthYear.is_before_the_month of my2, |2010-06-01|)
          and MonthYear.is_before_the_month of my2, |2010-05-10|
        assertion
          MonthYear.is_after_the_month of my2, |2060-10-10|
          and not (MonthYear.is_after_the_month of my2, |2010-06-01|)
          and not (MonthYear.is_after_the_month of my2, |2010-05-10|)
        assertion
          not (MonthYear.is_in_the_month of my2, |2060-10-10|)
          and MonthYear.is_in_the_month of my2, |2010-06-01|
          and MonthYear.is_in_the_month of my2, |2010-06-30|
          and not (MonthYear.is_in_the_month of my2, |2010-05-10|)

        // is_(after|before)_the_(previous|next)_of_month
        assertion
          not (MonthYear.is_before_or_during_month of my2, |2060-10-10|)
          and not (MonthYear.is_before_or_during_month of my2, |2010-07-01|)
          and MonthYear.is_before_or_during_month of my2, |2010-06-30|
          and MonthYear.is_before_or_during_month of my2, |2010-06-01|
          and MonthYear.is_before_or_during_month of my2, |2010-05-10|
        assertion
          MonthYear.is_during_or_after_month of my2, |2060-10-10|
          and MonthYear.is_during_or_after_month of my2, |2010-06-01|
          and MonthYear.is_during_or_after_month of my2, |2010-06-30|
          and not (MonthYear.is_during_or_after_month of my2, |2010-05-10|)
          and not (MonthYear.is_during_or_after_month of my2, |2010-05-31|)
    }

    #[test]
    fn catala() {
        let out = tunit(&TunitIn {}).unwrap();
        assert_eq!(out.my2.year_number, 2010.into());
        assert_eq!(out.my2.month_name, Month::June);
    }
}

fn period(begin: &str, end: &str) -> rustala::runtime::stdlib::period::Period {
    rustala::runtime::stdlib::period::Period { begin: date(begin), end: date(end) }
}

/// tests/stdlib/period.catala_en, as is. The expected lists are Catala's.
mod stdlib_period {
    use super::*;
    rustala! {
      declaration mk_p
        content Period
        depends on b content date, e content date
        equals
          Period { -- begin: b -- end: e }

      declaration scope Tunit:
        output p_one_day content Period
        output p_bad content Period.Period
        output p_succ_one_day content Period
        output p_in_succ_one_day content Period
        output p_from_month_and_year content Period
        output p_from_year content Period

      scope Tunit:
        definition p_one_day equals mk_p of (|2020-01-01|, |2020-01-01|)
        assertion (Period.valid of p_one_day and Period.duration of p_one_day = 1 day)

        definition p_bad equals mk_p of (|2020-01-02|, |2020-01-01|)
        assertion (not (Period.valid of p_bad))

        definition p_succ_one_day equals mk_p of (|2020-01-02|, |2020-01-03|)
        assertion (Period.valid of p_succ_one_day)
        assertion (Period.are_adjacent of p_one_day, p_succ_one_day)
        assertion ((Period.intersection of p_one_day, p_succ_one_day) with pattern Absent)
        assertion (Period.join of p_one_day, p_succ_one_day = mk_p of |2020-01-01|, |2020-01-03|)
        assertion (Period.covers of p_one_day, p_succ_one_day = false)
        assertion (Period.overlaps of p_one_day, p_succ_one_day = false)
        assertion (Period.is_before of p_succ_one_day, p_one_day.begin = true)
        assertion (Period.is_after of p_one_day, p_succ_one_day.begin = true)
        assertion (Period.is_contained of p_succ_one_day, |2020-01-02|)

        definition p_in_succ_one_day equals mk_p of (|2020-01-03|, |2020-01-03|)
        assertion (
          Period.valid of p_in_succ_one_day
          and not (Period.are_adjacent of p_succ_one_day, p_in_succ_one_day)
          and (
            (Period.intersection of p_succ_one_day, p_in_succ_one_day)
            with pattern Present content p
            and p = (mk_p of |2020-01-03|, |2020-01-03|)
          )
          and (Period.join of p_succ_one_day, p_in_succ_one_day = p_succ_one_day)
          and (Period.covers of p_succ_one_day, p_in_succ_one_day = true)
          and (Period.overlaps of p_succ_one_day, p_in_succ_one_day = true)
        )

        assertion (
          (Period.find_period of [ p_one_day; p_succ_one_day; p_in_succ_one_day ], |2020-01-04|) with pattern Absent
          and (
            (
              Period.find_period of
                [ p_one_day; p_succ_one_day; p_in_succ_one_day ],
                |2020-01-03|
            )
            with pattern Present content p
            and p = p_succ_one_day
          )
        )

        definition p_from_month_and_year equals Period.of_month_and_year of Date.Month.May, 1968
        assertion p_from_month_and_year = Period { -- begin: |1968-05-01| -- end: |1968-05-31| }

        definition p_from_year equals Period.of_year of 2002
        assertion p_from_year = Period { -- begin: |2002-01-01| -- end: |2002-12-31| }

      declaration scope Tsort:
        output o1 content list of (Period, integer)
        output o2 content list of (Period, integer)
        output o3 content list of (Period, integer)
        output o4 content list of (Period, money)
        output o5 content list of (Period, decimal)

      scope Tsort:
        definition o1 equals
          Period.sort_by_date of []
        definition o2 equals
          Period.sort_by_date of [ (Period { -- begin: |2020-01-01| -- end: |2020-01-10| }, 1) ]
        definition o3 equals
          Period.sort_by_date of
            [
              (Period { -- begin: |2020-01-01| -- end: |2020-01-10| }, 1);
              (Period { -- begin: |2020-02-01| -- end: |2020-01-10| }, 2)
            ]
        definition o4 equals
          Period.sort_by_date of
            [
              (Period { -- begin: |2020-12-01| -- end: |2020-01-10| }, $7);
              (Period { -- begin: |2020-02-01| -- end: |2020-01-10| }, $2);
              (Period { -- begin: |2020-01-01| -- end: |2020-01-10| }, $1);
              (Period { -- begin: |2020-04-01| -- end: |1999-01-01| }, $3);
              (Period { -- begin: |2020-06-01| -- end: |2020-01-10| }, $4);
              (Period { -- begin: |2020-11-01| -- end: |2020-01-10| }, $5);
              (Period { -- begin: |2020-11-02| -- end: |2020-01-10| }, $6)
            ]
        definition o5 equals
          Period.sort_by_date of
            [
              (Period { -- begin: |2020-01-01| -- end: |2020-01-04| }, 1.0);
              (Period { -- begin: |2020-02-01| -- end: |2020-01-10| }, 3.0);
              (Period { -- begin: |2020-02-01| -- end: |2020-01-10| }, 4.0);
              (Period.Period { -- begin: |2020-01-01| -- end: |2020-01-03| }, 2.0)
            ]

      declaration scope Tsplit_by_month:
        output o1 content list of Period.Period
        output o2 content list of Period.Period
        output o3 content list of Period.Period
        output o4 content list of Period.Period
        output o5 content list of Period.Period
        output o6 content list of Period.Period

      scope Tsplit_by_month:
        definition o1 equals
          Period.split_by_month of Period.Period { -- begin: |2020-01-10| -- end: |2020-01-20| }
        definition o2 equals
          Period.split_by_month of Period.Period { -- begin: |2020-01-10| -- end: |2019-12-12| }
        definition o3 equals
          Period.split_by_month of Period.Period { -- begin: |2020-01-01| -- end: |2020-02-01| }
        definition o4 equals
          Period.split_by_month of Period.Period { -- begin: |2020-01-10| -- end: |2020-02-01| }
        definition o5 equals
          Period.split_by_month of Period.Period { -- begin: |2020-01-10| -- end: |2020-04-17| }
        definition o6 equals
          Period.split_by_month of Period.Period { -- begin: |2020-01-31| -- end: |2020-04-17| }

      declaration scope Tsplit_by_year:
        output o1 content list of Period.Period
        output o2 content list of Period.Period
        output o3 content list of Period.Period
        output o4 content list of Period.Period
        output o5 content list of Period.Period
        output o6 content list of Period.Period

      scope Tsplit_by_year:
        definition o1 equals
          Period.split_by_year of
            January,
            Period.Period { -- begin: |2001-10-01| -- end: |2001-12-01| }
        definition o2 equals
          Period.split_by_year of
            January,
            Period.Period { -- begin: |2001-01-10| -- end: |2000-12-12| }
        definition o3 equals
          Period.split_by_year of
            January,
            Period.Period { -- begin: |2001-01-01| -- end: |2002-01-01| }
        definition o4 equals
          Period.split_by_year of
            January,
            Period.Period { -- begin: |2001-10-10| -- end: |2002-01-01| }
        definition o5 equals
          Period.split_by_year of
            January,
            Period.Period { -- begin: |2001-10-10| -- end: |2008-04-17| }
        definition o6 equals
          Period.split_by_year of
            November,
            Period.Period { -- begin: |2001-10-10| -- end: |2008-04-17| }
    }

    #[test]
    fn unit() {
        let out = tunit(&TunitIn {}).unwrap();
        assert_eq!(out.p_from_year, period("2002-01-01", "2002-12-31"));
    }

    #[test]
    fn sort() {
        let out = tsort(&TsortIn {}).unwrap();
        assert!(out.o1.is_empty());
        assert_eq!(out.o2, vec![(period("2020-01-01", "2020-01-10"), 1.into())]);
        assert_eq!(out.o3, vec![(period("2020-01-01", "2020-01-10"), 1.into()), (period("2020-02-01", "2020-01-10"), 2.into())]);
        let o4: Vec<(rustala::runtime::stdlib::period::Period, String)> =
            out.o4.iter().map(|(p, m)| (p.clone(), m.to_string())).collect();
        assert_eq!(o4, vec![(period("2020-01-01", "2020-01-10"), "$" .to_string() + "1.00"), (period("2020-02-01", "2020-01-10"), "$" .to_string() + "2.00"), (period("2020-04-01", "1999-01-01"), "$" .to_string() + "3.00"), (period("2020-06-01", "2020-01-10"), "$" .to_string() + "4.00"), (period("2020-11-01", "2020-01-10"), "$" .to_string() + "5.00"), (period("2020-11-02", "2020-01-10"), "$" .to_string() + "6.00"), (period("2020-12-01", "2020-01-10"), "$" .to_string() + "7.00")]);
        let o5: Vec<(rustala::runtime::stdlib::period::Period, String)> =
            out.o5.iter().map(|(p, d)| (p.clone(), d.to_string())).collect();
        assert_eq!(o5, vec![(period("2020-01-01", "2020-01-04"), "1.0".to_string()), (period("2020-01-01", "2020-01-03"), "2.0".to_string()), (period("2020-02-01", "2020-01-10"), "3.0".to_string()), (period("2020-02-01", "2020-01-10"), "4.0".to_string())]);
    }

    #[test]
    fn split_by_month() {
        let out = tsplit_by_month(&Tsplit_by_monthIn {}).unwrap();
        assert_eq!(out.o1, vec![period("2020-01-10", "2020-01-20")]);
        assert!(out.o2.is_empty());
        assert_eq!(out.o3, vec![period("2020-01-01", "2020-02-01")]);
        assert_eq!(out.o4, vec![period("2020-01-10", "2020-02-01")]);
        assert_eq!(out.o5, vec![period("2020-01-10", "2020-01-31"), period("2020-02-01", "2020-02-29"), period("2020-03-01", "2020-03-31"), period("2020-04-01", "2020-04-17")]);
        assert_eq!(out.o6, vec![period("2020-01-31", "2020-01-31"), period("2020-02-01", "2020-02-29"), period("2020-03-01", "2020-03-31"), period("2020-04-01", "2020-04-17")]);
    }

    #[test]
    fn split_by_year() {
        let out = tsplit_by_year(&Tsplit_by_yearIn {}).unwrap();
        assert_eq!(out.o1, vec![period("2001-10-01", "2001-12-01")]);
        assert!(out.o2.is_empty());
        assert_eq!(out.o3, vec![period("2001-01-01", "2002-01-01")]);
        assert_eq!(out.o4, vec![period("2001-10-10", "2002-01-01")]);
        assert_eq!(out.o5, vec![period("2001-10-10", "2001-12-31"), period("2002-01-01", "2002-12-31"), period("2003-01-01", "2003-12-31"), period("2004-01-01", "2004-12-31"), period("2005-01-01", "2005-12-31"), period("2006-01-01", "2006-12-31"), period("2007-01-01", "2007-12-31"), period("2008-01-01", "2008-04-17")]);
        assert_eq!(out.o6, vec![period("2001-10-10", "2001-10-31"), period("2001-11-01", "2002-10-31"), period("2002-11-01", "2003-10-31"), period("2003-11-01", "2004-10-31"), period("2004-11-01", "2005-10-31"), period("2005-11-01", "2006-10-31"), period("2006-11-01", "2007-10-31"), period("2007-11-01", "2008-04-17")]);
    }
}

/// tests/stdlib/money.catala_en, as is.
mod stdlib_money {
    use super::*;
    rustala! {
      declaration scope A:
        output x1 content money
        output x2 content money
        output y1 content money
        output y2 content money
        output v1 content money
        output v2 content money
        output w1 content money
        output w2 content money
        output test_values content list of money
        output truncations content list of money
        output roundings_by_excess content list of money
        output roundings_by_default content list of money
        output roundings_to_decimal content list of money

      scope A:
        definition x1 equals Money.ceiling of $23554, $20000
        assertion x1 = $20000
        definition x2 equals Money.ceiling of $18000, $20000
        assertion x2 = $18000
        definition y1 equals Money.floor of $23554, $20000
        assertion y1 = $23554
        definition y2 equals Money.floor of $19000, $20000
        assertion y2 = $20000
        definition v1 equals Money.in_excess of $23554, $20000
        assertion v1 = $3554
        definition v2 equals Money.in_excess of $18000, $20000
        assertion v2 = $0
        definition w1 equals Money.in_default of $23554, $20000
        assertion w1 = $0
        definition w2 equals Money.in_default of $19000, $20000
        assertion w2 = $1000

        definition test_values equals
          [ $0 ; $3.00 ; $3.30 ; $3.50 ; $3.99 ; -$3.00 ; -$3.30 ; -$3.50 ; -$3.99 ]

        definition truncations equals
          map each m among test_values to Money.truncate of m
        assertion truncations
        = [ $0 ; $3.00 ; $3.00 ; $3.00 ; $3.00 ; -$3.00 ; -$3.00 ; -$3.00 ; -$3.00 ]

        definition roundings_by_excess equals
          map each m among test_values to Money.round_by_excess of m
        assertion roundings_by_excess
        = [ $0 ; $3.00 ; $4.00 ; $4.00 ; $4.00 ; -$3.00 ; -$3.00 ; -$3.00 ; -$3.00 ]

        definition roundings_by_default equals
          map each m among test_values to Money.round_by_default of m
        assertion roundings_by_default
        = [ $0 ; $3.00 ; $3.00 ; $3.00 ; $3.00 ; -$3.00 ; -$4.00 ; -$4.00 ; -$4.00 ]

        definition roundings_to_decimal equals
          let test_values equals
              [ ($0, 2) ; ($0, 1) ; ($0, 0) ; ($0, -1) ; ($1234.56, 2) ; ($1234.56, 1) ; ($1234.56, 0) ; ($1234.56, -1) ; ($1234.56, -2) ]
          in
          map each (n,d) among test_values to Money.round_to_decimal of n, d
        assertion roundings_to_decimal
            = [ $0 ; $0 ; $0 ; $0 ; $1234.56 ; $1234.6 ; $1235 ; $1230 ; $1200 ]
    }

    #[test]
    fn catala() {
        let out = a(&AIn {}).unwrap();
        assert_eq!(out.v1, Money::from_units(3554));
        assert_eq!(out.roundings_to_decimal[5].to_string(), "$1,234.60");
    }
}

/// tests/stdlib/rational.catala_en, as is.
mod stdlib_rational {
    use super::*;
    rustala! {
      declaration scope A:
        output x1 content decimal
        output x2 content decimal
        output y1 content decimal
        output y2 content decimal
        internal test_values content list of decimal
        output truncations content list of decimal
        output roundings_by_excess content list of decimal
        output roundings_by_default content list of decimal
        output roundings_to_decimal content list of decimal

      scope A:
        definition x1 equals Decimal.ceiling of 23554.0, 20000.0
        assertion x1 = 20000.0
        definition x2 equals Decimal.ceiling of 18000.0, 20000.0
        assertion x2 = 18000.0
        definition y1 equals Decimal.floor of 23554.0, 20000.0
        assertion y1 = 23554.0
        definition y2 equals Decimal.floor of 19000.0, 20000.0
        assertion y2 = 20000.0

        definition test_values equals
          [ 0.0 ; 3.00 ; 3.30 ; 3.50 ; 3.99 ; -3.00 ; -3.30 ; -3.50 ; -3.99 ]

        definition truncations equals
          map each d among test_values to Decimal.truncate of d
        assertion truncations
        = [ 0.0 ; 3.00 ; 3.00 ; 3.00 ; 3.00 ; -3.00 ; -3.00 ; -3.00 ; -3.00 ]

        definition roundings_by_excess equals
          map each d among test_values to Decimal.round_by_excess of d
        assertion roundings_by_excess
        = [ 0.0 ; 3.00 ; 4.00 ; 4.00 ; 4.00 ; -3.00 ; -3.00 ; -3.00 ; -3.00 ]

        definition roundings_by_default equals
          map each d among test_values to Decimal.round_by_default of d
        assertion roundings_by_default
        = [ 0.0 ; 3.00 ; 3.00 ; 3.00 ; 3.00 ; -3.00 ; -4.00 ; -4.00 ; -4.00 ]

        definition roundings_to_decimal equals
          let test_values equals
              [ (0.0, 2) ; (0.0, 1) ; (0.0, 0) ; (0.0, -1) ; (1234.5678, 2) ; (1234.5678, 1) ; (1234.5678, 0) ; (1234.5678, -1) ; (1234.5678, -2) ]
          in
          map each (n,d) among test_values to Decimal.round_to_decimal of n, d
        assertion roundings_to_decimal
            = [ 0.0 ; 0.0 ; 0.0 ; 0.0 ; 1234.57 ; 1234.6 ; 1235.0 ; 1230.0 ; 1200.0 ]
    }

    #[test]
    fn catala() {
        let out = a(&AIn {}).unwrap();
        assert_eq!(out.roundings_to_decimal[4].to_string(), "1234.57");
    }
}

/// The failed assertion's message and its line of `catala_conformance.rs`, trimmed.
fn failed_assertion(err: Error) -> (Option<&'static str>, String) {
    let Error::AssertionFailed { message, line, .. } = err else {
        panic!("expected a failed assertion, got {err:?}")
    };
    let source: Vec<&str> = include_str!("catala_conformance.rs").lines().collect();
    (message, source[line as usize - 1].trim().to_string())
}

/// tests/assertions/good/simple.catala_en
mod assertions_simple {
    use super::*;
    rustala! {
      declaration scope A:
        output w content integer

      scope A:
        definition w equals 1 + 2 + 3
        assertion w = 6
        assertion w >= 6
        assertion not (w < 6)
    }

    #[test]
    fn catala() {
        assert_eq!(a(&AIn {}).unwrap().w, 6.into());
    }
}

/// tests/assertions/good/inline.catala_en
mod assertions_inline {
    use super::*;
    rustala! {
      declaration scope A:
        output w content integer

      scope A:
        definition w equals
          let a equals 1 + 2 in
          assertion a = 3 in
          let b equals a + 3 in
          assertion b = 6 in
          assertion not (b > 6) in
          b
    }

    #[test]
    fn catala() {
        assert_eq!(a(&AIn {}).unwrap().w, 6.into());
    }
}

/// tests/assertions/good/ignored.catala_en. Catala runs it with
/// `--no-fail-on-assert`, which turns failed assertions into warnings;
/// Rustala has no such mode, so the first failed assertion is an error.
mod assertions_ignored {
    use super::*;
    rustala! {
      declaration scope A:
        output w content integer

      scope A:
        definition w equals 1 + 2 + 3
        assertion w < 6
        assertion w = 6
        assertion w > 6
    }

    #[test]
    fn first_failure() {
        assert_eq!(failed_assertion(a(&AIn {}).unwrap_err()), (None, "assertion w < 6".into()));
    }
}

/// tests/assertions/bad/simple.catala_en. Catala reports every failed
/// assertion; Rustala returns the first, with its `#[error.message]`. The
/// attribute on a definition is accepted and ignored, as Catala does (with a
/// warning).
mod assertions_bad_simple {
    use super::*;
    rustala! {
      declaration scope A:
        output w content integer

      scope A:
        #[error.message = "Bad attribute"]
        definition w equals 1 + 2 + 3
        #[error.message = "Upper bound for w"]
        assertion w < 6
        #[error.message = "Test resulting value for w"]
        assertion w = 6
        assertion w > 6
    }

    #[test]
    fn catala() {
        assert_eq!(failed_assertion(a(&AIn {}).unwrap_err()), (Some("Upper bound for w"), "assertion w < 6".into()));
    }
}

/// tests/assertions/bad/boolean.catala_en
mod assertions_bad_boolean {
    use super::*;
    rustala! {
      declaration scope A:
        output x content boolean

      scope A:
        definition x equals false
        assertion x
        #[error.message = "x should hold"]
        assertion x
    }

    #[test]
    fn catala() {
        assert_eq!(failed_assertion(a(&AIn {}).unwrap_err()), (None, "assertion x".into()));
    }
}

/// tests/assertions/bad/inline.catala_en
mod assertions_bad_inline {
    use super::*;
    rustala! {
      declaration scope A:
        output w content integer

      scope A:
        definition w equals
          let a equals 1 + 2 in
          #[error.message = "☹"]
          assertion a < 0 in
          let b equals a + 3 in
          assertion b = -6 in
          #[error.message = "Check that a is more than -6"]
          assertion not (b > -6) in
          #[error.message = "Attribute not allowed here"]
          b
    }

    #[test]
    fn catala() {
        assert_eq!(failed_assertion(a(&AIn {}).unwrap_err()), (Some("☹"), "assertion a < 0 in".into()));
    }
}

/// tests/trace/bad/assertion.catala_en
mod trace_assertion {
    use super::*;
    rustala! {
      declaration scope T:
        output r content integer

      scope T:
        definition r equals 2

        assertion r >= 2
        assertion if r > 2 then false else true
        assertion r > 2
    }

    #[test]
    fn catala() {
        assert_eq!(failed_assertion(t(&TIn {}).unwrap_err()), (None, "assertion r > 2".into()));
    }
}

/// tests/trace/bad/assertion_inner.catala_en: the inner assertion fails.
mod trace_assertion_inner {
    use super::*;
    rustala! {
      declaration scope T:
        output r content integer

      scope T:
        definition r equals
          assertion 3 > 2 in
          let x equals 3 in
          assertion assertion 2 > 3 in 3 > 2 in
          x
    }

    #[test]
    fn catala() {
        assert_eq!(failed_assertion(t(&TIn {}).unwrap_err()), (None, "assertion assertion 2 > 3 in 3 > 2 in".into()));
    }
}

/// tests/dec/good/zero_after_comma.catala_en
mod dec_zero_after_comma {
    use super::*;
    rustala! {
      declaration scope A:
        context output x content decimal
        context output y content decimal

      scope A:
        definition x equals 4.0
        definition y equals 1.0 + (x / 100.0)
        assertion y = 1.04
    }

    #[test]
    fn catala() {
        let out = a(&AIn { x: None, y: None }).unwrap();
        assert_eq!((out.x, out.y), ("4.0".parse().unwrap(), "1.04".parse().unwrap()));
    }
}

/// tests/money/good/literal_parsing.catala_en
mod money_literal_parsing {
    use super::*;
    rustala! {
      declaration scope A:
        output x content money
        output y content money

      scope A:
        definition x equals $0.15 * 2.0
        definition y equals -$0.3
        assertion x = -y
    }

    #[test]
    fn catala() {
        let out = a(&AIn {}).unwrap();
        assert_eq!((out.x, out.y), (Money::from_cents(30), Money::from_cents(-30)));
    }
}

fn ints(values: &[i64]) -> Vec<Integer> {
    values.iter().map(|&v| v.into()).collect()
}

fn cents(values: &[i64]) -> Vec<Money> {
    values.iter().map(|&v| Money::from_cents(v)).collect()
}

/// tests/array/good/simplest.catala_en
mod array_simplest {
    use super::*;
    rustala! {
      declaration scope A:
         output x content list of integer

      scope A:
         definition x equals [0; 4; 8]
    }

    #[test]
    fn catala() {
        assert_eq!(a(&AIn {}).unwrap().x, ints(&[0, 4, 8]));
    }
}

/// tests/array/good/simple.catala_en
mod array_simple {
    use super::*;
    rustala! {
      declaration scope A:
         output x content list of integer

      scope A:
         definition x equals [0; 4+5; 8*8]

      declaration scope B:
         a scope A
         output v content integer
         output w content boolean
         output y content boolean
         output z content boolean

      scope B:
         definition v equals number of a.x
         definition w equals a.x contains 64
         definition y equals exists m among a.x such that m = 9
         definition z equals for all m among a.x we have m > 0
    }

    #[test]
    fn catala() {
        assert_eq!(a(&AIn {}).unwrap().x, ints(&[0, 9, 64]));
        let out = b(&BIn {}).unwrap();
        assert_eq!((out.v, out.w, out.y, out.z), (3.into(), true, true, false));
    }
}

/// tests/array/good/simpler.catala_en
mod array_simpler {
    use super::*;
    rustala! {
      declaration scope A:
         output x content list of integer
         output w content boolean

      scope A:
         definition x equals [0; 4+5; 8*8]
         definition w equals for all m among x we have m > 0
    }

    #[test]
    fn catala() {
        let out = a(&AIn {}).unwrap();
        assert_eq!((out.x, out.w), (ints(&[0, 9, 64]), false));
    }
}

/// tests/array/good/big.catala_en: a list of 311 elements, here built with
/// `List.sequence` rather than written out.
mod array_big {
    use super::*;
    rustala! {
      declaration scope S:
        output a content list of integer

      scope S:
        definition a equals List.sequence of 1, 311
    }

    #[test]
    fn catala() {
        assert_eq!(s(&SIn {}).unwrap().a, (1..=311).map(Integer::from).collect::<Vec<_>>());
    }
}

/// tests/array/good/concatenation.catala_en
mod array_concatenation {
    use super::*;
    rustala! {
      declaration scope A:
         output x content list of integer
         output y content list of integer

      scope A:
         definition x equals [0; 1; 2] ++ [3; 4; 5; 6]
         definition y equals x ++ ([7; 8; 9] ++ [10])
    }

    #[test]
    fn catala() {
        let out = a(&AIn {}).unwrap();
        assert_eq!(out.x, ints(&[0, 1, 2, 3, 4, 5, 6]));
        assert_eq!(out.y, ints(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]));
    }
}

/// tests/array/good/filter.catala_en and filter_map.catala_en
mod array_filter_map {
    use super::*;
    rustala! {
      declaration scope A:
         output x content list of money

      scope A:
         definition x equals [$0; $4 + $5; $8 * 0.65]

      declaration scope B:
         a scope A
         output y content list of money
         output z content list of boolean

      scope B:
         definition y equals list of m among a.x such that m >= $4.95
         definition z equals map each m among a.x to (m >= $4.95)
    }

    #[test]
    fn catala() {
        assert_eq!(a(&AIn {}).unwrap().x, cents(&[0, 900, 520]));
        let out = b(&BIn {}).unwrap();
        assert_eq!(out.y, cents(&[900, 520]));
        assert_eq!(out.z, vec![false, true, true]);
    }
}

/// tests/array/good/map.catala_en
mod array_map {
    use super::*;
    rustala! {
      declaration scope B:
         output x content list of money
         output z content list of boolean

      scope B:
         definition x equals [$4; $8 ]
         definition z equals map each m among x to (m >= $4.95)
    }

    #[test]
    fn catala() {
        let out = b(&BIn {}).unwrap();
        assert_eq!((out.x, out.z), (cents(&[400, 800]), vec![false, true]));
    }
}

/// tests/array/good/aggregation.catala_en
mod array_aggregation {
    use super::*;
    rustala! {
      declaration scope A:
         output x content list of money

      scope A:
         definition x equals [$0; $4 + $5; $8 * 0.65]

      declaration scope B:
         a scope A
         output max content money
         output min content money
         output y content money
         output z content integer

      scope B:
         definition max equals
           maximum of map each m among a.x to (m * 2.0)
                      or if list empty then $0
         definition min equals
           minimum of map each m among a.x to (m + $5)
                      or if list empty then $20
         definition y equals sum money of map each m among a.x to (m + $1)
         definition z equals number of list of m among a.x such that m >= $8.95
    }

    #[test]
    fn catala() {
        let out = b(&BIn {}).unwrap();
        assert_eq!((out.max, out.min, out.y, out.z), (Money::from_cents(1800), Money::from_cents(500), Money::from_cents(1720), 1.into()));
    }
}

/// tests/array/good/aggregation_2.catala_en
mod array_aggregation_2 {
    use super::*;
    rustala! {
      declaration structure S:
        data id content integer
        data income content money

      declaration scope A:
         context output x content list of S

      scope A:
         definition x equals [
            S { -- id: 0 -- income: $0 };
            S { -- id: 1 -- income: $4 + $5 };
            S { -- id: 2 -- income: $8 * 0.65 }
         ]

      declaration scope B:
         a scope A
         output argmax content S
         output argmin content S

      scope B:
         definition argmax equals
           (content of m among a.x such that m.income * 2.0 is maximum
            or if list empty then S { -- id: -1 --income: $0 })
         definition argmin equals
           (content of m among a.x such that m.income + $5 is minimum
            or if list empty then S { -- id: -1 --income: $20 })
    }

    #[test]
    fn catala() {
        let out = b(&BIn {}).unwrap();
        assert_eq!(out.argmax, S { id: 1.into(), income: Money::from_cents(900) });
        assert_eq!(out.argmin, S { id: 0.into(), income: Money::from_cents(0) });
    }
}

/// tests/array/good/aggregation_3.catala_en
mod array_aggregation_3 {
    use super::*;
    rustala! {
      declaration scope S:
        output x content integer

      scope S:
          definition x equals 0

          assertion (map each i among [1; 2; 3] to (i + 2))  = [3; 4; 5]

          assertion (list of i among [1; 2; 3] such that i >= 2) = [2; 3]
          assertion (map each i among [1; 2; 3] such that i > 2 to (i + 2) ) = [5]

          assertion sum integer of [1; 2; 3] = 6
          assertion sum integer of (map each i among [1; 2; 3] to (i + 2)) = 12
          assertion Integer.sum of [1; 2; 3] = 6
          assertion Integer.sum of (map each i among [1; 2; 3] to (i + 2)) = 12

          assertion number of [1; 2; 3] = 3
          assertion (number of list of i among [1; 2; 3] such that i >= 2) = 2

          assertion maximum of [1; 2; 3] or if list empty then 10 = 3
          assertion maximum of map each i among [1; 2; 3] to (decimal of i) or if list empty then 10.0 = 3.0

          assertion (content of i among [1; 2; 3]
                       such that decimal of ((2 - i) * (2 - i)) is minimum
                       or if list empty then 42)
                    = 2
    }

    #[test]
    fn catala() {
        assert_eq!(s(&SIn {}).unwrap().x, 0.into());
    }
}

/// tests/array/good/arg_extremum.catala_en, scopes `B` and `C`.
mod array_arg_extremum {
    use super::*;
    rustala! {
      declaration structure S:
        data id content integer
        data income content money

      declaration scope A:
         context output x content list of S

      scope A:
         definition x equals [
            S { -- id: 0 -- income: $0 };
            S { -- id: 1 -- income: $4 + $5 };
            S { -- id: 2 -- income: $8 * 0.65 }
         ]

      declaration scope B:
         a scope A
         output argmax content S
         output argmax2 content S
         output argmin content S
         output argmin2 content S

      scope B:
         definition argmax equals
           (content of m among a.x such that m.income * 2.0 is maximum
            or if list empty then S { -- id: -1 --income: $0 })
         definition argmax2 equals
           (content of m among a.x such that m is maximum)
         definition argmin equals
           (content of m among a.x such that m.income + $5 is minimum
            or if list empty then S { -- id: -1 --income: $20 })
         definition argmin2 equals
           (content of m among [] such that m.income + $5 is minimum
            or if list empty then S { -- id: -1 --income: $20 })

      declaration min_assoc
        content (integer, anything of type t)
        depends on l content list of (integer, anything of type t)
        equals
          content of (i, x) among l such that i is minimum

      declaration scope C:
        output r content (integer, money)

      scope C:
        definition r equals
          min_assoc of
            [(1, $3); (44, $2); (2, $1); (3, $2); (-1, $5); (100, $100); (0, $10)]
    }

    #[test]
    fn catala() {
        let out = b(&BIn {}).unwrap();
        assert_eq!(out.argmax, S { id: 1.into(), income: Money::from_cents(900) });
        assert_eq!(out.argmax2, S { id: 2.into(), income: Money::from_cents(520) });
        assert_eq!(out.argmin, S { id: 0.into(), income: Money::from_cents(0) });
        assert_eq!(out.argmin2, S { id: (-1).into(), income: Money::from_cents(2000) });
        assert_eq!(c(&CIn {}).unwrap().r, ((-1).into(), Money::from_cents(500)));
    }
}

/// tests/array/good/omit_empty.catala_en
mod array_omit_empty {
    use super::*;
    rustala! {
      declaration structure S:
        data id content integer
        data income content money

      declaration scope A:
         context output x content list of S

      scope A:
         definition x equals [
            S { -- id: 0 -- income: $0 };
            S { -- id: 1 -- income: $4 + $5 };
            S { -- id: 2 -- income: $8 * 0.65 }
         ]

      declaration scope B:
         a scope A
         output max content money
         output min content money
         output argmax content S
         output argmin content S

      scope B:
         definition max equals maximum of map each m among a.x to m.income
         definition min equals minimum of map each m among a.x to m.income
         definition argmax equals
           content of m among a.x such that m.income * 2.0 is maximum
         definition argmin equals
           content of m among a.x such that m.income + $5 is minimum
    }

    #[test]
    fn catala() {
        let out = b(&BIn {}).unwrap();
        assert_eq!((out.max, out.min), (Money::from_cents(900), Money::from_cents(0)));
        assert_eq!(out.argmax, S { id: 1.into(), income: Money::from_cents(900) });
        assert_eq!(out.argmin, S { id: 0.into(), income: Money::from_cents(0) });
    }
}

/// The line of `catala_conformance.rs` an error points to, trimmed.
fn error_line(err: Error) -> String {
    let line = match err {
        Error::ListEmpty { line, .. } | Error::NotSameLength { line, .. } => line,
        other => panic!("expected a list error, got {other:?}"),
    };
    let source: Vec<&str> = include_str!("catala_conformance.rs").lines().collect();
    source[line as usize - 1].trim().to_string()
}

/// tests/array/bad/omit_empty.catala_en: the arg-minimum of an empty list.
mod array_bad_omit_empty {
    use super::*;
    rustala! {
      declaration structure S:
        data id content integer
        data income content money

      declaration scope A:
         context output x content list of S
         context output y content list of S

      scope A:
         definition x equals [
            S { -- id: 0 -- income: $0 };
            S { -- id: 1 -- income: $4 + $5 };
            S { -- id: 2 -- income: $8 * 0.65 }
         ]
         definition y equals []

      declaration scope B:
         a scope A
         output argmax content S
         output max content money
         output argmin content S

      scope B:
         definition argmax equals
           (content of m among a.x such that m.income * 2.0 is maximum)
         definition max equals maximum of map each m among a.x to m.income
         definition argmin equals
           (content of m among a.y such that m.income + $5 is minimum)
    }

    #[test]
    fn catala() {
        let err = b(&BIn {}).unwrap_err();
        assert_eq!(error_line(err), "(content of m among a.y such that m.income + $5 is minimum)");
    }
}

/// tests/array/bad/map2.catala_en
mod array_bad_map2 {
    use super::*;
    rustala! {
      declaration scope A:
        output x content list of integer

      scope A:
        definition x equals
          map each (x,y) among ([1], [2 ; 3])
          to x + y
    }

    #[test]
    fn catala() {
        assert_eq!(error_line(a(&AIn {}).unwrap_err()), "map each (x,y) among ([1], [2 ; 3])");
    }
}

/// tests/array/good/exists.catala_en
mod array_exists {
    use super::*;
    rustala! {
      declaration scope ConditionnalitéBCAE7:
        internal pixels content list of (integer, money)
        output est_arable condition
        output est_arable2 condition

      scope ConditionnalitéBCAE7:
        definition pixels equals [(12, $12); (13, $14)]

        definition est_arable equals
          exists (année_pixel, pixel) among pixels such that
            année_pixel = 2025 and
            pixel >= $10

        definition est_arable2 equals
          exists (année_pixel, pixel) among
            (map each p among pixels to p.1, map each p among pixels to p.2)
          such that
            année_pixel = 2025 and
            pixel >= $10
    }

    #[test]
    fn catala() {
        let out = conditionnalité_b_c_a_e7(&ConditionnalitéBCAE7In {}).unwrap();
        assert_eq!((out.est_arable, out.est_arable2), (false, false));
    }
}

/// tests/array/good/fold.catala_en
mod array_fold {
    use super::*;
    rustala! {
      declaration scope A:
        output x content list of money
        output y content list of decimal

      scope A:
         definition x equals [$12; $13.50; $11; $100.1; $50.20]
         definition y equals [1.0; 2.0; 3.0; 4.0; 5.9]

      declaration scope B:
        a scope A
        output count content integer
        output max content money
        output min content money
        output total content money
        output reverse content list of money
        output ratios1 content (list of money, money)
        output ratios2 content money
        output ratios3 content (list of money, money)
        output sorted content list of money

      declaration insert content list of money
        depends on element content money,
                   lst content list of money
        equals
        let (lower, higher) equals
          combine all x among lst in (lower, higher) initially ([], []) with
            if x <= element then (lower ++ [x], higher) else (lower, higher ++ [x])
        in
        lower ++ [element] ++ higher

      scope B:
        definition count equals
          combine all x among a.x
          in acc initially 0
          with acc + 1

        definition max equals
          combine all x among a.x
          in acc initially - $1000
          with
            if x > acc then x else acc

        definition min equals
          combine all x among a.x
          in acc initially $1000
          with
            if x < acc then x else acc

        definition total equals
          combine all x among a.x
          in acc initially $0
          with x + acc

        definition reverse equals
          combine all x among a.x
          in acc initially []
          with [x] ++ acc

        definition ratios1 equals
          combine all x among a.x
          in (acc1, acc2) initially ([], $1)
          with (acc1 ++ [x + acc2], acc2 + x)

        definition ratios2 equals
          combine all (x, y) among (a.x, a.y)
          in acc initially $1
          with acc + x * y

        definition ratios3 equals
          combine all (x, y) among (a.x, a.y)
          in (acc1, acc2) initially ([], $1)
          with (acc1 ++ [x * y], acc2 * y)

        definition sorted equals
          combine all x among a.x
          in sorted initially []
          with insert of (x, sorted)
    }

    #[test]
    fn catala() {
        let out = b(&BIn {}).unwrap();
        assert_eq!(out.count, 5.into());
        assert_eq!((out.max, out.min, out.total), (Money::from_cents(10010), Money::from_cents(1100), Money::from_cents(18680)));
        assert_eq!(out.reverse, cents(&[5020, 10010, 1100, 1350, 1200]));
        assert_eq!(out.ratios1, (cents(&[1300, 2650, 3750, 13760, 18780]), Money::from_cents(18780)));
        assert_eq!(out.ratios2, Money::from_cents(76958));
        assert_eq!(out.ratios3, (cents(&[1200, 2700, 3300, 40040, 29618]), Money::from_cents(14160)));
        assert_eq!(out.sorted, cents(&[1100, 1200, 1350, 5020, 10010]));
    }
}

/// tests/stdlib/list.catala_en
mod stdlib_list {
    use super::*;
    rustala! {
      declaration scope Tsequence:
        output o1 content list of integer
        output o2 content list of money
        output o3 content list of integer
        output o4 content list of integer

      scope Tsequence:
        definition o1 equals List.sequence of 3, 6
        definition o2 equals
          map each x among List.sequence of -1, 1 to money of x
        definition o3 equals List.sequence of 3, 3
        definition o4 equals List.sequence of 3, -3

      declaration scope Tnth_element:
        output o1 content optional of money
        output o2 content optional of integer
        output o3 content optional of integer
        output o4 content optional of (decimal, integer)

      scope Tnth_element:
        definition o1 equals List.nth_element of [ $101 ; $102 ; $103 ], 2
        definition o2 equals List.nth_element of [ 12 ; 13 ; 14 ], 0
        definition o3 equals List.nth_element of [], 1
        definition o4 equals List.nth_element of [ (12.0, 44) ], 1

      declaration scope Tremove_nth_element:
        output o1 content list of money
        output o2 content list of decimal
        output o3 content list of integer
        output o4 content list of (decimal, integer)

      scope Tremove_nth_element:
        definition o1 equals List.remove_nth_element of [ $101 ; $102 ; $103 ], 2
        definition o2 equals List.remove_nth_element of [ 12.2 ; 13.3 ; 14.4 ], 0
        definition o3 equals List.remove_nth_element of [], 1
        definition o4 equals List.remove_nth_element of [ (12.0, 44) ], 1

      declaration scope Treverse:
        output o1 content list of money
        output o2 content list of decimal
        output o3 content list of integer
        output o4 content list of (decimal, integer)
        output o5 content list of list of integer

      scope Treverse:
        definition o1 equals List.reverse of [ $101 ; $102 ; $103 ]
        definition o2 equals List.reverse of [ 12.2 ; 13.3 ; 14.4 ]
        definition o3 equals List.reverse of []
        definition o4 equals List.reverse of [ (12.0, 44) ]
        definition o5 equals List.reverse of [ [ 1 ; 2 ; 3 ] ; [ 4 ; 5 ; 6 ] ]
    }

    fn decs(values: &[&str]) -> Vec<Decimal> {
        values.iter().map(|v| v.parse().unwrap()).collect()
    }

    #[test]
    fn catala() {
        let out = tsequence(&TsequenceIn {}).unwrap();
        assert_eq!((out.o1, out.o3, out.o4), (ints(&[3, 4, 5, 6]), ints(&[3]), ints(&[])));
        assert_eq!(out.o2, cents(&[-100, 0, 100]));
        let out = tnth_element(&Tnth_elementIn {}).unwrap();
        assert_eq!((out.o1, out.o2, out.o3), (Some(Money::from_cents(10200)), None, None));
        assert_eq!(out.o4, Some((decs(&["12.0"])[0].clone(), 44.into())));
        let out = tremove_nth_element(&Tremove_nth_elementIn {}).unwrap();
        assert_eq!(out.o1, cents(&[10100, 10300]));
        assert_eq!(out.o2, decs(&["12.2", "13.3", "14.4"]));
        assert_eq!((out.o3, out.o4), (ints(&[]), vec![]));
        let out = treverse(&TreverseIn {}).unwrap();
        assert_eq!(out.o1, cents(&[10300, 10200, 10100]));
        assert_eq!(out.o2, decs(&["14.4", "13.3", "12.2"]));
        assert_eq!(out.o3, ints(&[]));
        assert_eq!(out.o4, vec![(decs(&["12.0"])[0].clone(), 44.into())]);
        assert_eq!(out.o5, vec![ints(&[4, 5, 6]), ints(&[1, 2, 3])]);
    }
}

/// tests/tuples/good/tuplists.catala_en
mod tuplists {
    use super::*;
    rustala! {
      declaration lis1 content list of decimal equals
        [ 12.0; 13.0; 14.0; 15.0; 16.0; 17.0 ]

      declaration lis2 content list of money equals
        [ $10; $1; $100; $42; $17; $10 ]

      declaration lis3 content list of money equals
        [ $20; $200; $10; $23; $25; $12 ]

      declaration tlist content list of (decimal, money, money) equals
        map each (a, b, c) among (lis1, lis2, lis3) to (a, b, c)

      declaration grok
        content (money, decimal)
        depends on dec content decimal,
                   mon1 content money,
                   mon2 content money
        equals
        (mon1 * dec, mon1 / mon2)

      declaration scope S:
        output r1 content list of (money, decimal)
        output r2 content list of (money, decimal)
        output r3 content list of (money, decimal)
        output r4 content list of (money, decimal)
        output r5 content list of (money, decimal)
        output r6 content list of (money, decimal)

      scope S:
        definition r1 equals map each x among tlist to (grok of x)
        definition r2 equals map each x among (lis1, lis2, lis3) to (grok of x)
        definition r3 equals
          map each (x, y, z) among (lis1, lis2, lis3) to (grok of (x, y, z))
        definition r4 equals map each (x, y, z) among tlist to (x * y, y / z)
        definition r5 equals
          map each (x, y, z) among (lis1, lis2, lis3) to (x * y, y / z)
        definition r6 equals
          let lis12 equals map each (x, y) among (lis1, lis2) to (x, y) in
          map each (xy, z) among (lis12, lis3) to (xy.1 * xy.2, xy.2 / z)
    }

    #[test]
    fn catala() {
        let out = s(&SIn {}).unwrap();
        let money = cents(&[12000, 1300, 140000, 63000, 27200, 17000]);
        let ratios: Vec<Decimal> = [(10, 20), (1, 200), (100, 10), (42, 23), (17, 25), (10, 12)]
            .iter()
            .map(|&(a, b)| rustala::runtime::ops::div(&Integer::from(a), &Integer::from(b), SITE).unwrap())
            .collect();
        let expected: Vec<(Money, Decimal)> = money.into_iter().zip(ratios).collect();
        for r in [out.r1, out.r2, out.r3, out.r4, out.r5, out.r6] {
            assert_eq!(r, expected);
        }
    }

    const SITE: rustala::runtime::ops::Site =
        rustala::runtime::ops::Site { rounding: rustala::runtime::Rounding::Abort, file: "", line: 0 };
}

/// tests/func/good/closure_conversion_reduce.catala_en
mod closure_conversion_reduce {
    use super::*;
    rustala! {
      declaration scope S:
         input x content list of integer
         output y content integer

      scope S:
        definition y equals
          content of potential_max among x such that potential_max is minimum or if list empty then -1
    }

    /// derived: the minimum of the list, or -1 for an empty list.
    #[test]
    fn derived() {
        assert_eq!(s(&SIn { x: ints(&[5, 2, 9]) }).unwrap().y, 2.into());
        assert_eq!(s(&SIn { x: ints(&[]) }).unwrap().y, (-1).into());
    }
}

/// tests/func/good/closure_conversion2.catala_en
mod closure_conversion2 {
    use super::*;
    rustala! {
      declaration sort_assoc
        content list of (integer, anything of type t)
        depends on l content list of (integer, anything of type t)
        equals
          let (result, remaining) equals
            combine all bnd among l in (acc, rem) initially ([], l)
            with
                let elt equals
                  content of (i, x) among rem such that i is minimum
                in
                (acc ++ [ elt ],
                 list of bnd among rem such that bnd.1 != elt.1)
          in
          result

      declaration scope Test:
        output r content list of (integer, money)

      scope Test:
        definition r equals
        sort_assoc of [(1, $3); (44, $2); (2, $1); (3, $2); (-1, $5); (100, $100); (0, $10)]
    }

    #[test]
    fn catala() {
        let expected: Vec<(Integer, Money)> =
            [(-1, 500), (0, 1000), (1, 300), (2, 100), (3, 200), (44, 200), (100, 10000)]
                .iter()
                .map(|&(i, c)| (i.into(), Money::from_cents(c)))
                .collect();
        assert_eq!(test(&TestIn {}).unwrap().r, expected);
    }
}

/// tests/tuples/good/tuples.catala_en
mod tuples {
    use super::*;
    rustala! {
      declaration structure Str:
        data x1 content (integer, date)

      declaration enumeration En:
        -- One content Str
        -- Two content (integer, Str)

      declaration str content Str equals
        Str { --x1: (12, |2001-01-01|) }

      declaration f2 content decimal
        depends on str content Str,
                   en content En
        equals
        match en with pattern
        -- One content str1:
           let a equals str.x1.1 in
           let (b, w) equals str1.x1 in
           a / b
        -- Two content z:
           let (z1, z2) equals z in z1 / 2

      declaration scope Test:
        output o content (date, decimal)

      scope Test:
        definition o equals
            (|2001-01-03|,
              f2 of str, Two content (12, str))

        assertion o = (|2001-01-03|, 6.0)
    }

    #[test]
    fn catala() {
        assert_eq!(test(&TestIn {}).unwrap().o, (date("2001-01-03"), "6.0".parse().unwrap()));
    }
}

/// tests/arithmetic/good/rounding.catala_en
mod arithmetic_rounding {
    use super::*;
    rustala! {
      declaration scope A:
        output o condition

      scope A:
        assertion (money of -0.015 = -$$0.02)
        assertion (money of -0.011 = -$$0.01)
        assertion (money of -0.005 = -$$0.01)
        assertion (money of -0.001 = $0.00)
        assertion (money of 0.000 = $0.00)
        assertion (money of 0.001 = $0.00)
        assertion (money of 0.005 = $0.01)
        assertion (money of 0.011 = $0.01)
        assertion (money of 0.015 = $0.02)
        assertion (money of 15 = $15)

        assertion (-0.015 * $1 = -$$0.02)
        assertion (-0.011 * $1 = -$$0.01)
        assertion (-0.005 * $1 = -$$0.01)
        assertion (-0.001 * $1 = $0.00)
        assertion (0.000 * $1 = $0.00)
        assertion (0.001 * $1 = $0.00)
        assertion (0.005 * $1 = $0.01)
        assertion (0.011 * $1 = $0.01)
        assertion (0.015 * $1 = $0.02)

        assertion (round of (-$$1.5) = -$$2)
        assertion (round of (-$$1.1) = -$$1)
        assertion (round of (-$$0.5) = -$$1)
        assertion (round of (-$$0.1) = $0)
        assertion (round of $0.0 = $0)
        assertion (round of $0.1 = $0)
        assertion (round of $0.5 = $1)
        assertion (round of $1.1 = $1)
        assertion (round of $1.5 = $2)

        assertion (round of (-1.5) = -2.0)
        assertion (round of (-1.1) = -1.0)
        assertion (round of (-0.5) = -1.0)
        assertion (round of (-0.1) = 0.0)
        assertion (round of 0.0 = 0.0)
        assertion (round of 0.1 = 0.0)
        assertion (round of 0.5 = 1.0)
        assertion (round of 1.1 = 1.0)
        assertion (round of 1.5 = 2.0)

        assertion (integer of 1.5 = 1)
        assertion (integer of -42.443 = -42)
        assertion (integer of $23.65 = 24)
    }

    #[test]
    fn catala() {
        assert!(!a(&AIn {}).unwrap().o);
    }
}

/// tests/dec/good/rounding.catala_en
mod dec_rounding {
    use super::*;
    rustala! {
      declaration scope A:
        output x content decimal
        output y content decimal
        output x1 content decimal
        output y1 content decimal

      scope A:
        definition x equals 84.648665
        definition y equals 4.368297
        definition x1 equals round of x
        definition y1 equals round of y
    }

    #[test]
    fn catala() {
        let out = a(&AIn {}).unwrap();
        assert_eq!((out.x1, out.y1), ("85.0".parse().unwrap(), "4.0".parse().unwrap()));
    }
}

/// tests/array/good/find.catala_en
mod array_find {
    use super::*;
    rustala! {
      declaration lst content list of (money, decimal) equals [
        ($124, 114.2);
        ($128, 118.2);
        ($12, 1.2);
        ($125, 115.2);
        ($126, 116.2);
        ($127, 117.2);
        ($120, 110.2);
        ($121, 111.2);
        ($122, 112.2);
        ($129, 119.8);
        ($129, 119.3);
        ($129, 119.9);
        ($123, 113.2);
      ]
      declaration scope S:
        output o1 content optional of (money, decimal)
        output o2 content optional of (money, decimal)
        output o3 content optional of (money, decimal)
        output o4 content optional of (money, decimal)
        output o5 content optional of (money, decimal)
        output o6 content optional of (money, decimal)
        output o7 content optional of (money, decimal)
      scope S:
        definition o1 equals content of x among lst such that x.1 <= $121
        definition o2 equals content of (m, d) among [] such that m > $0
        definition o3 equals content of x among lst such that x = ($129, 119.3)
        definition o4 equals content of x among lst such that x >= ($129, 119.81)
        definition o5 equals content of (m, d) among lst such that m = $129
        definition o6 equals content of (m, d) among lst such that d < 1.0
        definition o7 equals content of (m, d) among lst such that m / (d * $1) < 1.08
    }

    #[test]
    fn catala() {
        let out = s(&SIn {}).unwrap();
        let p = |m: i64, d: &str| Some((Money::from_units(m), d.parse::<Decimal>().unwrap()));
        assert_eq!(out.o1, p(12, "1.2"));
        assert_eq!(out.o2, None);
        assert_eq!(out.o3, p(129, "119.3"));
        assert_eq!(out.o4, p(129, "119.9"));
        assert_eq!(out.o5, p(129, "119.8"));
        assert_eq!(out.o6, None);
        assert_eq!(out.o7, p(129, "119.8"));
    }
}

/// tests/array/good/sort2.catala_en, o4 adapted (see below).
mod array_sort2 {
    use super::*;
    rustala! {
      declaration scope Tsort1:
        output o1 content list of (optional of money, integer)
        output o2 content list of (optional of money, integer)
        output o3 content list of (optional of money, integer)
        output o4 content list of (optional of money, integer)
        output o5 content list of (optional of money, integer)

      scope Tsort1:
        definition o1 equals
          sort [(Absent, 4); (Absent, 2); (Absent, 3)] in increasing order
        definition o2 equals
          sort all (a, n) among [(Absent, 4); (Absent, 2); (Absent, 3)] in increasing order of a
        definition o3 equals
          sort all (a, n) among [(Absent, 4); (Absent, 2); (Absent, 3)] in increasing order of n
        // Catala's o4 sorts `of []`: a constant key with no element type
        // for Rust to pick. `of 0` is the same constant key.
        definition o4 equals
          sort all (a, n) among [(Absent, 4); (Absent, 2); (Absent, 3)] in increasing order of 0
        definition o5 equals
          let bla equals
            sort all (a, n) among [(Absent, 4); (Absent, 2); (Absent, 3)] in increasing order of a
          in
          []
    }

    #[test]
    fn catala() {
        let out = tsort1(&Tsort1In {}).unwrap();
        let l = |ns: &[i64]| ns.iter().map(|&n| (None, Integer::from(n))).collect::<Vec<(Option<Money>, Integer)>>();
        assert_eq!(out.o1, l(&[2, 3, 4]));
        assert_eq!(out.o2, l(&[4, 2, 3]));
        assert_eq!(out.o3, l(&[2, 3, 4]));
        assert_eq!(out.o4, l(&[4, 2, 3]));
        assert_eq!(out.o5, l(&[]));
    }
}

/// tests/typing/good/option.catala_en
mod typing_option {
    use super::*;
    rustala! {
      declaration scope S:
        output o content optional of (integer, money)

      scope S:
        definition o equals Present content (12, $13)

      declaration scope S2:
        output o content optional of list of optional of boolean

      declaration option_join content optional of anything of type t
        depends on left_opt content optional of anything of type t,
                   right_opt content optional of anything of type t
        equals match left_opt with pattern
          -- Present content x : Present content x
          -- Absent : right_opt

      declaration option_dft content anything of type t
        depends on opt content optional of anything of type t,
                   default content anything of type t
        equals
        match opt with pattern
        -- Present content x : x
        -- Absent : default

      scope S2:
        definition o equals
          let x equals Absent in
          let y equals option_join of (x, Absent) in
          let z equals option_join of (y, Present content true) in
          Present content [Present content (option_dft of (z, false));
                           Present content (option_dft of (y, true))]
    }

    #[test]
    fn catala() {
        assert_eq!(s(&SIn {}).unwrap().o, Some((12.into(), Money::from_units(13))));
        assert_eq!(s2(&S2In {}).unwrap().o, Some(vec![Some(true), Some(true)]));
    }
}

/// tests/scope/good/simple.catala_en
mod scope_simple {
    use super::*;
    rustala! {
      declaration scope Foo:
        output bar content integer

      scope Foo:
        definition bar equals 0
    }

    #[test]
    fn catala() {
        assert_eq!(foo(&FooIn {}).unwrap().bar, 0.into());
    }
}

/// tests/array/good/aggregation_4.catala_en
mod array_aggregation_4 {
    use super::*;
    rustala! {
      declaration structure Period:
        data begin content date
        data end content date

      declaration scope Section121SinglePerson:
        // Invariant: the periods in the collection are disjoint
        input date_of_sale_or_exchange content date
        input property_ownage content list of Period
        internal aggregate_periods_from_last_five_years content duration
          depends on periods content list of Period
        output requirements_ownership_met condition

      scope Section121SinglePerson:
        definition aggregate_periods_from_last_five_years of periods equals
          sum duration of
            map each period among periods to
              if date_of_sale_or_exchange <= period.begin + 5 year then
                period.end - period.begin
              else (if date_of_sale_or_exchange >= period.end + 5 year then
                0 day
              else ((period.end + 5 year) - date_of_sale_or_exchange))

        rule requirements_ownership_met under condition
          aggregate_periods_from_last_five_years of property_ownage >= 730 day
        consequence fulfilled
    }

    /// derived: Catala's test only compiles the program. Two years owned
    /// within the last five meet the requirement; one does not.
    #[test]
    fn derived() {
        let period = |a: &str, b: &str| Period { begin: date(a), end: date(b) };
        let run = |periods: Vec<Period>| {
            section121_single_person(&Section121SinglePersonIn {
                date_of_sale_or_exchange: date("2024-01-01"),
                property_ownage: periods,
            })
            .unwrap()
            .requirements_ownership_met
        };
        assert!(run(vec![period("2020-01-01", "2022-06-01")]));
        assert!(!run(vec![period("2021-01-01", "2022-01-01")]));
        // Only the part after 2019-01-01 counts: 2019-01-01 to 2020-06-01 is 517 days.
        assert!(!run(vec![period("2010-01-01", "2020-06-01")]));
    }
}

/// tests/introspection/good/eq.catala_en
mod introspection_eq {
    use super::*;
    rustala! {
      declaration scope TBase:
        output x content list of boolean
        output y content list of boolean

      scope TBase:
        definition x equals [
          false = false;
          12 = 12;
          12.00 = 12.00;
          $12.12 = $12.12;
          |2021-01-01| = |2021-01-01|;
          1 year + 3 month + 2 day = 1 year + 3 month + 2 day
        ]

        assertion for all a among x we have a

        definition y equals [
          false = true;
          12 = 13;
          12.00 = 12.01;
          $12.12 = $12.13;
          |2021-01-01| = |2021-01-02|;
          1 year + 3 month = 1 year + 4 month
        ]

        assertion for all a among y we have not a

      declaration scope TPoly:
        output x content list of boolean
        output y content list of boolean

      scope TPoly:
        definition x equals [
          Present content $12 = Present content $12;
          [ 1; 2; 3; 0 ] = [ 1; 2; 3; 0 ]
        ]

        assertion for all a among x we have a

        definition y equals [
          Absent = Present content 1;
          Present content $12 = Present content $13;
          [] = [12];
          [ 1; 2; 3; 0 ] = [ 1; 2; 3; 4 ];
          [ 1; 2; 3 ] = [ 1; 2; 3; 4 ]
        ]

        assertion for all a among y we have not a

      declaration scope TTuple:
        output x content list of boolean
        output y content list of boolean

      scope TTuple:
        definition x equals [
          (1, 2) = (1, 2);
          (1.12, 1.13, 14.1) = (1.12, 1.13, 14.1);
          (1, $2, 3.4, 365 day) = (1, $2, 3.4, 365 day);
          (1, (2, 3, 4), (5, 6), (7, (8, 9))) = (1, (2, 3, 4), (5, 6), (7, (8, 9)))
        ]

        assertion for all a among x we have a

        definition y equals [
          (1, 2) = (1, 3);
          (1.12, 1.13, 14.1) = (100.0, 1.13, 14.1);
          (1, $2, 3.4, 365 day) = (1, $2.1, 3.4, 365 day);
          (1, (2, 3, 4), (5, 6), (7, (8, 9))) =
            (1, (2, 3, 4), (5, 9), (7, (8, 9)))
        ]

        assertion for all a among y we have not a
    }

    #[test]
    fn catala() {
        assert!(t_base(&TBaseIn {}).is_ok());
        assert!(t_poly(&TPolyIn {}).is_ok());
        assert!(t_tuple(&TTupleIn {}).is_ok());
    }
}

/// tests/introspection/good/cmp.catala_en
mod introspection_cmp {
    use super::*;
    rustala! {
      declaration scope TBase:
        output x content list of boolean
        output y content list of boolean

      scope TBase:
        definition x equals [
          false <= false;
          12 <= 12;
          12.00 <= 12.00;
          $12.12 <= $12.12;
          |2021-01-01| <= |2021-01-01|;
          1 year + 3 month <= 1 year + 3 month;
          false < true;
          12 < 13;
          12.00 < 121.00;
          $12.12 < $12.13;
          |2021-01-01| < |2021-01-02|;
          1 year + 3 month < 1 year + 4 month
        ]

        assertion for all a among x we have a

        definition y equals [
          false > false;
          12 > 12;
          12.00 > 12.00;
          $12.12 > $12.12;
          |2021-01-01| > |2021-01-01|;
          1 year + 3 month > 1 year + 3 month;
          false >= true;
          12 >= 13;
          12.00 >= 121.00;
          $12.12 >= $12.13;
          |2021-01-01| >= |2021-01-02|;
          1 year + 3 month >= 1 year + 4 month
        ]

        assertion for all a among y we have not a

      declaration scope TPoly:
        output x content list of boolean

      scope TPoly:
        definition x equals [
          Absent < Present content $12;
          Present content $12 < Present content $13;
          [] < [ 0 ];
          [ 1; 2; 3; 0 ] < [ 1; 2; 3; 1 ];
          [ 1; 2; 3; 0 ] < [ 1; 2; 3; 0; 1 ];
          [ 1; 2; 3; 0 ] < [ 100; 2; 3; 0 ]
        ]

        assertion for all a among x we have a

      declaration scope TTuple:
        output x content list of boolean

      scope TTuple:
        definition x equals [
          (1, 2) >= (1, 2);
          (1.12, 1.14, 14.0) >= (1.12, 1.13, 14.1);
          (1, $2, 3.4, 366 day) >= (1, $2, 3.4, 365 day);
          (1, (2, 3, 4), (6, 6), (7, (8, 9))) > (1, (2, 3, 4), (5, 6), (7, (8, 9)))
        ]

        assertion for all a among x we have a

      declaration structure S:
        data f1 content boolean
        data f2 content decimal
        data f3 content list of (money, duration)

      declaration scope TStruct:
        output y content list of boolean

      scope TStruct:
        definition y equals [
          S { -- f1:true -- f2:1.111 --f3:[] } <= S { -- f1:false -- f2:1.111 --f3:[] };
          S { -- f1:true -- f2:1.111 --f3:[] } > S { -- f1:true -- f2:1.1111 --f3:[] };
          S { -- f1:true -- f2:1.111 --f3:[($1, 33 day)] } < S { -- f1:true -- f2:1.111 --f3:[] };
          S { -- f1:false -- f2:1.0 --f3:[($0, 33 day); ($3, 66 day)] } >=
            S { -- f1:false -- f2:1.0 --f3:[($1, 33 day); ($2, 67 day)] }
        ]

        assertion for all a among y we have not a

      declaration enumeration E:
        -- C0
        -- C1 content boolean
        -- C2 content decimal
        -- C3 content list of (money, duration)
        -- C4 content S

      declaration scope TEnum:
        output x content list of boolean

      scope TEnum:
        definition x equals [
          C0 < C1 content false;
          C1 content false < C2 content 12.12;
          C1 content true > C1 content false;
          C2 content 42.0 >= C2 content 0.0;
          C3 content [] < C3 content [($1, 33 day)];
          C3 content [($1, 32 day); ($2, 66 day)] < C3 content [($1, 33 day); ($2, 50 day)];
          C4 content S { -- f1:true -- f2:1.111 --f3:[] } >
            C4 content S { -- f1:true -- f2:1.11 --f3:[] }
        ]

        assertion for all a among x we have a
    }

    #[test]
    fn catala() {
        assert!(t_base(&TBaseIn {}).is_ok());
        assert!(t_poly(&TPolyIn {}).is_ok());
        assert!(t_tuple(&TTupleIn {}).is_ok());
        assert!(t_struct(&TStructIn {}).is_ok());
        assert!(t_enum(&TEnumIn {}).is_ok());
    }
}

/// tests/array/good/sort.catala_en. Catala's `Period` comes from its
/// standard library; it is declared here.
mod array_sort {
    use super::*;
    rustala! {
      declaration structure Period:
        data begin content date
        data end content date

        declaration l1 content list of (Period, integer) equals
           []
        declaration l2 content list of (Period, integer) equals
           [ (Period { -- begin: |2020-01-01| -- end: |2020-01-10| }, 1) ]
        declaration l3 content list of (Period, integer) equals
            [
              (Period { -- begin: |2020-01-01| -- end: |2020-01-10| }, 1);
              (Period { -- begin: |2020-02-01| -- end: |2020-01-10| }, 2)
            ]
        declaration l4 content list of (Period, money) equals
            [
              (Period { -- begin: |2020-12-01| -- end: |2020-01-10| }, $7);
              (Period { -- begin: |2020-02-01| -- end: |2020-01-10| }, $2);
              (Period { -- begin: |2020-01-01| -- end: |2020-01-10| }, $1);
              (Period { -- begin: |2020-04-01| -- end: |1999-01-01| }, $3);
              (Period { -- begin: |2020-06-01| -- end: |2020-01-10| }, $400);
              (Period { -- begin: |2020-11-01| -- end: |2020-01-10| }, $5);
              (Period { -- begin: |2020-11-02| -- end: |2020-01-10| }, $6)
            ]
        declaration l5 content list of (Period, decimal) equals
            [
              (Period { -- begin: |2020-01-01| -- end: |2020-01-04| }, 1.0);
              (Period { -- begin: |2020-02-01| -- end: |2020-01-12| }, 3.0);
              (Period { -- begin: |2020-02-01| -- end: |2020-01-10| }, 4.0);
              (Period { -- begin: |2020-01-01| -- end: |2020-01-03| }, 2.0)
            ]

      declaration scope Tsort1:
        output o1 content list of (Period, integer)
        output o2 content list of (Period, integer)
        output o3 content list of (Period, integer)
        output o4 content list of (Period, money)
        output o5 content list of (Period, decimal)

      scope Tsort1:
        definition o1 equals
          sort l1 in increasing order
        definition o2 equals
          sort l2 in increasing order
        definition o3 equals
          sort l3 in increasing order
        definition o4 equals
          sort l4 in increasing order
        definition o5 equals
          sort l5 in increasing order

      declaration scope Tsort2:
        output o1 content list of (Period, integer)
        output o2 content list of (Period, integer)
        output o3 content list of (Period, integer)
        output o4 content list of (Period, money)
        output o5 content list of (Period, decimal)

      scope Tsort2:
        definition o1 equals
          sort l1 in decreasing order
        definition o2 equals
          sort l2 in decreasing order
        definition o3 equals
          sort l3 in decreasing order
        definition o4 equals
          sort l4 in decreasing order
        definition o5 equals
          sort l5 in decreasing order

      declaration scope Tsort3:
        output o1 content list of (Period, integer)
        output o2 content list of (Period, integer)
        output o3 content list of (Period, integer)
        output o4 content list of (Period, money)
        output o5 content list of (Period, decimal)

      scope Tsort3:
        definition o1 equals
          sort all x among l1 in decreasing order of x.1.end
        definition o2 equals
          sort all x among l2 in decreasing order of x.1.end
        definition o3 equals
          sort all x among l3 in decreasing order of x.1.end
        definition o4 equals
          sort all x among l4 in decreasing order of x.1.end
        definition o5 equals
          sort all x among l5 in decreasing order of x.1.end

      declaration scope Tsort4:
        output o1 content list of (Period, integer)
        output o2 content list of (Period, integer)
        output o3 content list of (Period, integer)
        output o4 content list of (Period, money)
        output o5 content list of (Period, decimal)

      scope Tsort4:
        definition o1 equals
          sort all (p, x) among l1 in increasing order of x
        definition o2 equals
          sort all (p, x) among l2 in increasing order of x
        definition o3 equals
          sort all (p, x) among l3 in increasing order of x
        definition o4 equals
          sort all (p, x) among l4 in increasing order of x
        definition o5 equals
          sort all (p, x) among l5 in increasing order of x

      declaration scope Tsort5:
        output o1 content list of (Period, integer)
        output o2 content list of (Period, integer)
        output o3 content list of (Period, integer)
        output o4 content list of (Period, money)
        output o5 content list of (Period, decimal)

      scope Tsort5:
        definition o1 equals
          sort all (p, x) among l1 in increasing order of p.begin and then x
        definition o2 equals
          sort all (p, x) among l2 in increasing order of p.begin and then x
        definition o3 equals
          sort all (p, x) among l3 in increasing order of p.begin and then x
        definition o4 equals
          sort all (p, x) among l4 in increasing order of p.begin and then x
        definition o5 equals
          sort all (p, x) among l5 in increasing order of p.begin and then x
    }

    /// The second component of each element, as Catala prints it.
    fn seconds<T: std::fmt::Display>(l: &[(Period, T)]) -> Vec<String> {
        l.iter().map(|(_, x)| x.to_string()).collect()
    }

    macro_rules! check {
        ($out:expr, $o3:expr, $o4:expr, $o5:expr) => {{
            let out = $out;
            assert!(out.o1.is_empty());
            assert_eq!(out.o2, vec![(Period { begin: date("2020-01-01"), end: date("2020-01-10") }, 1.into())]);
            assert_eq!(seconds(&out.o3), $o3);
            let o4: Vec<String> = $o4.iter().map(|m: &&str| format!("${m}.00")).collect();
            assert_eq!(seconds(&out.o4), o4);
            assert_eq!(seconds(&out.o5), $o5);
        }};
    }

    #[test]
    fn catala() {
        check!(tsort1(&Tsort1In {}).unwrap(), ["1", "2"], ["1", "2", "3", "400", "5", "6", "7"], ["2.0", "1.0", "4.0", "3.0"]);
        check!(tsort2(&Tsort2In {}).unwrap(), ["2", "1"], ["7", "6", "5", "400", "3", "2", "1"], ["3.0", "4.0", "1.0", "2.0"]);
        check!(tsort3(&Tsort3In {}).unwrap(), ["1", "2"], ["7", "2", "1", "400", "5", "6", "3"], ["3.0", "4.0", "1.0", "2.0"]);
        check!(tsort4(&Tsort4In {}).unwrap(), ["1", "2"], ["1", "2", "3", "5", "6", "7", "400"], ["1.0", "2.0", "3.0", "4.0"]);
        check!(tsort5(&Tsort5In {}).unwrap(), ["1", "2"], ["1", "2", "3", "400", "5", "6", "7"], ["1.0", "2.0", "3.0", "4.0"]);
    }
}

/// tests/bool/good/test_xor.catala_en
mod bool_test_xor {
    use super::*;
    rustala! {
       declaration scope TestXor:
        context output t_xor_t content boolean
        context output t_xor_f content boolean
        context output f_xor_t content boolean
        context output f_xor_f content boolean

      scope TestXor:
        definition t_xor_t equals true xor true
        definition f_xor_t equals false xor true
        definition t_xor_f equals true xor false
        definition f_xor_f equals false xor false
    }

    #[test]
    fn catala() {
        let out = test_xor(&TestXorIn { t_xor_t: None, t_xor_f: None, f_xor_t: None, f_xor_f: None }).unwrap();
        assert_eq!((out.t_xor_t, out.t_xor_f, out.f_xor_t, out.f_xor_f), (false, true, true, false));
    }
}

/// tests/struct/good/same_name_fields.catala_en
mod struct_same_name_fields {
    use super::*;
    rustala! {
      declaration structure Foo:
        data f content integer

      declaration structure Bar:
        data f content integer

       declaration scope A:
        context output x content Foo
        context output y content integer

      scope A:
        definition x equals Foo { -- f: 1 }
        definition y equals x.Foo.f
    }

    #[test]
    fn catala() {
        let out = a(&AIn { x: None, y: None }).unwrap();
        assert_eq!(out.x, Foo { f: 1.into() });
        assert_eq!(out.y, 1.into());
    }
}

/// Not a Catala test: a field qualified by a scope's name, `t.S.f`, which
/// names `S`'s output structure. catala-examples' aides_logement reads
/// `traitement_formule.CalculAidePersonnaliséeLogementLocatif.aide_finale_formule_initiale`
/// after `let traitement_formule equals output of ... with { ... }`.
mod struct_scope_qualified_fields {
    use super::*;
    rustala! {
      declaration scope Inner:
        input x content integer
        internal doubled content integer
        output y content integer
        output z content boolean

      declaration scope Outer:
        sub scope Inner
        output a content integer
        output b content boolean
        output c content integer

      scope Inner:
        definition doubled equals x * 2
        definition y equals doubled + 1
        definition z equals x > 2

      scope Outer:
        definition sub.x equals 1
        definition a equals
          let t equals output of Inner with { -- x: 3 } in
          t.Inner.y + t.y
        definition b equals (output of Inner with { -- x: 3 }).Inner.z
        definition c equals sub.Inner.y
    }

    #[test]
    fn scope_qualified() {
        let out = outer(&OuterIn {}).unwrap();
        assert_eq!(out.a, 14.into());
        assert!(out.b);
        assert_eq!(out.c, 3.into());
    }
}

/// tests/struct/good/struct_update.catala_en
mod struct_update {
    use super::*;
    rustala! {
      declaration structure Str:
        data fld1 content integer
        data fld2 content money
        data fld3 content date

       declaration scope S:
        internal s0 content Str
        output s1 content Str
        output s2 content Str
        output s3 content Str
        output s4 content Str
        output s5 content Str

      scope S:
        definition s0 equals Str {
          -- fld1: 0
          -- fld2: $1
          -- fld3: |2003-01-01|
        }
        definition s1 equals s0 but replace { -- fld1: 99 }
        definition s2 equals s0 but replace { -- fld2: $99 }
        definition s3 equals s2 but replace { -- fld1: 99 -- fld3: |2099-01-01| }
        definition s4 equals s3 but replace { -- fld1: 100 -- fld2: $100 -- fld3: |2100-01-01| }
        definition s5 equals s0
          but replace { -- fld1: 99 }
          but replace { -- fld2: $99 }
          but replace { -- fld1: 100 -- fld3 : |2100-01-01| }
    }

    #[test]
    fn catala() {
        let out = s(&SIn {}).unwrap();
        let str = |f1: i64, f2: i64, f3: &str| Str { fld1: f1.into(), fld2: Money::from_units(f2), fld3: date(f3) };
        assert_eq!(out.s1, str(99, 1, "2003-01-01"));
        assert_eq!(out.s2, str(0, 99, "2003-01-01"));
        assert_eq!(out.s3, str(99, 99, "2099-01-01"));
        assert_eq!(out.s4, str(100, 100, "2100-01-01"));
        assert_eq!(out.s5, str(100, 99, "2100-01-01"));
    }
}

/// tests/introspection/bad/durations.catala_en
mod introspection_bad_durations {
    use super::*;
    rustala! {
      declaration structure St:
        data a content integer
        data b content optional of duration

      declaration enumeration E:
        -- A
        -- S content St

      declaration scope S1:
        output o content boolean
      declaration scope S2:
        output o content boolean
      declaration scope S3:
        output o content boolean
      declaration scope S4:
        output o content boolean

      scope S1:
        definition o equals A > A
      scope S2:
        definition o equals
          S content St { -- a: 12 -- b: Absent } >=
          S content St { -- a: 12 -- b: Absent }
      scope S3:
        definition o equals
          S content St { -- a: 12 -- b: Present content (3 year + 2 month) } >=
          S content St { -- a: 12 -- b: Present content 3 year }
      scope S4:
        definition o equals
          S content St { -- a: 12 -- b: Present content (3 year + 2 month + 1 day) } >=
          S content St { -- a: 12 -- b: Present content 3 year }
    }

    #[test]
    fn catala() {
        assert!(!s1(&S1In {}).unwrap().o);
        assert!(s2(&S2In {}).unwrap().o);
        assert!(s3(&S3In {}).unwrap().o);
        // Catala: ambiguous comparison between durations in different units.
        assert!(matches!(s4(&S4In {}), Err(Error::UncomparableDurations { .. })));
    }
}

/// tests/backends/nested_options.catala_en
mod backends_nested_options {
    use super::*;
    rustala! {
      declaration scope S:
        input i content optional of optional of integer
        output o content integer

      scope S:
        definition o equals
          match i with pattern
          -- Absent: 0
          -- Present content x:
             match x with pattern
             -- Absent: 1
             -- Present content n: 2


      declaration scope Test:
        output o scope S

      scope Test:
        definition o.i equals Present content Absent
    }

    #[test]
    fn catala() {
        assert_eq!(test(&TestIn {}).unwrap().o.o, 1.into());
        assert_eq!(s(&SIn { i: None }).unwrap().o, 0.into());
        assert_eq!(s(&SIn { i: Some(Some(5.into())) }).unwrap().o, 2.into());
    }
}

/// tests/backends/simple.catala_en, run rather than compiled to C
mod backends_simple {
    use super::*;
    rustala! {
      declaration structure Foo:
        data x content boolean
        data y content decimal

      declaration enumeration Bar:
        -- No
        -- Yes content Foo


      declaration scope Baz:
        context a content Bar
        output b content decimal
        output c content list of decimal

      scope Baz:
        definition a equals No

        definition b equals
          match a with pattern
          -- No: 0.0
          -- Yes content foo: foo.y + if foo.x then 1.0 else 0.0

        exception definition b under condition
          a with pattern No
        consequence equals 42.0

        definition c equals [b;b]
    }

    #[test]
    fn catala() {
        // Catala's test checks the C backend's output; this runs it.
        let out = baz(&BazIn { a: None }).unwrap();
        let d = |x: &str| x.parse::<Decimal>().unwrap();
        assert_eq!(out.b, d("42.0"));
        assert_eq!(out.c, vec![d("42.0"), d("42.0")]);
        let yes = Bar::Yes(Foo { x: true, y: d("1.5") });
        assert_eq!(baz(&BazIn { a: Some(yes) }).unwrap().b, d("2.5"));
    }
}

/// tests/trace/good/bit_of_everything.catala_en
mod trace_bit_of_everything {
    use super::*;
    rustala! {
      declaration f
        content boolean
        depends on x content integer
        equals
          if x = 0 then false else true

      declaration scope A:
        input i content boolean
        output f_scope_a content boolean depends on x content integer
        output a_A content boolean

      scope A:
        definition f_scope_a of x equals
          match (if x = 3 then Absent else Present content 3) with pattern
          -- Absent : false
          -- anything : true
        definition a_A equals i


      declaration scope T:
        output a_T content boolean
        ssv scope A
        internal g content boolean depends on x content integer
        output res content A

      scope T:
        definition ssv.i equals let zzz equals 333 in true

        label base
        definition a_T equals ssv.a_A

        label one exception base
        definition a_T
        under condition 42 = 42
        consequence equals
          not ssv.a_A

        label two exception one
        definition a_T
        under condition 43 > 43
        consequence equals
          not (ssv.f_scope_a of 2 or ssv.a_A)

        definition g of x equals
          match (if x = 3 then Absent else Present content 3) with pattern
          -- Absent : false
          -- anything : true

        definition res equals
          output of A with { -- i: f of 2 or g of 3 }

        assertion 42 = 42
    }

    #[test]
    fn catala() {
        let out = t(&TIn {}).unwrap();
        assert!(!out.a_T);
        assert!(out.res.a_A);
    }
}
