//! Default logic: Catala's rule for combining definitions and their exceptions.
//!
//! A variable is defined by a tree of [`Group`]s. A group holds the definitions
//! that share one label (or the unlabelled base definitions) and the groups of
//! definitions declared as exceptions to it. Evaluating a group:
//!
//! 1. Evaluate every exception group. If more than one produces a value, that is
//!    a conflict. If exactly one does, its value wins.
//! 2. Otherwise, check the group's own definitions. If exactly one condition
//!    holds, or several hold but their consequences are the same expression,
//!    that consequence is the value. If definitions with different
//!    consequences hold, that is a conflict. (Catala merges definitions whose
//!    consequences are the same expression; see its test
//!    `tests/exception/good/two_exceptions_same_outcome.catala_en`.)
//! 3. Otherwise the group is empty, and its parent falls back to its own definitions.

use std::fmt;

/// Where a definition came from: its label, the law text above it and its
/// place in the source. Errors report this so that a reader sees articles, not
/// Rust line numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceInfo {
    pub label: Option<&'static str>,
    pub law: &'static str,
    pub file: &'static str,
    pub line: u32,
}

impl fmt::Display for SourceInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let heading = self
            .law
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .unwrap_or("(no law text)");
        match self.label {
            Some(label) => write!(f, "{heading} [label {label}] ({}:{})", self.file, self.line),
            None => write!(f, "{heading} ({}:{})", self.file, self.line),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// Two or more definitions at the same level applied at once.
    Conflict {
        variable: &'static str,
        applicable: Vec<SourceInfo>,
    },
    /// No definition of the variable applied.
    NoDefinitionApplies { variable: &'static str },
    /// Evaluation reached `impossible`, for example a `match` case the law
    /// says cannot happen. The message is that of an
    /// `#[error.message = "..."]` attribute on `impossible`.
    Impossible { message: Option<&'static str>, file: &'static str, line: u32 },
    /// An `assertion` did not hold. The message is that of an
    /// `#[error.message = "..."]` attribute on the assertion.
    AssertionFailed { message: Option<&'static str>, file: &'static str, line: u32 },
    /// A division's divisor evaluated to zero.
    DivisionByZero { file: &'static str, line: u32 },
    /// `date + duration` landed on a day its month does not have, and the
    /// scope sets no rounding mode (`date round up` or `date round down`).
    AmbiguousDateComputation { file: &'static str, line: u32 },
    /// Durations in different units (days against months or years) were
    /// compared.
    UncomparableDurations { file: &'static str, line: u32 },
    /// A comparison reached a function, inside a structure or an
    /// enumeration: Catala has no `=` or `<` on functions.
    UncomparableValues { file: &'static str, line: u32 },
    /// A duration with months or years was divided.
    DurationsNotInDays { file: &'static str, line: u32 },
    /// `Date.of_year_month_day` was given a day that does not exist.
    InvalidDate { year: crate::Integer, month: crate::Integer, day: crate::Integer, file: &'static str, line: u32 },
    /// A date or duration is too large for the integers it is stored in.
    Overflow { file: &'static str, line: u32 },
    /// `maximum`, `minimum` or `content of ... is maximum` of an empty list,
    /// with no `or if list empty`.
    ListEmpty { file: &'static str, line: u32 },
    /// Lists taken side by side (`(x, y) among (l1, l2)`) have different lengths.
    NotSameLength { file: &'static str, line: u32 },
    /// A `#[json = "..."] T` literal is not a valid value of type `T`.
    InvalidJson { message: String, file: &'static str, line: u32 },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Conflict { variable, applicable } => {
                writeln!(f, "conflict: these definitions of `{variable}` all apply:")?;
                for info in applicable {
                    writeln!(f, "  - {info}")?;
                }
                Ok(())
            }
            Error::NoDefinitionApplies { variable } => {
                write!(f, "no definition of `{variable}` applies")
            }
            Error::Impossible { message: None, file, line } => write!(f, "\"impossible\" computation reached ({file}:{line})"),
            Error::Impossible { message: Some(message), file, line } => {
                write!(f, "\"impossible\" computation reached: {message} ({file}:{line})")
            }
            Error::AssertionFailed { message: None, file, line } => write!(f, "assertion failed ({file}:{line})"),
            Error::AssertionFailed { message: Some(message), file, line } => {
                write!(f, "assertion failed: {message} ({file}:{line})")
            }
            Error::DivisionByZero { file, line } => write!(f, "division by zero ({file}:{line})"),
            Error::AmbiguousDateComputation { file, line } => {
                write!(f, "ambiguous date computation with no rounding mode specified ({file}:{line})")
            }
            Error::UncomparableDurations { file, line } => write!(
                f,
                "ambiguous comparison between durations in different units (e.g. months vs. days) ({file}:{line})"
            ),
            Error::UncomparableValues { file, line } => {
                write!(f, "attempting to compare values with uncomparable types ({file}:{line})")
            }
            Error::DurationsNotInDays { file, line } => write!(f, "dividing durations that are not in days ({file}:{line})"),
            Error::InvalidDate { year, month, day, file, line } => {
                write!(f, "|{year:04}-{month:02}-{day:02}| is not a valid date ({file}:{line})")
            }
            Error::Overflow { file, line } => write!(f, "date or duration out of range ({file}:{line})"),
            Error::ListEmpty { file, line } => write!(f, "the list was empty ({file}:{line})"),
            Error::InvalidJson { message, file, line } => write!(f, "invalid JSON literal: {message} ({file}:{line})"),
            Error::NotSameLength { file, line } => {
                write!(f, "traversing multiple lists of different lengths ({file}:{line})")
            }
        }
    }
}

impl std::error::Error for Error {}

pub type Thunk<'a, T> = Box<dyn Fn() -> Result<T, Error> + 'a>;

/// One `definition ... under condition ... consequence equals ...`.
pub struct Definition<'a, T> {
    pub info: SourceInfo,
    /// The consequence's source expression. Definitions in a group with the
    /// same key never conflict with each other.
    pub key: &'static str,
    pub condition: Thunk<'a, bool>,
    pub consequence: Thunk<'a, T>,
}

impl<'a, T> Definition<'a, T> {
    pub fn new(
        info: SourceInfo,
        key: &'static str,
        condition: impl Fn() -> Result<bool, Error> + 'a,
        consequence: impl Fn() -> Result<T, Error> + 'a,
    ) -> Self {
        Definition {
            info,
            key,
            condition: Box::new(condition),
            consequence: Box::new(consequence),
        }
    }

    /// A definition with no `under condition`.
    pub fn always(info: SourceInfo, key: &'static str, consequence: impl Fn() -> Result<T, Error> + 'a) -> Self {
        Self::new(info, key, || Ok(true), consequence)
    }
}

/// Definitions sharing a label, plus the groups that are exceptions to them.
pub struct Group<'a, T> {
    pub definitions: Vec<Definition<'a, T>>,
    pub exceptions: Vec<Group<'a, T>>,
}

impl<'a, T> Group<'a, T> {
    pub fn new(definitions: Vec<Definition<'a, T>>) -> Self {
        Group {
            definitions,
            exceptions: Vec::new(),
        }
    }

    pub fn with_exceptions(mut self, exceptions: Vec<Group<'a, T>>) -> Self {
        self.exceptions = exceptions;
        self
    }

    /// The value of this group and the definition that produced it, if any applies.
    pub fn evaluate(&self, variable: &'static str) -> Result<Option<(T, SourceInfo)>, Error> {
        let mut from_exceptions = Vec::new();
        for group in &self.exceptions {
            if let Some(applied) = group.evaluate(variable)? {
                from_exceptions.push(applied);
            }
        }
        if from_exceptions.len() > 1 {
            return Err(Error::Conflict {
                variable,
                applicable: from_exceptions.into_iter().map(|(_, info)| info).collect(),
            });
        }
        if let Some(applied) = from_exceptions.pop() {
            return Ok(Some(applied));
        }

        let mut applicable = Vec::new();
        for definition in &self.definitions {
            if (definition.condition)()? {
                applicable.push(definition);
            }
        }
        match applicable.as_slice() {
            [] => Ok(None),
            [first, rest @ ..] if rest.iter().all(|d| d.key == first.key) => {
                Ok(Some(((first.consequence)()?, first.info)))
            }
            several => Err(Error::Conflict {
                variable,
                applicable: several.iter().map(|d| d.info).collect(),
            }),
        }
    }
}

/// Evaluate a variable's definition tree; it is an error if nothing applies.
pub fn resolve<T>(variable: &'static str, root: &Group<'_, T>) -> Result<T, Error> {
    match root.evaluate(variable)? {
        Some((value, _)) => Ok(value),
        None => Err(Error::NoDefinitionApplies { variable }),
    }
}

/// Evaluate a variable's definition tree; `None` if nothing applies. Used for
/// a sub-scope's `context` variable, where the sub-scope's own definitions
/// apply unless one of the caller's does.
pub fn resolve_optional<T>(variable: &'static str, root: &Group<'_, T>) -> Result<Option<T>, Error> {
    Ok(root.evaluate(variable)?.map(|(value, _)| value))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(label: &'static str) -> SourceInfo {
        SourceInfo {
            label: Some(label),
            law: label,
            file: "test",
            line: 0,
        }
    }

    #[test]
    fn exception_overrides_base() {
        let root = Group::new(vec![Definition::always(info("base"), "1", || Ok(1))])
            .with_exceptions(vec![Group::new(vec![Definition::always(info("ex"), "2", || Ok(2))])]);
        assert_eq!(resolve("x", &root), Ok(2));
    }

    #[test]
    fn inapplicable_exception_falls_back_to_base() {
        let root = Group::new(vec![Definition::always(info("base"), "1", || Ok(1))]).with_exceptions(
            vec![Group::new(vec![Definition::new(info("ex"), "2", || Ok(false), || Ok(2))])],
        );
        assert_eq!(resolve("x", &root), Ok(1));
    }

    #[test]
    fn two_applicable_definitions_conflict() {
        let root = Group::new(vec![
            Definition::always(info("a"), "1", || Ok(1)),
            Definition::always(info("b"), "2", || Ok(2)),
        ]);
        match resolve("x", &root) {
            Err(Error::Conflict { applicable, .. }) => assert_eq!(applicable.len(), 2),
            other => panic!("expected a conflict, got {other:?}"),
        }
    }

    #[test]
    fn two_applicable_exceptions_conflict() {
        let root = Group::new(vec![Definition::always(info("base"), "0", || Ok(0))]).with_exceptions(vec![
            Group::new(vec![Definition::always(info("e1"), "1", || Ok(1))]),
            Group::new(vec![Definition::always(info("e2"), "2", || Ok(2))]),
        ]);
        assert!(matches!(resolve("x", &root), Err(Error::Conflict { .. })));
    }

    #[test]
    fn same_consequence_does_not_conflict() {
        let root = Group::new(vec![
            Definition::always(info("a"), "0", || Ok(0)),
            Definition::always(info("b"), "0", || Ok(0)),
        ]);
        assert_eq!(resolve("x", &root), Ok(0));
    }

    #[test]
    fn nothing_applies() {
        let root: Group<i32> = Group::new(vec![Definition::new(info("a"), "1", || Ok(false), || Ok(1))]);
        assert_eq!(resolve("x", &root), Err(Error::NoDefinitionApplies { variable: "x" }));
    }
}
