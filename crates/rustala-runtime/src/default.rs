//! Default logic: Catala's rule for combining definitions and their exceptions.
//!
//! A variable is defined by a tree of [`Group`]s. A group holds the definitions
//! that share one label (or the unlabelled base definitions) and the groups of
//! definitions declared as exceptions to it. Evaluating a group:
//!
//! 1. Evaluate every exception group. If more than one produces a value, that is
//!    a conflict. If exactly one does, its value wins.
//! 2. Otherwise, check the group's own definitions. If more than one condition
//!    holds, that is a conflict. If exactly one holds, its consequence is the value.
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
        }
    }
}

impl std::error::Error for Error {}

pub type Thunk<'a, T> = Box<dyn Fn() -> Result<T, Error> + 'a>;

/// One `definition ... under condition ... consequence equals ...`.
pub struct Definition<'a, T> {
    pub info: SourceInfo,
    pub condition: Thunk<'a, bool>,
    pub consequence: Thunk<'a, T>,
}

impl<'a, T> Definition<'a, T> {
    pub fn new(
        info: SourceInfo,
        condition: impl Fn() -> Result<bool, Error> + 'a,
        consequence: impl Fn() -> Result<T, Error> + 'a,
    ) -> Self {
        Definition {
            info,
            condition: Box::new(condition),
            consequence: Box::new(consequence),
        }
    }

    /// A definition with no `under condition`.
    pub fn always(info: SourceInfo, consequence: impl Fn() -> Result<T, Error> + 'a) -> Self {
        Self::new(info, || Ok(true), consequence)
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
            [only] => Ok(Some(((only.consequence)()?, only.info))),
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
        let root = Group::new(vec![Definition::always(info("base"), || Ok(1))])
            .with_exceptions(vec![Group::new(vec![Definition::always(info("ex"), || Ok(2))])]);
        assert_eq!(resolve("x", &root), Ok(2));
    }

    #[test]
    fn inapplicable_exception_falls_back_to_base() {
        let root = Group::new(vec![Definition::always(info("base"), || Ok(1))]).with_exceptions(
            vec![Group::new(vec![Definition::new(info("ex"), || Ok(false), || Ok(2))])],
        );
        assert_eq!(resolve("x", &root), Ok(1));
    }

    #[test]
    fn two_applicable_definitions_conflict() {
        let root = Group::new(vec![
            Definition::always(info("a"), || Ok(1)),
            Definition::always(info("b"), || Ok(2)),
        ]);
        match resolve("x", &root) {
            Err(Error::Conflict { applicable, .. }) => assert_eq!(applicable.len(), 2),
            other => panic!("expected a conflict, got {other:?}"),
        }
    }

    #[test]
    fn two_applicable_exceptions_conflict() {
        let root = Group::new(vec![Definition::always(info("base"), || Ok(0))]).with_exceptions(vec![
            Group::new(vec![Definition::always(info("e1"), || Ok(1))]),
            Group::new(vec![Definition::always(info("e2"), || Ok(2))]),
        ]);
        assert!(matches!(resolve("x", &root), Err(Error::Conflict { .. })));
    }

    #[test]
    fn nothing_applies() {
        let root: Group<i32> = Group::new(vec![Definition::new(info("a"), || Ok(false), || Ok(1))]);
        assert_eq!(resolve("x", &root), Err(Error::NoDefinitionApplies { variable: "x" }));
    }
}
