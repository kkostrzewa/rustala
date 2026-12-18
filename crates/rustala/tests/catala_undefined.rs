//! Variables that are declared but never defined. Catala warns at compile
//! time ("the variable is declared but never defined") and, when a scope
//! computes such a variable, fails at run time ("no applicable rule to
//! define this variable"). Rustala does the same, without the warning: the
//! scope returns `Error::NoDefinitionApplies`, and the program's other
//! scopes run.
//!
//! Source: https://github.com/CatalaLang/catala (Apache-2.0), commit
//! a7142e887b2e3d72ea75768249263248944abc54.

use rustala::runtime::Error;
use rustala::{rustala, Integer};

fn no_definition(err: Error) -> &'static str {
    match err {
        Error::NoDefinitionApplies { variable } => variable,
        other => panic!("expected no applicable definition, got {other:?}"),
    }
}

/// tests/default/bad/empty.catala_en. Catala: error, no applicable rule to
/// define `y`.
mod default_empty {
    use super::*;
    rustala! {
      declaration scope A:
        output x content integer
        output y content boolean

      scope A:
        definition x equals 1
    }

    #[test]
    fn catala() {
        assert_eq!(no_definition(a(&AIn {}).unwrap_err()), "y");
    }
}

/// tests/scope/bad/nothing.catala_en. Catala typechecks it (with a warning);
/// its compiled code is `fatal NoValue`.
mod scope_nothing {
    use super::*;
    rustala! {
      declaration scope Foo2:
        output bar content integer
    }

    #[test]
    fn catala() {
        assert_eq!(no_definition(foo2(&Foo2In {}).unwrap_err()), "bar");
    }
}

/// tests/typing/good/common.catala_en: Catala typechecks it, with warnings
/// for `z` and `a`.
mod typing_common {
    use super::*;
    rustala! {
      declaration enumeration Enum:
        -- Int content integer
        -- Dec content decimal
        -- Dat content date

      declaration structure Structure:
        data i content integer
        data e content Enum

      declaration scope S:
        input x content integer
        input output y content Enum
        output z content list of Structure
        output a content decimal
    }

    #[test]
    fn derived() {
        // derived: `z` comes first in the declaration, so it is the error.
        let err = s(&SIn { x: Integer::from(1), y: Enum::Int(Integer::from(2)) }).unwrap_err();
        assert_eq!(no_definition(err), "z");
        let _ = (Enum::Dec(rustala::Decimal::percent(0)), Enum::Dat(rustala::Date::new(2000, 1, 1).unwrap()));
    }
}

/// tests/attributes/good/simple.catala_en, without its attributes (which
/// sit inside types, where `rustala!` does not accept them): a scope with
/// undefined outputs does not stop the program's other scopes from running.
mod attributes_simple {
    use super::*;
    rustala! {
      declaration scope S:
        context output bla content integer
        output x content money
        output o content money
        output o2 content (money, integer)

      declaration scope S2:
        output x content integer

      scope S2:
        definition x equals 3
    }

    #[test]
    fn derived() {
        assert_eq!(s2(&S2In {}).unwrap().x, Integer::from(3));
        // The caller can supply the context variable; the other outputs still have no definition.
        assert_eq!(no_definition(s(&SIn { bla: Some(Integer::from(1)) }).unwrap_err()), "x");
        assert_eq!(no_definition(s(&SIn { bla: None }).unwrap_err()), "bla");
    }
}

/// An internal variable that something reads, with no definition: an error
/// only when the scope computes it, which it always does.
mod internal_read {
    use super::*;
    rustala! {
      declaration scope R:
        internal i content integer
        output o content integer

      scope R:
        definition o equals i + 1
    }

    #[test]
    fn derived() {
        assert_eq!(no_definition(r(&RIn {}).unwrap_err()), "i");
    }
}

/// A function that is never defined: the scope runs, and calling the
/// function is the error, since a function's definitions are evaluated per
/// call.
mod function_undefined {
    use super::*;
    rustala! {
      declaration scope F:
        output f content integer depends on n content integer
        output g content integer

      scope F:
        definition g equals 4
    }

    #[test]
    fn derived() {
        let out = f(&FIn {}).unwrap();
        assert_eq!(out.g, Integer::from(4));
        assert_eq!(no_definition(out.f.call(Integer::from(1)).unwrap_err()), "f");
    }
}
