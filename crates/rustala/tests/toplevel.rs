//! Top-level definitions beyond Catala's tests.

use rustala::runtime::Error;
use rustala::{rustala, Decimal, Integer, Money};

mod shadowing {
    use super::*;
    rustala! {
      declaration x content integer equals 1
      declaration f content integer depends on x content integer equals x + 10
      declaration g content integer equals let x equals 5 in x

      declaration scope S:
        input x content integer
        output from_input content integer
        output from_param content integer
        output from_let content integer

      scope S:
        definition from_input equals x
        definition from_param equals f of 2
        definition from_let equals g

      declaration scope T:
        output from_global content integer

      scope T:
        definition from_global equals x
    }

    #[test]
    fn locals_and_scope_variables_hide_top_level_definitions() {
        let out = s(&SIn { x: 100.into() }).unwrap();
        assert_eq!((out.from_input, out.from_param, out.from_let), (100.into(), 12.into(), 5.into()));
        assert_eq!(t(&TIn {}).unwrap().from_global, 1.into());
    }
}

mod values {
    use super::*;
    rustala! {
      declaration enumeration Status:
        -- Single
        -- Couple content integer

      declaration structure Rates:
        data base content decimal
        data per_child content money depends on n content integer

      declaration rates content Rates equals
        Rates { -- base: 20% -- per_child: child_amount }

      declaration child_amount content money depends on n content integer
        equals $100 * decimal of n

      declaration children content integer depends on s content Status
        equals match s with pattern -- Single : 0 -- Couple content n : n

      declaration ratio content decimal equals 1 / 0

      declaration scope S:
        input status content Status
        output base content decimal
        output allowance content money

      scope S:
        definition base equals rates.base
        definition allowance equals rates.per_child of (children of status)

      declaration scope Broken:
        output r content decimal

      scope Broken:
        definition r equals ratio
    }

    #[test]
    fn functions_as_values_structures_and_enumerations() {
        let out = s(&SIn { status: Status::Couple(3.into()) }).unwrap();
        assert_eq!(out.base, "0.2".parse::<Decimal>().unwrap());
        assert_eq!(out.allowance, Money::from_units(300));
        assert_eq!(s(&SIn { status: Status::Single }).unwrap().allowance, Money::from_units(0));
        assert_eq!(children(Status::Couple(Integer::from(2))), Ok(2.into()));
    }

    #[test]
    fn errors_in_top_level_definitions_reach_the_scope() {
        assert!(matches!(broken(&BrokenIn {}), Err(Error::DivisionByZero { .. })));
        assert!(matches!(ratio(), Err(Error::DivisionByZero { .. })));
    }
}
