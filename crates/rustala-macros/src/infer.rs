//! Experimental: a small Hindley-Milner pass, used only to find type
//! variables that nothing in the program determines, so that the generated
//! code can fix them to `()` where Rust would otherwise stop with "type
//! annotations needed". Catala accepts such programs, because a value whose
//! type is never determined, such as `[]` or `Absent` or the result of a
//! polymorphic function, behaves the same whatever its type is.
//!
//! The pass is conservative. It understands literals, variables, `let`,
//! tuples, lists, `if`, `Absent`/`Present`, comparisons, `++`, `number of`,
//! `sort` and calls. Every other construct "escapes" the types of its parts:
//! no variable reachable from them is fixed. A variable is fixed to `()` only
//! when it is unbound at the end and never escaped, so the pass can't fix a
//! type that Rust's own inference would have determined.

use std::cell::RefCell;
use std::collections::HashMap;

use syn::Ident;

use crate::ast::*;
use crate::enums::Types;

/// What codegen does at one expression.
#[derive(Clone)]
pub enum Pin {
    /// A polymorphic call: for each type parameter, whether to pass `()`.
    Call(Vec<bool>),
    /// `[]` or `Absent` whose element type is fixed to `()`.
    Unit,
}

thread_local! {
    static PINS: RefCell<HashMap<usize, Pin>> = RefCell::new(HashMap::new());
}

fn key(e: &Expr) -> usize {
    e as *const Expr as usize
}

/// The pin the pass found for this expression, if any.
pub fn pin(e: &Expr) -> Option<Pin> {
    PINS.with(|p| p.borrow().get(&key(e)).cloned())
}

#[derive(Clone, Debug)]
enum Ty {
    Var(usize),
    Con(String),
    List(Box<Ty>),
    Opt(Box<Ty>),
    Tuple(Vec<Ty>),
    Func(Vec<Ty>, Box<Ty>),
}

enum Site {
    Call(usize, Vec<usize>),
    Unit(usize, usize),
}

struct Infer<'a> {
    parent: Vec<usize>,
    bound: Vec<Option<Ty>>,
    escaped: Vec<bool>,
    types: &'a Types<'a>,
    globals: &'a HashMap<String, &'a TopDef>,
    vars: HashMap<String, Type>,
    sites: Vec<Site>,
}

impl<'a> Infer<'a> {
    fn fresh(&mut self) -> Ty {
        let id = self.parent.len();
        self.parent.push(id);
        self.bound.push(None);
        self.escaped.push(false);
        Ty::Var(id)
    }

    fn opaque(&mut self) -> Ty {
        let t = self.fresh();
        self.escape(&t);
        t
    }

    fn find(&mut self, v: usize) -> usize {
        let p = self.parent[v];
        if p == v {
            return v;
        }
        let root = self.find(p);
        self.parent[v] = root;
        root
    }

    fn resolve(&mut self, t: &Ty) -> Ty {
        match t {
            Ty::Var(v) => {
                let r = self.find(*v);
                match self.bound[r].clone() {
                    Some(b) => self.resolve(&b),
                    None => Ty::Var(r),
                }
            }
            other => other.clone(),
        }
    }

    fn escape(&mut self, t: &Ty) {
        match self.resolve(t) {
            Ty::Var(v) => self.escaped[v] = true,
            Ty::Con(_) => {}
            Ty::List(t) | Ty::Opt(t) => self.escape(&t),
            Ty::Tuple(ts) => ts.iter().for_each(|t| self.escape(t)),
            Ty::Func(ps, r) => {
                ps.iter().for_each(|t| self.escape(t));
                self.escape(&r)
            }
        }
    }

