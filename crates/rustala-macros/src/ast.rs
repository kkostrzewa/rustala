//! Syntax tree for the Catala subset that `rustala!` understands.

use proc_macro2::Span;
use syn::Ident;

pub struct Program {
    pub items: Vec<Item>,
    /// `> Module Name`: the program is a module that others can use.
    pub module: Option<Ident>,
    /// `> Module Name external`: the module only declares; its top-level
    /// definitions are Rust functions written by hand next to the block.
    pub external: bool,
    /// `> Using Name [as Alias]`: the real module name and the alias.
    pub usings: Vec<(Ident, Ident)>,
    /// Declarations of the modules this one uses, directly or not, with
    /// their names mangled (see `modules.rs`).
    pub imports: Vec<Import>,
    /// The `@interface` blocks received, as tokens, to pass on to users of
    /// this module.
    pub interfaces: proc_macro2::TokenStream,
    /// A module named by `> Using` whose declarations have not been loaded
    /// yet: the macro asks that module for them and runs again.
    pub missing: Option<Ident>,
    /// Names declared in `metadata { ... }`: what a module exports.
    pub public: Vec<String>,
}

/// The declarations of a module that another uses.
pub struct Import {
    pub module: Ident,
    pub items: Vec<Item>,
    /// Names the module declares but does not export, unmangled.
    pub private: Vec<String>,
}

pub enum Item {
    Structure(StructDecl),
    Enumeration(EnumDecl),
    ScopeDecl(ScopeDecl),
    ScopeBlock(ScopeBlock),
    TopDef(TopDef),
}

/// `declaration x content T equals e`, or a function
/// `declaration f content R depends on x content A equals e`: a value or
/// function that every scope, and every other top-level definition, can use.
pub struct TopDef {
    pub docs: Vec<String>,
    pub name: Ident,
    /// The generated function's name: `name`, or `name_` when a scope's
    /// function already has that name.
    pub rust_name: Ident,
    pub ty: Type,
    pub body: Expr,
    /// `declaration x content t` without `equals`: the definition comes
    /// elsewhere in the block.
    pub signature: bool,
}

/// `declaration structure Name: data field content type ...`
pub struct StructDecl {
    pub docs: Vec<String>,
    pub name: Ident,
    pub fields: Vec<(Ident, Type)>,
    /// `declaration type Name: external`: an abstract type of an external
    /// module, written in Rust by hand. It has no fields.
    pub external: bool,
}

/// `declaration enumeration Name: -- Case [content type] ...`
pub struct EnumDecl {
    pub docs: Vec<String>,
    pub name: Ident,
    pub cases: Vec<(Ident, Option<Type>)>,
    /// Catala's built-in `optional` (`Present content x` and `Absent`),
    /// which becomes Rust's `Option`.
    pub builtin: bool,
}

#[derive(Clone)]
pub enum Type {
    Integer,
    Decimal,
    Money,
    Boolean,
    Date,
    Duration,
    Named(Ident),
    Tuple(Vec<Type>),
    /// `list of T`.
    List(Box<Type>),
    /// `optional of T`.
    Optional(Box<Type>),
    /// `content R depends on x content A, y content B`: the parameters with
    /// their names, and the result.
    Function(Vec<(Ident, Type)>, Box<Type>),
    /// `anything of type t`, a type variable of a top-level definition. A
    /// bare `anything` is a variable of its own, named `anything_<n>`.
    Var(Ident),
    /// `code_location`. `true` for a parameter marked
    /// `#[implicit_position_argument]`, which callers do not pass: each call
    /// passes its own position.
    Location(bool),
}

impl Type {
    /// The parameters and result of a function type.
    pub fn as_function(&self) -> Option<(&[(Ident, Type)], &Type)> {
        match self {
            Type::Function(params, result) => Some((params, result)),
            _ => None,
        }
    }

