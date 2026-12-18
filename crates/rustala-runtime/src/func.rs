//! Catala functions: scope variables and structure fields declared with
//! `depends on`.
//!
//! A function takes one argument; a function of several parameters takes them
//! as a tuple. Calling it can fail like any other computation (a conflict, no
//! applicable definition, division by zero), so it returns a `Result`.

use std::fmt;
use std::sync::Arc;

use crate::default::Error;

/// A function value from `content R depends on x content A`.
pub struct Func<A, R>(Arc<dyn Fn(A) -> Result<R, Error> + Send + Sync>);

impl<A, R> Func<A, R> {
    pub fn new(f: impl Fn(A) -> Result<R, Error> + Send + Sync + 'static) -> Self {
        Func(Arc::new(f))
    }

    pub fn call(&self, argument: A) -> Result<R, Error> {
        (self.0)(argument)
    }
}

impl<A: 'static, R: 'static> Func<A, R> {
    /// The same function, for a `context` parameter of a scope: `Some` means
    /// the caller's definition applies for that argument.
    pub fn always_applies(self) -> Func<A, Option<R>> {
        Func::new(move |argument| self.call(argument).map(Some))
    }
}

impl<A, R> Clone for Func<A, R> {
    fn clone(&self) -> Self {
        Func(self.0.clone())
    }
}

impl<A, R> fmt::Debug for Func<A, R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<function>")
    }
}

/// Two functions are equal only when they are the same value. Catala rejects
/// comparing functions; this exists so that structures and scope results
/// holding functions can still derive `PartialEq`.
impl<A, R> PartialEq for Func<A, R> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(Arc::as_ptr(&self.0) as *const (), Arc::as_ptr(&other.0) as *const ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn call_and_lift() {
        let double = Func::new(|x: i32| Ok(x * 2));
        assert_eq!(double.call(4), Ok(8));
        assert_eq!(double.clone().always_applies().call(4), Ok(Some(8)));
        assert_eq!(double, double.clone());
        assert_ne!(double, Func::new(|x: i32| Ok(x * 2)));
        assert_eq!(format!("{double:?}"), "<function>");
    }
}
