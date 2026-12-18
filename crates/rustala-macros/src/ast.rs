//! Syntax tree for the Catala subset that `rustala!` understands.

use proc_macro2::Span;
use syn::Ident;

pub struct Program {
    pub items: Vec<Item>,
}

pub enum Item {
    Structure(StructDecl),
    Enumeration(EnumDecl),
    ScopeDecl(ScopeDecl),
    ScopeBlock(ScopeBlock),
}

/// `declaration structure Name: data field content type ...`
pub struct StructDecl {
    pub docs: Vec<String>,
    pub name: Ident,
    pub fields: Vec<(Ident, Type)>,
}

/// `declaration enumeration Name: -- Case [content type] ...`
pub struct EnumDecl {
    pub docs: Vec<String>,
    pub name: Ident,
    pub cases: Vec<(Ident, Option<Type>)>,
}

#[derive(Clone)]
pub enum Type {
    Integer,
    Decimal,
    Money,
    Boolean,
    Named(Ident),
    Tuple(Vec<Type>),
}

impl PartialEq for Type {
    fn eq(&self, other: &Type) -> bool {
        match (self, other) {
            (Type::Integer, Type::Integer)
            | (Type::Decimal, Type::Decimal)
            | (Type::Money, Type::Money)
            | (Type::Boolean, Type::Boolean) => true,
            (Type::Named(a), Type::Named(b)) => a == b,
            (Type::Tuple(a), Type::Tuple(b)) => a == b,
            _ => false,
        }
    }
}