    /// The type variables in this type, each once, in order of appearance.
    pub fn vars<'a>(&'a self, out: &mut Vec<&'a Ident>) {
        match self {
            Type::Var(name) => {
                if !out.contains(&name) {
                    out.push(name)
                }
            }
            Type::Tuple(types) => types.iter().for_each(|t| t.vars(out)),
            Type::List(t) | Type::Optional(t) => t.vars(out),
            Type::Function(params, result) => {
                params.iter().for_each(|(_, t)| t.vars(out));
                result.vars(out)
            }
            _ => {}
        }
    }

    /// The parameters a caller passes: all but `#[implicit_position_argument]` ones.
    pub fn explicit_params(params: &[(Ident, Type)]) -> usize {
        params.iter().filter(|(_, t)| !matches!(t, Type::Location(true))).count()
    }

    /// The first type variable in this type, if any.
    pub fn first_var(&self) -> Option<&Ident> {
        let mut vars = Vec::new();
        self.vars(&mut vars);
        vars.first().copied()
    }
}

impl PartialEq for Type {
    fn eq(&self, other: &Type) -> bool {
        match (self, other) {
            (Type::Integer, Type::Integer)
            | (Type::Decimal, Type::Decimal)
            | (Type::Money, Type::Money)
            | (Type::Boolean, Type::Boolean)
            | (Type::Date, Type::Date)
            | (Type::Duration, Type::Duration) => true,
            (Type::Named(a), Type::Named(b)) => a == b,
            (Type::Tuple(a), Type::Tuple(b)) => a == b,
            (Type::List(a), Type::List(b)) | (Type::Optional(a), Type::Optional(b)) => a == b,
            (Type::Var(a), Type::Var(b)) => a == b,
            (Type::Location(_), Type::Location(_)) => true,
            (Type::Function(a, r), Type::Function(b, s)) => {
                r == s && a.len() == b.len() && a.iter().zip(b).all(|((_, x), (_, y))| x == y)
            }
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
            Type::Date => write!(f, "date"),
            Type::Duration => write!(f, "duration"),
            Type::Location(_) => write!(f, "code_location"),
            Type::Named(name) => write!(f, "{}", crate::builtins::display_name(&name.to_string())),
            Type::Var(name) if name.to_string().starts_with("anything_") => write!(f, "anything"),
            Type::Var(name) => write!(f, "anything of type {name}"),
            Type::List(t) => write!(f, "list of {t}"),
            Type::Optional(t) => write!(f, "optional of {t}"),
            Type::Tuple(types) if types.is_empty() => write!(f, "unit"),
            Type::Tuple(types) => {
                let types: Vec<String> = types.iter().map(|t| t.to_string()).collect();
                write!(f, "({})", types.join(", "))
            }
            Type::Function(params, result) => {
                let params: Vec<String> = params
                    .iter()
                    .map(|(name, ty)| match ty {
                        Type::Location(true) => format!("#[implicit_position_argument] {name} content {ty}"),
                        _ => format!("{name} content {ty}"),
                    })
                    .collect();
                write!(f, "{result} depends on {}", params.join(", "))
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

    /// The name callers use: the field of the scope's input or result.
    pub fn field(&self) -> &Ident {
        match &self.state_of {
            Some((var, _)) => var,
            None => &self.name,
        }
    }

    /// The name in messages: `x`, or `x@s` for state `s` of `x`, as Catala writes it.
    pub fn display(&self) -> String {
        match &self.state_of {
            Some((var, state)) => format!("{var}@{state}"),
            None => self.name.to_string(),
        }
    }
}

impl ScopeDecl {
    /// The variable a caller supplies as `name`: for a variable with
    /// states, its first state.
    pub fn settable(&self, name: &Ident) -> Option<&ScopeVar> {
        self.vars.iter().find(|v| v.field() == name && v.is_settable())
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
    /// `state s1 state s2 ...` after the type: the variable is computed in
    /// these steps, each definition of one state reading the previous one.
    /// Empty once the states are lowered (see `states.rs`).
    pub states: Vec<Ident>,
    /// For one state of a variable with states, once lowered: the declared
    /// variable and the state. `name` is then the state's own name in the
    /// generated code, except for the last state, which keeps the variable's.
    pub state_of: Option<(Ident, Ident)>,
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
    /// `date round up` or `date round down`, with the span of `date`.
    pub rounding: Vec<(Rounding, Span)>,
    /// `assertion e`: checked once the scope's variables are computed.
    pub assertions: Vec<Assertion>,
}

/// `[#[error.message = "..."]] assertion e`.
pub struct Assertion {
    pub check: Expr,
    pub message: Option<String>,
    /// Span of `assertion`, used for the source line.
    pub span: Span,
}

/// How `date + duration` rounds in a scope: `date round up` or `date round down`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Rounding {
    Up,
    Down,
}

/// `[label l] [exception [l]] definition x [under condition c consequence] equals e`,
/// or the same with `rule x ... [not] fulfilled`.
pub struct Def {
    pub label: Option<Ident>,
    pub exception: Option<Exception>,
    /// `definition sub.x ...`: an input of the sub-scope `sub`.
    pub subscope: Option<Ident>,
    pub variable: Ident,
    /// `definition f of x, y ...`: the parameters of a function.
    pub params: Option<Vec<Ident>>,
    /// `definition x state s ...`: which state of `x` this defines.
    pub state: Option<Ident>,
    pub condition: Option<Expr>,
    pub consequence: Expr,
    /// Span of the first keyword, used for the source line.
    pub span: Span,
}

impl Def {
    /// Names of the scope variables this definition reads: its parameters
    /// are not scope variables.
    pub fn reads<'a>(&'a self, out: &mut Vec<&'a Ident>) {
        let mut bound: Vec<&Ident> = self.params.iter().flatten().collect();
        if let Some(c) = &self.condition {
            c.free_variables(&mut bound, out);
        }
        self.consequence.free_variables(&mut bound, out);
    }
}

/// `exception l`, or `exception` alone: an exception to the variable's only
/// unlabelled definition.
pub struct Exception {
    pub label: Option<Ident>,
    pub span: Span,
}

#[derive(Clone, Copy, PartialEq)]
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
    Xor,
}

pub enum Expr {
    /// `e but replace { -- f: v }`.
    Replace(Box<Expr>, Vec<(Ident, Expr)>, Span),
    /// `e.S`, as in `x.S.f`: `e`, which must be a structure `S`.
    AsStruct(Box<Expr>, Ident),
    Integer(String, Span),
    Decimal(String, Span),
    Percent(String, Span),
    /// The amount in cents, as decimal digits.
    Money(String, Span),
    Bool(bool, Span),
    /// `|2019-01-31|`: year, month and day, already checked.
    Date(i64, u8, u8, Span),
    /// `3 year`, `3 month` or `3 day`: years, months and days as digits.
    Duration([String; 3], Span),
    /// `Date.get_year`: a function of Catala's standard library, which must
    /// be called. The module and the function's name.
    Builtin(Ident, Ident),
    Var(Ident),
    /// `x state s`: state `s` of the scope variable `x`. Lowered to a `Var`
    /// before code generation.
    State(Ident, Ident),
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
    /// `impossible`: evaluating it is an error, with the message of an
    /// `#[error.message = "..."]` attribute written before it.
    Impossible(Span, Option<String>),
    /// `#[json = "..."] T`: the value of type `T` that the JSON text encodes.
    Json(String, Type, Span),
    /// `assertion check in body`: an error if `check` is false, otherwise `body`.
    Assert(Box<Assertion>, Box<Expr>),
    /// `let x equals e in body`, or `let (x, y) equals e in body`.
    Let(Binder, Box<Expr>, Box<Expr>),
    /// `[a; b; c]`.
    List(Vec<Expr>, Span),
    /// A list operation.
    ListOp(Box<ListOp>, Span),
    /// `Name { -- field: e ... }`: a structure, or the result of a scope.
    StructLit(Ident, Vec<(Ident, Expr)>),
    /// `output of Scope [with { -- x: e ... }]`. The span covers `output of Scope`.
    ScopeCall(Ident, Vec<(Ident, Expr)>, Span),
    /// `f of a, b`. The span is `of`'s.
    Call(Box<Expr>, Vec<Expr>, Span),
    /// `decimal of e`.
    DecimalOf(Box<Expr>, Span),
    /// `integer of e`, `money of e` or `round of e`.
    Convert(Conversion, Box<Expr>, Span),
}

/// A name bound by `let` or by `x among l`: `x`, or `(x, y)` for a tuple.
#[derive(Clone)]
pub enum Binder {
    One(Ident),
    Tuple(Vec<Ident>),
}

impl Binder {
    pub fn names(&self) -> Vec<&Ident> {
        match self {
            Binder::One(name) => vec![name],
            Binder::Tuple(names) => names.iter().collect(),
        }
    }
}

/// `x among l`, `(x, y) among l` (each element a pair) or
/// `(x, y) among (l1, l2)` (the lists taken side by side).
pub struct Among {
    pub binder: Binder,
    /// One list, or several written as a tuple to be zipped.
    pub lists: Vec<Expr>,
    /// Span of the list expression, for the error of lists of different lengths.
    pub span: Span,
}

/// Catala's list operations.
pub enum ListOp {
    /// `l1 ++ l2`.
    Concat(Expr, Expr),
    /// `l contains e`.
    Contains(Expr, Expr),
    /// `exists x among l such that p`.
    Exists(Among, Expr),
    /// `for all x among l we have p`.
    ForAll(Among, Expr),
    /// `map each x among l [such that p] to e`.
    Map(Among, Option<Expr>, Expr),
    /// `list of x among l such that p`.
    Filter(Among, Expr),
    /// `combine all x among l in acc initially init with e`.
    Fold(Among, Binder, Expr, Expr),
    /// `sum integer of l`, or `Integer.sum of l`: the type summed.
    Sum(Type, Expr),
    /// `number of l`.
    Count(Expr),
    /// `maximum of l [or if list empty then d]` (`max` true) or `minimum of ...`.
    Extremum { max: bool, list: Expr, default: Option<Expr> },
    /// `content of x among l such that w is maximum [or if list empty then d]`.
    ArgExtremum { max: bool, among: Among, weight: Expr, default: Option<Expr> },
    /// `content of x among l such that p`: the first element for which `p`
    /// holds, as an `optional`.
    Find(Among, Expr),
    /// `sort l in increasing order`, or `sort all x among l in increasing
    /// order of k1 and then k2`.
    Sort { among: Among, keys: Option<Vec<Expr>>, descending: bool },
}

/// Catala's conversions besides `decimal of`.
#[derive(Clone, Copy)]
pub enum Conversion {
    /// `integer of`: of a `decimal` (towards zero) or `money` (to the nearest unit).
    Integer,
    /// `money of`: of a `decimal` (to the nearest cent) or `integer`.
    Money,
    /// `round of`: a `decimal` or `money` to the nearest whole number, halves away from zero.
    Round,
}

/// A constructor as written: `Case` or `Enum.Case`.
#[derive(Clone)]
pub struct Constructor {
    pub enumeration: Option<Ident>,
    /// `Module.Case`: the module whose enumerations hold the case, when the
    /// enumeration is not written.
    pub module: Option<String>,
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