    fn occurs(&mut self, v: usize, t: &Ty) -> bool {
        match self.resolve(t) {
            Ty::Var(w) => v == w,
            Ty::Con(_) => false,
            Ty::List(t) | Ty::Opt(t) => self.occurs(v, &t),
            Ty::Tuple(ts) => ts.iter().any(|t| self.occurs(v, t)),
            Ty::Func(ps, r) => ps.iter().any(|t| self.occurs(v, t)) || self.occurs(v, &r),
        }
    }

    fn unify(&mut self, a: &Ty, b: &Ty) {
        let (a, b) = (self.resolve(a), self.resolve(b));
        match (&a, &b) {
            (Ty::Var(x), Ty::Var(y)) if x == y => {}
            (Ty::Var(x), Ty::Var(y)) => {
                let esc = self.escaped[*x] || self.escaped[*y];
                self.parent[*x] = *y;
                self.escaped[*y] = esc;
            }
            (Ty::Var(x), t) | (t, Ty::Var(x)) => {
                if self.occurs(*x, t) {
                    self.escape(t);
                    self.escaped[*x] = true;
                    return;
                }
                if self.escaped[*x] {
                    self.escape(t);
                }
                self.bound[*x] = Some(t.clone());
            }
            (Ty::Con(x), Ty::Con(y)) if x == y => {}
            (Ty::List(x), Ty::List(y)) | (Ty::Opt(x), Ty::Opt(y)) => self.unify(x, y),
            (Ty::Tuple(xs), Ty::Tuple(ys)) if xs.len() == ys.len() => {
                for (x, y) in xs.iter().zip(ys) {
                    self.unify(x, y);
                }
            }
            (Ty::Func(px, rx), Ty::Func(py, ry)) if px.len() == py.len() => {
                for (x, y) in px.iter().zip(py) {
                    self.unify(x, y);
                }
                self.unify(rx, ry);
            }
            // A mismatch is Rust's to report; nothing here is fixed.
            _ => {
                self.escape(&a);
                self.escape(&b);
            }
        }
    }

    /// A declared type, with its type variables (if any) mapped by `inst`.
    fn lower(&mut self, t: &Type, inst: &mut HashMap<String, Ty>) -> Ty {
        match t {
            Type::Integer => Ty::Con("integer".into()),
            Type::Decimal => Ty::Con("decimal".into()),
            Type::Money => Ty::Con("money".into()),
            Type::Boolean => Ty::Con("boolean".into()),
            Type::Date => Ty::Con("date".into()),
            Type::Duration => Ty::Con("duration".into()),
            Type::Location(_) => Ty::Con("code_location".into()),
            Type::Named(n) => Ty::Con(n.to_string()),
            Type::Tuple(ts) => Ty::Tuple(ts.iter().map(|t| self.lower(t, inst)).collect()),
            Type::List(t) => Ty::List(Box::new(self.lower(t, inst))),
            Type::Optional(t) => Ty::Opt(Box::new(self.lower(t, inst))),
            Type::Function(ps, r) => Ty::Func(
                ps.iter()
                    .filter(|(_, t)| !matches!(t, Type::Location(true)))
                    .map(|(_, t)| self.lower(t, inst))
                    .collect(),
                Box::new(self.lower(r, inst)),
            ),
            Type::Var(v) => match inst.get(&v.to_string()) {
                Some(t) => t.clone(),
                // A type variable of the definition being checked: rigid.
                None => Ty::Con(format!("'{v}")),
            },
        }
    }

    fn declared(&mut self, t: &Type) -> Ty {
        self.lower(t, &mut HashMap::new())
    }

    fn bind(&mut self, binder: &Binder, t: Ty, env: &mut Vec<(String, Ty)>) {
        match binder {
            Binder::One(x) => env.push((x.to_string(), t)),
            Binder::Tuple(names) => {
                let parts: Vec<Ty> = names.iter().map(|_| self.fresh()).collect();
                self.unify(&t, &Ty::Tuple(parts.clone()));
                for (n, p) in names.iter().zip(parts) {
                    env.push((n.to_string(), p));
                }
            }
        }
    }