impl std::fmt::Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Type::Integer => write!(f, "integer"),
            Type::Decimal => write!(f, "decimal"),
            Type::Money => write!(f, "money"),
            Type::Boolean => write!(f, "boolean"),
            Type::Named(name) => write!(f, "{name}"),
            Type::Tuple(types) if types.is_empty() => write!(f, "unit"),
            Type::Tuple(types) => {
                let types: Vec<String> = types.iter().map(|t| t.to_string()).collect();
                write!(f, "({})", types.join(", "))
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VarKind {
    Input,
    Internal,
    Output,
}

impl ScopeVar {
    /// Part of the scope's result, so callers can read it.
    pub fn is_output(&self) -> bool {
        self.kind == VarKind::Output || self.input_output
    }

    /// Something a caller may supply: an input or a `context` variable.
    pub fn is_settable(&self) -> bool {
        self.kind == VarKind::Input || self.context
    }

    /// An input the caller must supply. An input `condition` is false when
    /// not supplied, as in Catala.
    pub fn is_required(&self) -> bool {
        self.kind == VarKind::Input && !self.condition
    }
}

#[derive(Clone)]
pub struct ScopeVar {
    pub kind: VarKind,
    /// `context`: the caller may supply the value, overriding the scope's definitions.
    pub context: bool,
    /// Declared as `condition`: a boolean that is false unless a rule says otherwise.
    pub condition: bool,
    /// `input output`: an input that is also part of the scope's result.
    pub input_output: bool,
    pub name: Ident,
    pub ty: Type,
}

/// `declaration scope Name: input x content t ...`
pub struct ScopeDecl {
    pub docs: Vec<String>,
    pub name: Ident,
    pub vars: Vec<ScopeVar>,
    pub subscopes: Vec<SubScope>,
}

/// `name scope Callee` in a scope declaration, or `output name scope Callee`:
/// the scope calls `Callee` once, with inputs given by `definition name.x ...`.
pub struct SubScope {
    pub name: Ident,
    pub scope: Ident,
    pub output: bool,
}

/// `scope Name: definition ...`, with the law text written above it.
pub struct ScopeBlock {
    pub docs: Vec<String>,
    pub name: Ident,
    pub definitions: Vec<Def>,
}

/// `[label l] [exception [l]] definition x [under condition c consequence] equals e`,
/// or the same with `rule x ... [not] fulfilled`.
pub struct Def {
    pub label: Option<Ident>,
    pub exception: Option<Exception>,
    /// `definition sub.x ...`: an input of the sub-scope `sub`.
    pub subscope: Option<Ident>,
    pub variable: Ident,
    pub condition: Option<Expr>,
    pub consequence: Expr,
    /// Span of the first keyword, used for the source line.
    pub span: Span,
}

/// `exception l`, or `exception` alone: an exception to the variable's only
/// unlabelled definition.
pub struct Exception {
    pub label: Option<Ident>,
    pub span: Span,
}

#[derive(Clone, Copy)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

pub enum Expr {
    Integer(String, Span),
    Decimal(String, Span),
    Percent(String, Span),
    /// The amount in cents, as decimal digits.
    Money(String, Span),
    Bool(bool, Span),
    Var(Ident),
    Field(Box<Expr>, Ident),
    Neg(Box<Expr>, Span),
    Not(Box<Expr>, Span),
    /// The span is the operator's.
    Binary(BinOp, Box<Expr>, Box<Expr>, Span),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    /// `(a, b)`.
    Tuple(Vec<Expr>, Span),
    /// `t.1`: the index as written, counting from 1.
    TupleIndex(Box<Expr>, usize, Span),
    /// `Case`, `Enum.Case`, `Case content e`.
    Constructor(Constructor, Option<Box<Expr>>),
    /// `match e with pattern -- ... : e ...`. The span is `match`'s.
    Match(Box<Expr>, Vec<Arm>, Span),
    /// `e with pattern p [and condition]`. The condition is kept only when
    /// the pattern binds variables, since only then can it read them.
    TestPattern(Box<Expr>, Vec<Pattern>, Option<Box<Expr>>, Span),
    /// `impossible`: evaluating it is an error.
    Impossible(Span),
    /// `let x equals e in body`.
    Let(Ident, Box<Expr>, Box<Expr>),
    /// `Name { -- field: e ... }`: a structure, or the result of a scope.
    StructLit(Ident, Vec<(Ident, Expr)>),
    /// `output of Scope [with { -- x: e ... }]`. The span covers `output of Scope`.
    ScopeCall(Ident, Vec<(Ident, Expr)>, Span),
}

/// A constructor as written: `Case` or `Enum.Case`.
#[derive(Clone)]
pub struct Constructor {
    pub enumeration: Option<Ident>,
    pub case: Ident,
}

/// One alternative of a pattern: `Case`, `Case content x`, `Case content (x, y)`.
pub struct Pattern {
    pub constructor: Constructor,
    pub binding: Binding,
}

pub enum Binding {
    None,
    One(Ident),
    Tuple(Vec<Ident>, Span),
}

impl Binding {
    pub fn names(&self) -> Vec<&Ident> {
        match self {
            Binding::None => Vec::new(),
            Binding::One(name) => vec![name],
            Binding::Tuple(names, _) => names.iter().collect(),
        }
    }
}

/// `-- p1 or p2 : e`, or `-- anything : e`.
pub struct Arm {
    /// Empty for `anything`.
    pub patterns: Vec<Pattern>,
    pub body: Expr,
    /// Span of the arm's `--`.
    pub span: Span,
}

impl Expr {
    /// Names of the scopes this expression calls with `output of`.
    pub fn scope_calls<'a>(&'a self, out: &mut Vec<(&'a Ident, Span)>) {
        if let Expr::ScopeCall(scope, _, span) = self {
            out.push((scope, *span));
        }
        for child in self.children() {
            child.scope_calls(out);
        }
    }

    fn children(&self) -> Vec<&Expr> {
        match self {
            Expr::Integer(..)
            | Expr::Decimal(..)
            | Expr::Percent(..)
            | Expr::Money(..)
            | Expr::Bool(..)
            | Expr::Impossible(..)
            | Expr::Var(_) => vec![],
            Expr::Field(b, _) | Expr::Neg(b, _) | Expr::Not(b, _) | Expr::TupleIndex(b, ..) => vec![b],
            Expr::Binary(_, a, b, _) | Expr::Let(_, a, b) => vec![a, b],
            Expr::If(c, a, b) => vec![c, a, b],
            Expr::Tuple(items, _) => items.iter().collect(),
            Expr::StructLit(_, fields) | Expr::ScopeCall(_, fields, _) => fields.iter().map(|(_, e)| e).collect(),
            Expr::Constructor(_, content) => content.iter().map(|b| b.as_ref()).collect(),
            Expr::Match(s, arms, _) => std::iter::once(s.as_ref()).chain(arms.iter().map(|a| &a.body)).collect(),
            Expr::TestPattern(s, _, c, _) => std::iter::once(s.as_ref()).chain(c.iter().map(|b| b.as_ref())).collect(),
        }
    }

    /// Names of the scope variables this expression reads.
    pub fn variables<'a>(&'a self, out: &mut Vec<&'a Ident>) {
        self.free_variables(&mut Vec::new(), out)
    }

    fn free_variables<'a>(&'a self, bound: &mut Vec<&'a Ident>, out: &mut Vec<&'a Ident>) {
        match self {
            Expr::Integer(..)
            | Expr::Decimal(..)
            | Expr::Percent(..)
            | Expr::Money(..)
            | Expr::Bool(..)
            | Expr::Impossible(..) => {}
            Expr::Var(name) => {
                if !bound.contains(&name) {
                    out.push(name)
                }
            }
            Expr::Field(base, _) | Expr::Neg(base, _) | Expr::Not(base, _) | Expr::TupleIndex(base, ..) => {
                base.free_variables(bound, out)
            }
            Expr::Binary(_, a, b, _) => {
                a.free_variables(bound, out);
                b.free_variables(bound, out);
            }
            Expr::If(c, a, b) => {
                c.free_variables(bound, out);
                a.free_variables(bound, out);
                b.free_variables(bound, out);
            }
            Expr::Tuple(items, _) => items.iter().for_each(|e| e.free_variables(bound, out)),
            Expr::StructLit(_, fields) | Expr::ScopeCall(_, fields, _) => {
                fields.iter().for_each(|(_, e)| e.free_variables(bound, out))
            }
            Expr::Let(name, value, body) => {
                value.free_variables(bound, out);
                bound.push(name);
                body.free_variables(bound, out);
                bound.pop();
            }
            Expr::Constructor(_, content) => {
                if let Some(content) = content {
                    content.free_variables(bound, out)
                }
            }
            Expr::Match(scrutinee, arms, _) => {
                scrutinee.free_variables(bound, out);
                for arm in arms {
                    let n = bound.len();
                    if let Some(p) = arm.patterns.first() {
                        bound.extend(p.binding.names());
                    }
                    arm.body.free_variables(bound, out);
                    bound.truncate(n);
                }
            }
            Expr::TestPattern(scrutinee, patterns, condition, _) => {
                scrutinee.free_variables(bound, out);
                if let Some(condition) = condition {
                    let n = bound.len();
                    if let Some(p) = patterns.first() {
                        bound.extend(p.binding.names());
                    }
                    condition.free_variables(bound, out);
                    bound.truncate(n);
                }
            }
        }
    }
}