    pub fn children(&self) -> Vec<&Expr> {
        match self {
            Expr::Integer(..)
            | Expr::Decimal(..)
            | Expr::Percent(..)
            | Expr::Money(..)
            | Expr::Bool(..)
            | Expr::Date(..)
            | Expr::Duration(..)
            | Expr::Builtin(..)
            | Expr::Impossible(..)
            | Expr::Json(..)
            | Expr::Var(_)
            | Expr::State(..) => vec![],
            Expr::Field(b, _) | Expr::AsStruct(b, _) | Expr::Neg(b, _) | Expr::Not(b, _) | Expr::TupleIndex(b, ..) | Expr::DecimalOf(b, _) | Expr::Convert(_, b, _) => vec![b],
            Expr::Replace(b, fields, _) => std::iter::once(b.as_ref()).chain(fields.iter().map(|(_, e)| e)).collect(),
            Expr::Call(f, args, _) => std::iter::once(f.as_ref()).chain(args).collect(),
            Expr::Binary(_, a, b, _) | Expr::Let(_, a, b) => vec![a, b],
            Expr::List(items, _) => items.iter().collect(),
            Expr::ListOp(op, _) => op.children(),
            Expr::Assert(a, body) => vec![&a.check, body],
            Expr::If(c, a, b) => vec![c, a, b],
            Expr::Tuple(items, _) => items.iter().collect(),
            Expr::StructLit(_, fields) | Expr::ScopeCall(_, fields, _) => fields.iter().map(|(_, e)| e).collect(),
            Expr::Constructor(_, content) => content.iter().map(|b| b.as_ref()).collect(),
            Expr::Match(s, arms, _) => std::iter::once(s.as_ref()).chain(arms.iter().map(|a| &a.body)).collect(),
            Expr::TestPattern(s, _, c, _) => std::iter::once(s.as_ref()).chain(c.iter().map(|b| b.as_ref())).collect(),
        }
    }

