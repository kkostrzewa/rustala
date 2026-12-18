//! Syntax tree for the Catala subset that `rustala!` understands.

use proc_macro2::Span;
use syn::Ident;

pub struct Program {
    pub items: Vec<Item>,
}

pub enum Item {
    Structure(StructDecl),
    ScopeDecl(ScopeDecl),
    ScopeBlock(ScopeBlock),
}

/// `declaration structure Name: data field content type ...`
pub struct StructDecl {
    pub docs: Vec<String>,
    pub name: Ident,
    pub fields: Vec<(Ident, Type)>,
}

#[derive(Clone)]
pub enum Type {
    Integer,
    Decimal,
    Money,
    Boolean,
    Named(Ident),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VarKind {
    Input,
    Internal,
    Output,
}

#[derive(Clone)]
pub struct ScopeVar {
    pub kind: VarKind,
    /// `context`: the caller may supply the value, overriding the scope's definitions.
    pub context: bool,
    /// Declared as `condition`: a boolean that is false unless a rule says otherwise.
    pub condition: bool,
    pub name: Ident,
    pub ty: Type,
}

/// `declaration scope Name: input x content t ...`
pub struct ScopeDecl {
    pub docs: Vec<String>,
    pub name: Ident,
    pub vars: Vec<ScopeVar>,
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
}

impl Expr {
    /// Names of the scope variables this expression reads.
    pub fn variables<'a>(&'a self, out: &mut Vec<&'a Ident>) {
        match self {
            Expr::Integer(..) | Expr::Decimal(..) | Expr::Percent(..) | Expr::Money(..) | Expr::Bool(..) => {}
            Expr::Var(name) => out.push(name),
            Expr::Field(base, _) | Expr::Neg(base, _) | Expr::Not(base, _) => base.variables(out),
            Expr::Binary(_, a, b, _) => {
                a.variables(out);
                b.variables(out);
            }
            Expr::If(c, a, b) => {
                c.variables(out);
                a.variables(out);
                b.variables(out);
            }
        }
    }
}
