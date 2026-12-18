//! Catala's own tests of variable states, ported to Rustala.
//!
//! Source: https://github.com/CatalaLang/catala (Apache-2.0), commit
//! a7142e887b2e3d72ea75768249263248944abc54, folder `tests/variable_state`.
//! Each module names the file it ports; the programs Catala rejects are in
//! `compile_fail/catala_state_*.rs`.
//!
//! Assertions marked "Catala:" check the result recorded in that file's
//! `catala test-scope` output. Those marked "derived:" check what the
//! Catala test does not run, worked out by hand from Catala's rules.
//!
//! Kept apart from `catala_conformance.rs` so that work on other features
//! does not touch this file.

use rustala::rustala;

/// tests/variable_state/good/simple.catala_en
mod simple {
    use super::*;
    rustala! {
      declaration scope A:
        output foo content integer
          state bar
          state baz
          state fizz

      scope A:
        definition foo state bar equals 1

        definition foo state baz equals foo + 1

        definition foo state fizz equals foo + 1
    }

    #[test]
    fn catala() {
        // Catala: foo = 3
        assert_eq!(a(&AIn {}).unwrap().foo, 3.into());
    }
}

/// tests/variable_state/good/exceptions_on_state.catala_en
mod exceptions_on_state {
    use super::*;
    rustala! {
      declaration scope A:
        output foo content integer
          state bar
          state baz

      scope A:
        label base definition foo state bar equals 0

        exception base definition foo state bar under condition true consequence equals 1

        definition foo state baz equals foo + 1
    }

    #[test]
    fn catala() {
        // Catala: foo = 2
        assert_eq!(a(&AIn {}).unwrap().foo, 2.into());
    }
}

/// tests/variable_state/good/state_access.catala_en
mod state_access {
    use super::*;
    rustala! {
      declaration scope A:
        output foo content integer
          state s1
          state s2
          state s3
          state s4

        output bar content integer

      scope A:
        definition foo state s1 equals 1

        definition foo state s2 equals foo + 1

        definition foo state s3 equals foo + 1

        definition foo state s4 equals bar + 1

        definition bar equals foo state s3 + foo state s2
    }

    #[test]
    fn catala() {
        // Catala: foo = 6, bar = 5
        let out = a(&AIn {}).unwrap();
        assert_eq!((out.foo, out.bar), (6.into(), 5.into()));
    }
}

/// tests/variable_state/good/state_ignores_previous.catala_en. Catala warns
/// that `foo@s2` never uses `foo@s1`; Rustala says nothing.
mod state_ignores_previous {
    use super::*;
    rustala! {
      declaration scope A:
        output foo content integer
          state s1
          state s2
        output x content integer

      scope A:
        definition foo state s1 equals 1
        definition foo state s2 equals 2
        definition x equals foo state s1
    }

    #[test]
    fn catala() {
        // Catala: foo = 2, x = 1
        let out = a(&AIn {}).unwrap();
        assert_eq!((out.foo, out.x), (2.into(), 1.into()));
    }
}

/// tests/variable_state/good/subscope.catala_en: a caller sets the first
/// state of a `context` variable and reads the last.
mod subscope {
    use super::*;
    rustala! {
      declaration scope A:
        context output foo content integer
          state bar
          state baz
          state fizz

      declaration scope B:
        output foofoo content integer
          state bar
          state baz
        b scope A
        output foofoofoo content integer

      scope A:
        definition foo state bar equals 1

        definition foo state baz equals foo + 1

        definition foo state fizz equals foo + 1

      scope B:
        definition foofoo state bar equals 3
        definition foofoo state baz equals foofoo + 1
        definition b.foo equals foofoo
        definition foofoofoo equals b.foo
    }

    #[test]
    fn catala() {
        // Catala: foofoo = 4, foofoofoo = 6
        let out = b(&BIn {}).unwrap();
        assert_eq!((out.foofoo, out.foofoofoo), (4.into(), 6.into()));
    }

    #[test]
    fn derived() {
        // derived: A alone computes 1 + 1 + 1; a caller's value replaces only
        // the first state.
        assert_eq!(a(&AIn { foo: None }).unwrap().foo, 3.into());
        assert_eq!(a(&AIn { foo: Some(10.into()) }).unwrap().foo, 12.into());
    }
}