    /// The direct sub-expressions, to be changed in place.
    pub fn children_mut(&mut self) -> Vec<&mut Expr> {
        match self {
            Expr::Integer(..)
            | Expr::Decimal(..)
            | Expr::Percent(..)
            | Expr::Money(..)
            | Expr::Bool(..)
            | Expr::Date(..)
            | Expr::Duration(..)
            | Expr::Builtin(..)
            | Expr::Impossible(..)
            | Expr::Json(..)
            | Expr::Var(_)
            | Expr::State(..) => vec![],
            Expr::Field(b, _) | Expr::AsStruct(b, _) | Expr::Neg(b, _) | Expr::Not(b, _) | Expr::TupleIndex(b, ..) | Expr::DecimalOf(b, _) | Expr::Convert(_, b, _) => vec![b],
            Expr::Replace(b, fields, _) => std::iter::once(b.as_mut()).chain(fields.iter_mut().map(|(_, e)| e)).collect(),
            Expr::Call(f, args, _) => std::iter::once(f.as_mut()).chain(args.iter_mut()).collect(),
            Expr::Binary(_, a, b, _) | Expr::Let(_, a, b) => vec![a, b],
            Expr::List(items, _) | Expr::Tuple(items, _) => items.iter_mut().collect(),
            Expr::ListOp(op, _) => op.children_mut(),
            Expr::Assert(a, body) => vec![&mut a.check, body],
            Expr::If(c, a, b) => vec![c, a, b],
            Expr::StructLit(_, fields) | Expr::ScopeCall(_, fields, _) => fields.iter_mut().map(|(_, e)| e).collect(),
            Expr::Constructor(_, content) => content.iter_mut().map(|b| b.as_mut()).collect(),
            Expr::Match(s, arms, _) => std::iter::once(s.as_mut()).chain(arms.iter_mut().map(|a| &mut a.body)).collect(),
            Expr::TestPattern(s, _, c, _) => std::iter::once(s.as_mut()).chain(c.iter_mut().map(|b| b.as_mut())).collect(),
        }
    }