    /// Infers the children of a construct the pass does not model, and
    /// escapes their types.
    fn opaque_children(&mut self, e: &Expr, env: &mut Vec<(String, Ty)>) -> Ty {
        for c in e.children() {
            let t = self.infer(c, env);
            self.escape(&t);
        }
        self.opaque()
    }

    fn lookup(&mut self, name: &Ident, env: &[(String, Ty)]) -> Ty {
        let key = name.to_string();
        if let Some((_, t)) = env.iter().rev().find(|(n, _)| *n == key) {
            return t.clone();
        }
        if let Some(t) = self.vars.get(&key).cloned() {
            return self.declared(&t);
        }
        if let Some(g) = self.globals.get(&key) {
            let ty = g.ty.clone();
            let mut inst = HashMap::new();
            let mut vs = Vec::new();
            ty.vars(&mut vs);
            for v in vs {
                let f = self.fresh();
                inst.insert(v.to_string(), f);
            }
            let t = self.lower(&ty, &mut inst);
            // A polymorphic function used as a value: nothing is pinned.
            self.escape(&t);
            return t;
        }
        self.opaque()
    }

    fn infer(&mut self, e: &Expr, env: &mut Vec<(String, Ty)>) -> Ty {
        let con = |s: &str| Ty::Con(s.into());
        match e {
            Expr::Integer(..) => con("integer"),
            Expr::Decimal(..) | Expr::Percent(..) => con("decimal"),
            Expr::Money(..) => con("money"),
            Expr::Bool(..) => con("boolean"),
            Expr::Date(..) => con("date"),
            Expr::Duration(..) => con("duration"),
            Expr::Var(x) => self.lookup(x, env),
            Expr::Tuple(items, _) => Ty::Tuple(items.iter().map(|i| self.infer(i, env)).collect()),
            Expr::TupleIndex(base, i, _) => {
                let t = self.infer(base, env);
                match self.resolve(&t) {
                    Ty::Tuple(ts) if *i >= 1 && *i <= ts.len() => ts[i - 1].clone(),
                    other => {
                        self.escape(&other);
                        self.opaque()
                    }
                }
            }
            Expr::List(items, _) => {
                let elem = self.fresh();
                for i in items {
                    let t = self.infer(i, env);
                    self.unify(&elem, &t);
                }
                if items.is_empty() {
                    if let Ty::Var(v) = self.resolve(&elem) {
                        self.sites.push(Site::Unit(key(e), v));
                    }
                }
                Ty::List(Box::new(elem))
            }
            Expr::Constructor(c, content) => {
                let Ok((decl, index)) = self.types.resolve(c) else { return self.opaque_children(e, env) };
                if decl.builtin {
                    return match (index, content) {
                        (0, None) => {
                            let elem = self.fresh();
                            if let Ty::Var(v) = elem {
                                self.sites.push(Site::Unit(key(e), v));
                            }
                            Ty::Opt(Box::new(elem))
                        }
                        (_, Some(c)) => {
                            let t = self.infer(c, env);
                            Ty::Opt(Box::new(t))
                        }
                        _ => self.opaque(),
                    };
                }
                if let (Some(c), Some(ty)) = (content, &decl.cases[index].1) {
                    let t = self.infer(c, env);
                    let d = self.declared(ty);
                    self.unify(&t, &d);
                }
                Ty::Con(decl.name.to_string())
            }
            Expr::If(c, a, b) => {
                let tc = self.infer(c, env);
                self.unify(&tc, &con("boolean"));
                let ta = self.infer(a, env);
                let tb = self.infer(b, env);
                self.unify(&ta, &tb);
                ta
            }
            Expr::Not(a, _) => {
                let t = self.infer(a, env);
                self.unify(&t, &con("boolean"));
                con("boolean")
            }
            Expr::Binary(op, a, b, _) => {
                let ta = self.infer(a, env);
                let tb = self.infer(b, env);
                match op {
                    BinOp::And | BinOp::Or | BinOp::Xor => {
                        self.unify(&ta, &con("boolean"));
                        self.unify(&tb, &con("boolean"));
                        con("boolean")
                    }
                    BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                        self.unify(&ta, &tb);
                        con("boolean")
                    }
                    // Arithmetic is overloaded: its operand types are Rust's to work out.
                    _ => {
                        self.escape(&ta);
                        self.escape(&tb);
                        self.opaque()
                    }
                }
            }
            Expr::Let(binder, value, body) => {
                let tv = self.infer(value, env);
                let n = env.len();
                self.bind(binder, tv, env);
                let t = self.infer(body, env);
                env.truncate(n);
                t
            }
            Expr::Call(f, args, _) => self.call(e, f, args, env),
            Expr::ListOp(op, _) => match op.as_ref() {
                ListOp::Concat(a, b) => {
                    let ta = self.infer(a, env);
                    let tb = self.infer(b, env);
                    let elem = self.fresh();
                    let l = Ty::List(Box::new(elem));
                    self.unify(&ta, &l);
                    self.unify(&tb, &l);
                    l
                }
                ListOp::Count(l) => {
                    let t = self.infer(l, env);
                    let elem = self.fresh();
                    self.unify(&t, &Ty::List(Box::new(elem)));
                    con("integer")
                }
                ListOp::Sort { among, keys, .. } if among.lists.len() == 1 => {
                    let tl = self.infer(&among.lists[0], env);
                    let elem = self.fresh();
                    let l = Ty::List(Box::new(elem.clone()));
                    self.unify(&tl, &l);
                    let n = env.len();
                    self.bind(&among.binder, elem, env);
                    // A sort key's type is only required to be ordered.
                    for k in keys.iter().flatten() {
                        self.infer(k, env);
                    }
                    env.truncate(n);
                    l
                }
                _ => self.opaque_children(e, env),
            },
            _ => self.opaque_children(e, env),
        }
    }

    fn call(&mut self, e: &Expr, f: &Expr, args: &[Expr], env: &mut Vec<(String, Ty)>) -> Ty {
        let arg_tys: Vec<Ty> = args.iter().map(|a| self.infer(a, env)).collect();
        // A top-level function called directly: a fresh instance.
        if let Expr::Var(name) = f {
            let fname = name.to_string();
            let shadowed = env.iter().any(|(n, _)| *n == fname) || self.vars.contains_key(&fname);
            if let Some(g) = self.globals.get(&fname).filter(|_| !shadowed) {
                if let Some((params, result)) = g.ty.as_function() {
                    let mut order = Vec::new();
                    g.ty.vars(&mut order);
                    let mut inst = HashMap::new();
                    let mut ids = Vec::new();
                    for v in &order {
                        let f = self.fresh();
                        if let Ty::Var(id) = f {
                            ids.push(id);
                        }
                        inst.insert(v.to_string(), f);
                    }
                    let ps: Vec<Ty> = params
                        .iter()
                        .filter(|(_, t)| !matches!(t, Type::Location(true)))
                        .map(|(_, t)| self.lower(t, &mut inst))
                        .collect();
                    if arg_tys.len() == ps.len() {
                        for (a, p) in arg_tys.iter().zip(&ps) {
                            self.unify(a, p);
                        }
                    } else if arg_tys.len() == 1 {
                        self.unify(&arg_tys[0], &Ty::Tuple(ps));
                    } else {
                        arg_tys.iter().for_each(|t| self.escape(t));
                    }
                    if !ids.is_empty() {
                        self.sites.push(Site::Call(key(e), ids));
                    }
                    return self.lower(result, &mut inst);
                }
            }
        }
        let tf = self.infer(f, env);
        match self.resolve(&tf) {
            Ty::Func(ps, r) if ps.len() == arg_tys.len() => {
                for (a, p) in arg_tys.iter().zip(&ps) {
                    self.unify(a, p);
                }
                *r
            }
            other => {
                self.escape(&other);
                arg_tys.iter().for_each(|t| self.escape(t));
                self.opaque()
            }
        }
    }

    /// The pins: unbound variables that never escaped.
    fn finish(mut self) -> HashMap<usize, Pin> {
        let mut out = HashMap::new();
        let sites = std::mem::take(&mut self.sites);
        for site in sites {
            match site {
                Site::Unit(k, v) => {
                    if let Ty::Var(r) = self.resolve(&Ty::Var(v)) {
                        if !self.escaped[r] {
                            out.insert(k, Pin::Unit);
                        }
                    }
                }
                Site::Call(k, ids) => {
                    let pins: Vec<bool> = ids
                        .iter()
                        .map(|&v| match self.resolve(&Ty::Var(v)) {
                            Ty::Var(r) => !self.escaped[r],
                            _ => false,
                        })
                        .collect();
                    if pins.iter().any(|p| *p) {
                        out.insert(k, Pin::Call(pins));
                    }
                }
            }
        }
        out
    }
}

