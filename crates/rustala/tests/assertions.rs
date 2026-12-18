//! Assertions beyond Catala's tests.

use rustala::runtime::Error;
use rustala::{rustala, Integer};

fn failed_line(err: Error) -> String {
    let line = match err {
        Error::AssertionFailed { line, .. } | Error::Impossible { line, .. } => line,
        other => panic!("expected a failed assertion, got {other:?}"),
    };
    include_str!("assertions.rs").lines().nth(line as usize - 1).unwrap().trim().to_string()
}

/// An internal variable read only by an assertion is computed, so it must
/// be defined; the assertion sees the caller's value of a `context` variable.
mod internal_read_by_assertion {
    use super::*;
    rustala! {
      declaration scope S:
        input x content integer
        context limit content integer
        internal doubled content integer

      scope S:
        definition limit equals 10
        definition doubled equals x * 2
        assertion doubled <= limit
    }

    #[test]
    fn holds_and_fails() {
        assert!(s(&SIn { x: 5.into(), limit: None }).is_ok());
        assert_eq!(failed_line(s(&SIn { x: 6.into(), limit: None }).unwrap_err()), "assertion doubled <= limit");
        assert!(s(&SIn { x: 6.into(), limit: Some(12.into()) }).is_ok());
    }
}

/// A sub-scope's failed assertion is the caller's error; the caller can
/// assert on the sub-scope's outputs.
mod subscope {
    use super::*;
    rustala! {
      declaration scope Inner:
        input n content integer
        output m content integer

      scope Inner:
        definition m equals n + 1
        assertion n >= 0

      declaration scope Outer:
        input n content integer
        inner scope Inner

      scope Outer:
        definition inner.n equals n
        assertion inner.m < 5
    }

    #[test]
    fn errors() {
        assert!(outer(&OuterIn { n: 3.into() }).is_ok());
        assert_eq!(failed_line(outer(&OuterIn { n: (-1).into() }).unwrap_err()), "assertion n >= 0");
        assert_eq!(failed_line(outer(&OuterIn { n: 4.into() }).unwrap_err()), "assertion inner.m < 5");
    }
}

/// An inline assertion in a function is checked at each call, with its message.
mod in_function {
    use super::*;
    rustala! {
      declaration positive content integer depends on x content integer equals
        #[error.message = "x must be positive"]
        assertion x > 0 in
        x

      declaration scope S:
        input x content integer
        output y content integer

      scope S:
        definition y equals positive of x + 1
    }

    #[test]
    fn calls() {
        assert_eq!(s(&SIn { x: 8.into() }).unwrap().y, Integer::from(9));
        let err = s(&SIn { x: 0.into() }).unwrap_err();
        assert!(matches!(err, Error::AssertionFailed { message: Some("x must be positive"), .. }));
        assert_eq!(err.to_string().split(" (").next().unwrap(), "assertion failed: x must be positive");
    }
}

/// `#[error.message = "..."]` on `impossible`.
mod impossible_message {
    use super::*;
    rustala! {
      declaration scope S:
        input x content integer
        output y content integer

      scope S:
        definition y equals
          if x > 0 then x
          else #[error.message = "x is positive by law"] impossible
    }

    #[test]
    fn message() {
        let err = s(&SIn { x: 0.into() }).unwrap_err();
        assert!(matches!(err, Error::Impossible { message: Some("x is positive by law"), .. }));
    }
}