    /// Names of the scope variables this expression reads, other than those
    /// in `bound`.
    pub fn free_variables<'a>(&'a self, bound: &mut Vec<&'a Ident>, out: &mut Vec<&'a Ident>) {
        match self {
            Expr::Integer(..)
            | Expr::Decimal(..)
            | Expr::Percent(..)
            | Expr::Money(..)
            | Expr::Bool(..)
            | Expr::Date(..)
            | Expr::Duration(..)
            | Expr::Builtin(..)
            | Expr::Impossible(..)
            | Expr::Json(..) => {}
            Expr::Var(name) | Expr::State(name, _) => {
                if !bound.contains(&name) {
                    out.push(name)
                }
            }
            Expr::Replace(base, fields, _) => {
                base.free_variables(bound, out);
                fields.iter().for_each(|(_, e)| e.free_variables(bound, out));
            }
            Expr::Field(base, _)
            | Expr::AsStruct(base, _)
            | Expr::Neg(base, _)
            | Expr::Not(base, _)
            | Expr::TupleIndex(base, ..)
            | Expr::DecimalOf(base, _)
            | Expr::Convert(_, base, _) => base.free_variables(bound, out),
            Expr::Call(f, args, _) => {
                f.free_variables(bound, out);
                args.iter().for_each(|e| e.free_variables(bound, out));
            }
            Expr::Binary(_, a, b, _) => {
                a.free_variables(bound, out);
                b.free_variables(bound, out);
            }
            Expr::Assert(a, body) => {
                a.check.free_variables(bound, out);
                body.free_variables(bound, out);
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
            Expr::Let(binder, value, body) => {
                value.free_variables(bound, out);
                let n = bound.len();
                bound.extend(binder.names());
                body.free_variables(bound, out);
                bound.truncate(n);
            }
            Expr::List(items, _) => items.iter().for_each(|e| e.free_variables(bound, out)),
            Expr::ListOp(op, _) => op.free_variables(bound, out),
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

impl ListOp {
    fn children(&self) -> Vec<&Expr> {
        fn lists(a: &Among) -> Vec<&Expr> {
            a.lists.iter().collect()
        }
        match self {
            ListOp::Concat(a, b) | ListOp::Contains(a, b) => vec![a, b],
            ListOp::Exists(among, p) | ListOp::ForAll(among, p) | ListOp::Filter(among, p) | ListOp::Find(among, p) => {
                let mut v = lists(among);
                v.push(p);
                v
            }
            ListOp::Map(among, filter, f) => {
                let mut v = lists(among);
                v.extend(filter.iter());
                v.push(f);
                v
            }
            ListOp::Fold(among, _, init, f) => {
                let mut v = lists(among);
                v.push(init);
                v.push(f);
                v
            }
            ListOp::Sum(_, l) | ListOp::Count(l) => vec![l],
            ListOp::Extremum { list, default, .. } => std::iter::once(list).chain(default.iter()).collect(),
            ListOp::ArgExtremum { among, weight, default, .. } => {
                let mut v = lists(among);
                v.push(weight);
                v.extend(default.iter());
                v
            }
            ListOp::Sort { among, keys, .. } => {
                let mut v = lists(among);
                v.extend(keys.iter().flatten());
                v
            }
        }
    }

    fn children_mut(&mut self) -> Vec<&mut Expr> {
        match self {
            ListOp::Concat(a, b) | ListOp::Contains(a, b) => vec![a, b],
            ListOp::Exists(among, p) | ListOp::ForAll(among, p) | ListOp::Filter(among, p) | ListOp::Find(among, p) => {
                among.lists.iter_mut().chain(std::iter::once(p)).collect()
            }
            ListOp::Map(among, filter, f) => among.lists.iter_mut().chain(filter.iter_mut()).chain(std::iter::once(f)).collect(),
            ListOp::Fold(among, _, init, f) => among.lists.iter_mut().chain([init, f]).collect(),
            ListOp::Sum(_, l) | ListOp::Count(l) => vec![l],
            ListOp::Extremum { list, default, .. } => std::iter::once(list).chain(default.iter_mut()).collect(),
            ListOp::ArgExtremum { among, weight, default, .. } => {
                among.lists.iter_mut().chain(std::iter::once(weight)).chain(default.iter_mut()).collect()
            }
            ListOp::Sort { among, keys, .. } => among.lists.iter_mut().chain(keys.iter_mut().flatten()).collect(),
        }
    }

    fn free_variables<'a>(&'a self, bound: &mut Vec<&'a Ident>, out: &mut Vec<&'a Ident>) {
        // Expressions under a binder see its names.
        fn under<'a>(names: Vec<&'a Ident>, es: &[&'a Expr], bound: &mut Vec<&'a Ident>, out: &mut Vec<&'a Ident>) {
            let n = bound.len();
            bound.extend(names);
            for e in es {
                e.free_variables(bound, out);
            }
            bound.truncate(n);
        }
        let lists = |a: &'a Among, bound: &mut Vec<&'a Ident>, out: &mut Vec<&'a Ident>| {
            a.lists.iter().for_each(|l| l.free_variables(bound, out))
        };
        match self {
            ListOp::Concat(a, b) | ListOp::Contains(a, b) => {
                a.free_variables(bound, out);
                b.free_variables(bound, out);
            }
            ListOp::Exists(among, p) | ListOp::ForAll(among, p) | ListOp::Filter(among, p) | ListOp::Find(among, p) => {
                lists(among, bound, out);
                under(among.binder.names(), &[p], bound, out);
            }
            ListOp::Map(among, filter, f) => {
                lists(among, bound, out);
                let mut es: Vec<&Expr> = filter.iter().collect();
                es.push(f);
                under(among.binder.names(), &es, bound, out);
            }
            ListOp::Fold(among, acc, init, f) => {
                lists(among, bound, out);
                init.free_variables(bound, out);
                let mut names = among.binder.names();
                names.extend(acc.names());
                under(names, &[f], bound, out);
            }
            ListOp::Sum(_, l) | ListOp::Count(l) => l.free_variables(bound, out),
            ListOp::Extremum { list, default, .. } => {
                list.free_variables(bound, out);
                default.iter().for_each(|d| d.free_variables(bound, out));
            }
            ListOp::ArgExtremum { among, weight, default, .. } => {
                lists(among, bound, out);
                under(among.binder.names(), &[weight], bound, out);
                default.iter().for_each(|d| d.free_variables(bound, out));
            }
            ListOp::Sort { among, keys, .. } => {
                lists(among, bound, out);
                let keys: Vec<&Expr> = keys.iter().flatten().collect();
                under(among.binder.names(), &keys, bound, out);
            }
        }
    }
}