/// Runs the pass over every top-level definition and scope definition, and
/// records the pins for codegen.
pub fn run<'a>(topdefs: &[TopDef], decls: &[ScopeDecl], blocks: &[ScopeBlock], types: &'a Types<'a>, globals: &'a HashMap<String, &'a TopDef>) {
    let mut pins = HashMap::new();
    for t in topdefs {
        let mut cx = Infer { parent: Vec::new(), bound: Vec::new(), escaped: Vec::new(), types, globals, vars: HashMap::new(), sites: Vec::new() };
        let mut env = Vec::new();
        let declared = cx.declared(&t.ty);
        let result = match (&t.ty, declared) {
            (Type::Function(params, _), Ty::Func(_, r)) => {
                for (name, ty) in params {
                    let pt = cx.declared(ty);
                    env.push((name.to_string(), pt));
                }
                *r
            }
            (_, d) => d,
        };
        let body = cx.infer(&t.body, &mut env);
        cx.unify(&body, &result);
        pins.extend(cx.finish());
    }
    for decl in decls {
        let mut cx = Infer { parent: Vec::new(), bound: Vec::new(), escaped: Vec::new(), types, globals, vars: HashMap::new(), sites: Vec::new() };
        for v in &decl.vars {
            cx.vars.insert(v.name.to_string(), v.ty.clone());
        }
        for block in blocks.iter().filter(|b| b.name == decl.name) {
            for d in &block.definitions {
                let mut env = Vec::new();
                let declared = if d.subscope.is_some() || d.state.is_some() {
                    None
                } else {
                    decl.vars.iter().find(|v| v.name == d.variable).map(|v| v.ty.clone())
                };
                let result = match (&declared, &d.params) {
                    (Some(Type::Function(params, r)), Some(names)) if params.len() == names.len() => {
                        for (n, (_, ty)) in names.iter().zip(params) {
                            let pt = cx.declared(ty);
                            env.push((n.to_string(), pt));
                        }
                        Some(cx.declared(r))
                    }
                    (Some(t), None) if t.as_function().is_none() => Some(cx.declared(t)),
                    _ => None,
                };
                if let Some(c) = &d.condition {
                    let tc = cx.infer(c, &mut env);
                    cx.unify(&tc, &Ty::Con("boolean".into()));
                }
                let t = cx.infer(&d.consequence, &mut env);
                match result {
                    Some(r) => cx.unify(&t, &r),
                    None => cx.escape(&t),
                }
            }
            for a in &block.assertions {
                let t = cx.infer(&a.check, &mut Vec::new());
                cx.unify(&t, &Ty::Con("boolean".into()));
            }
        }
        pins.extend(cx.finish());
    }
    PINS.with(|p| *p.borrow_mut() = pins);
}
