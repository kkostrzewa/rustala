//! Enumerations: declarations, constructors and pattern matching, with the
//! checks Catala makes before running a program (see Catala's
//! `compiler/desugared/from_surface.ml` and `name_resolution.ml`).

use std::collections::HashMap;

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{Error, Ident, Result};

use crate::ast::*;

/// The structures and enumerations a program declares.
pub struct Types<'a> {
    pub structs: HashMap<String, &'a StructDecl>,
    pub enums: HashMap<String, &'a EnumDecl>,
    /// Constructor name to the enumerations that have a case with that name,
    /// in declaration order.
    pub constructors: HashMap<String, Vec<&'a EnumDecl>>,
    /// The types of the top-level definitions.
    pub globals: HashMap<String, Type>,
    /// The types of each scope's outputs: a scope's name is also the type of its result.
    pub scope_outputs: HashMap<String, Vec<Type>>,
    /// Enumerations of the modules the program uses (by their mangled names).
    pub imported: std::collections::HashSet<String>,
    /// Those of `imported` that belong to a module the program names in
    /// `> Using`, rather than one loaded because a used module uses it.
    pub directly_imported: std::collections::HashSet<String>,
}

fn duplicate(span: Span, message: String, first: Span) -> Error {
    two_places(span, message, first, "first seen here")
}

fn two_places(span: Span, message: String, other: Span, other_note: &str) -> Error {
    let mut err = Error::new(span, message);
    err.combine(Error::new(other, other_note));
    err
}

impl<'a> Types<'a> {
    pub fn new(structs: &[&'a StructDecl], enums: &[&'a EnumDecl]) -> Result<Self> {
        let mut types = Types { structs: HashMap::new(), enums: HashMap::new(), constructors: HashMap::new(), globals: HashMap::new(), scope_outputs: HashMap::new(), imported: Default::default(), directly_imported: Default::default() };
        let mut seen: HashMap<String, Span> = HashMap::new();
        let names = structs.iter().map(|s| &s.name).chain(enums.iter().map(|e| &e.name));
        for name in names {
            if let Some(first) = seen.insert(name.to_string(), name.span()) {
                return Err(duplicate(name.span(), format!("the type `{name}` is declared twice"), first));
            }
        }
        for s in structs {
            types.structs.insert(s.name.to_string(), s);
        }
        // Catala's `optional`: its constructors are known everywhere. The
        // declaration lives as long as the macro's expansion.
        let optional: &'a EnumDecl = Box::leak(Box::new(EnumDecl {
            docs: Vec::new(),
            name: Ident::new("Optional", Span::call_site()),
            cases: vec![
                (Ident::new("Absent", Span::call_site()), None),
                (Ident::new("Present", Span::call_site()), Some(Type::Tuple(Vec::new()))),
            ],
            builtin: true,
        }));
        for (case, _) in &optional.cases {
            types.constructors.entry(case.to_string()).or_default().push(optional);
        }
        for e in enums {
            let mut cases: HashMap<String, Span> = HashMap::new();
            for (case, _) in &e.cases {
                if let Some(first) = cases.insert(case.to_string(), case.span()) {
                    return Err(duplicate(
                        case.span(),
                        format!("Duplicate constructor {case} in enumeration {}", e.name),
                        first,
                    ));
                }
                types.constructors.entry(case.to_string()).or_default().push(e);
            }
            types.enums.insert(e.name.to_string(), e);
        }
        Ok(types)
    }

    /// The enumeration and case a constructor names, resolved the way Catala
    /// does: an unqualified name must belong to exactly one enumeration.
    pub fn resolve(&self, c: &Constructor) -> Result<(&'a EnumDecl, usize)> {
        let case = c.case.to_string();
        let Some(candidates) = self.constructors.get(&case) else {
            return Err(self.unknown_constructor(&c.case));
        };
        // The program's own enumerations hide those of the modules it names
        // in `> Using`, which hide those of the modules these use, which
        // hide the standard library's, as Catala's `get_possible_c_uids` and
        // `get_possible_unqualified_c_uids` do (a module used only through
        // another one is not in Catala's constructor map, or is filtered out
        // by its `used_modules`).
        let rank = |d: &EnumDecl| {
            let name = d.name.to_string();
            if crate::builtins::is_stdlib_type(&name) {
                3
            } else if self.directly_imported.contains(&name) {
                1
            } else if self.imported.contains(&name) {
                2
            } else {
                0
            }
        };
        // `Module.Case`: only that module's own enumerations, as Catala
        // resolves the case in the module's context.
        let candidates: Vec<&'a EnumDecl> = match &c.module {
            Some(module) => {
                let prefix = format!("{module}__");
                let in_module: Vec<&'a EnumDecl> =
                    candidates.iter().copied().filter(|d| d.name.to_string().starts_with(&prefix)).collect();
                if in_module.is_empty() {
                    return Err(Error::new(c.case.span(), format!("Module {module} has no enumeration with the case {case}.")));
                }
                in_module
            }
            None => candidates.clone(),
        };
        let best = candidates.iter().map(|d| rank(d)).min().unwrap_or(0);
        let candidates: Vec<&'a EnumDecl> = candidates.iter().copied().filter(|d| rank(d) == best).collect();
        let decl = match &c.enumeration {
            Some(enumeration) => {
                let Some(decl) = self.enums.get(&enumeration.to_string()) else {
                    let shown = crate::builtins::display_name(&enumeration.to_string());
                    return Err(Error::new(enumeration.span(), format!("unknown enumeration `{shown}`")));
                };
                if !self.constructors[&case].iter().any(|d| d.name == decl.name) {
                    let shown = crate::builtins::display_name(&enumeration.to_string());
                    return Err(Error::new(c.case.span(), format!("Enum {shown} does not contain case {case}.")));
                }
                *decl
            }
            None if candidates.len() > 1 => {
                let names: Vec<String> = candidates.iter().map(|d| crate::builtins::display_name(&d.name.to_string())).collect();
                return Err(Error::new(
                    c.case.span(),
                    format!(
                        "This constructor name is ambiguous, it can belong to {}. Disambiguate it by prefixing it with the enum name.",
                        names.join(" or ")
                    ),
                ));
            }
            None => candidates[0],
        };
        let index = decl.cases.iter().position(|(name, _)| *name == case).unwrap();
        Ok((decl, index))
    }

    fn unknown_constructor(&self, case: &Ident) -> Error {
        let wanted = case.to_string();
        let mut names: Vec<&String> = self.constructors.keys().collect();
        names.sort();
        let distances: Vec<(usize, &String)> = names.iter().map(|n| (edit_distance(&wanted, n), *n)).collect();
        let best = distances.iter().map(|(d, _)| *d).min();
        let mut message =
            "The name of this constructor has not been defined before (it's probably a typographical error).".to_string();
        if let Some(best) = best.filter(|d| *d <= wanted.chars().count().div_ceil(2)) {
            let close: Vec<String> =
                distances.iter().filter(|(d, _)| *d == best).map(|(_, n)| format!("\"{n}\"")).collect();
            message.push_str(&format!(" Maybe you wanted to write: {}?", close.join(" or ")));
        }
        Error::new(case.span(), message)
    }

    /// The type of an expression, where it can be told without type inference:
    /// variables, fields, tuple elements, constructors and literals.
    pub fn static_type(&self, e: &Expr, vars: &HashMap<String, &ScopeVar>, locals: &[Local]) -> Option<Type> {
        match e {
            Expr::Integer(..) => Some(Type::Integer),
            Expr::Decimal(..) | Expr::Percent(..) => Some(Type::Decimal),
            Expr::Money(..) => Some(Type::Money),
            Expr::Bool(..) => Some(Type::Boolean),
            Expr::Date(..) => Some(Type::Date),
            Expr::Duration(..) => Some(Type::Duration),
            Expr::Var(name) => match locals.iter().rev().find(|l| l.name == *name) {
                Some(local) => local.ty.clone(),
                None => match vars.get(&name.to_string()) {
                    Some(v) => Some(v.ty.clone()),
                    None => self.globals.get(&name.to_string()).cloned(),
                },
            },
            Expr::Field(base, field) => match self.static_type(base, vars, locals)? {
                Type::Named(name) => {
                    let s = self.structs.get(&name.to_string())?;
                    s.fields.iter().find(|(f, _)| f == field).map(|(_, ty)| ty.clone())
                }
                _ => None,
            },
            Expr::AsStruct(_, name) => Some(Type::Named(name.clone())),
            Expr::Replace(base, ..) => self.static_type(base, vars, locals),
            Expr::TupleIndex(base, index, _) => match self.static_type(base, vars, locals)? {
                Type::Tuple(types) => types.get(index - 1).cloned(),
                _ => None,
            },
            Expr::Constructor(c, content) => match self.resolve(c).ok()? {
                (decl, _) if decl.builtin => {
                    content.as_ref().and_then(|e| self.static_type(e, vars, locals)).map(|t| Type::Optional(Box::new(t)))
                }
                (decl, _) => Some(Type::Named(decl.name.clone())),
            },
            Expr::Call(f, ..) if matches!(f.as_ref(), Expr::Builtin(..)) => {
                let Expr::Builtin(module, name) = f.as_ref() else { unreachable!() };
                crate::builtins::signature(&module.to_string(), &name.to_string()).and_then(|(_, result)| result)
            }
            Expr::Call(f, ..) => match self.static_type(f, vars, locals)? {
                Type::Function(_, result) => Some(*result),
                _ => None,
            },
            Expr::DecimalOf(..) => Some(Type::Decimal),
            Expr::Convert(Conversion::Integer, ..) => Some(Type::Integer),
            Expr::Convert(Conversion::Money, ..) => Some(Type::Money),
            Expr::Convert(Conversion::Round, inner, _) => self.static_type(inner, vars, locals),
            Expr::StructLit(name, _) | Expr::ScopeCall(name, ..) => Some(Type::Named(name.clone())),
            Expr::Tuple(items, _) => {
                items.iter().map(|e| self.static_type(e, vars, locals)).collect::<Option<Vec<_>>>().map(Type::Tuple)
            }
            Expr::If(_, a, b) => self.static_type(a, vars, locals).or_else(|| self.static_type(b, vars, locals)),
            Expr::Not(..) | Expr::TestPattern(..) => Some(Type::Boolean),
            Expr::Binary(BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge | BinOp::And | BinOp::Or | BinOp::Xor, ..) => {
                Some(Type::Boolean)
            }
            Expr::Assert(_, body) => self.static_type(body, vars, locals),
            Expr::Let(binder, value, body) => {
                let mut inner = locals.to_vec();
                let ty = self.static_type(value, vars, locals);
                inner.extend(crate::codegen::binder_locals(binder, ty));
                self.static_type(body, vars, &inner)
            }
            Expr::List(items, _) => items.iter().find_map(|e| self.static_type(e, vars, locals)).map(|t| Type::List(Box::new(t))),
            Expr::ListOp(op, _) => self.list_op_type(op, vars, locals),
            _ => None,
        }
    }

    fn list_op_type(&self, op: &ListOp, vars: &HashMap<String, &ScopeVar>, locals: &[Local]) -> Option<Type> {
        let element = |among: &Among| -> Vec<Local> {
            crate::codegen::binder_locals(&among.binder, self.among_type(among, vars, locals))
        };
        let with = |extra: Vec<Local>| -> Vec<Local> {
            let mut inner = locals.to_vec();
            inner.extend(extra);
            inner
        };
        match op {
            ListOp::Concat(a, b) => self.static_type(a, vars, locals).or_else(|| self.static_type(b, vars, locals)),
            ListOp::Contains(..) | ListOp::Exists(..) | ListOp::ForAll(..) => Some(Type::Boolean),
            ListOp::Map(among, _, f) => self.static_type(f, vars, &with(element(among))).map(|t| Type::List(Box::new(t))),
            ListOp::Filter(among, _) | ListOp::Sort { among, .. } => self.among_list_type(among, vars, locals),
            ListOp::Find(among, _) => self.among_type(among, vars, locals).map(|t| Type::Optional(Box::new(t))),
            ListOp::Fold(_, _, init, _) => self.static_type(init, vars, locals),
            ListOp::Sum(ty, _) => Some(ty.clone()),
            ListOp::Count(_) => Some(Type::Integer),
            ListOp::Extremum { list, default, .. } => match self.static_type(list, vars, locals) {
                Some(Type::List(t)) => Some(*t),
                _ => default.as_ref().and_then(|d| self.static_type(d, vars, locals)),
            },
            ListOp::ArgExtremum { among, default, .. } => self
                .among_type(among, vars, locals)
                .or_else(|| default.as_ref().and_then(|d| self.static_type(d, vars, locals))),
        }
    }

    /// The type of the list `among` ranges over: a list of tuples when
    /// several lists are taken side by side.
    fn among_list_type(&self, among: &Among, vars: &HashMap<String, &ScopeVar>, locals: &[Local]) -> Option<Type> {
        self.among_type(among, vars, locals).map(|t| Type::List(Box::new(t)))
    }

    /// The type of the elements `among` binds.
    pub fn among_type(&self, among: &Among, vars: &HashMap<String, &ScopeVar>, locals: &[Local]) -> Option<Type> {
        let mut types = Vec::new();
        for list in &among.lists {
            match self.static_type(list, vars, locals)? {
                Type::List(t) => types.push(*t),
                _ => return None,
            }
        }
        if types.len() == 1 {
            types.pop()
        } else {
            Some(Type::Tuple(types))
        }
    }
}

/// A variable bound by a pattern, with its type when known.
#[derive(Clone)]
pub struct Local {
    pub name: Ident,
    pub ty: Option<Type>,
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut prev = row[0];
        row[0] = i;
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            let next = (row[j] + 1).min(row[j - 1] + 1).min(prev + cost);
            prev = row[j];
            row[j] = next;
        }
    }
    row[b.len()]
}

/// The Rust path of an enumeration: its name, or the runtime's type for the
/// standard library's.
pub fn path(e: &EnumDecl) -> TokenStream {
    let name = &e.name;
    crate::builtins::type_path(&name.to_string()).unwrap_or_else(|| quote!(#name))
}

pub fn enumeration(e: &EnumDecl, rust_type: impl Fn(&Type) -> TokenStream, docs: TokenStream) -> TokenStream {
    let name = &e.name;
    let cases = e.cases.iter().map(|(case, content)| match content {
        Some(ty) => {
            let ty = rust_type(ty);
            quote!(#case(#ty))
        }
        None => quote!(#case),
    });
    quote! {
        #docs
        #[derive(Clone, Debug, PartialEq)]
        #[allow(clippy::enum_variant_names, non_camel_case_types)]
        pub enum #name { #(#cases,)* }
    }
}

/// One alternative of a pattern, resolved and checked.
pub struct Resolved<'a, 'p> {
    pub decl: &'a EnumDecl,
    pub index: usize,
    pub pattern: &'p Pattern,
    /// The variables it binds, with their types.
    pub locals: Vec<Local>,
}

impl Resolved<'_, '_> {
    /// `let x = ();` for a variable bound to a case without content, which
    /// the Rust pattern cannot bind.
    pub fn unit_bindings(&self) -> TokenStream {
        match (&self.pattern.binding, &self.decl.cases[self.index].1) {
            (Binding::One(x), None) => quote!(let #x = ();),
            _ => TokenStream::new(),
        }
    }

    pub fn tokens(&self) -> TokenStream {
        if self.decl.builtin {
            return match (self.index, &self.pattern.binding) {
                (0, _) => quote!(::core::option::Option::None),
                (_, Binding::None) => quote!(::core::option::Option::Some(..)),
                (_, Binding::One(x)) => quote!(::core::option::Option::Some(#x)),
                (_, Binding::Tuple(names, _)) => quote!(::core::option::Option::Some((#(#names),*))),
            };
        }
        let enumeration = path(self.decl);
        let (case, content) = &self.decl.cases[self.index];
        match (&self.pattern.binding, content) {
            (Binding::None, None) | (Binding::One(_), None) => quote!(#enumeration::#case),
            (Binding::None, Some(_)) => quote!(#enumeration::#case(..)),
            (Binding::One(x), _) => quote!(#enumeration::#case(#x)),
            (Binding::Tuple(names, _), _) => quote!(#enumeration::#case((#(#names),*))),
        }
    }
}

/// Resolves the alternatives `p1 or p2 ...` of one case, given the
/// enumeration of the cases before it, and checks what Catala checks: one
/// enumeration, arity, and the same variables with the same types in every
/// alternative.
pub fn resolve_alternatives<'a, 'p>(
    types: &Types<'a>,
    patterns: &'p [Pattern],
    mut enumeration: Option<&'a EnumDecl>,
) -> Result<Vec<Resolved<'a, 'p>>> {
    let mut out = Vec::new();
    for pattern in patterns {
        let (decl, index) = types.resolve(&pattern.constructor)?;
        if let Some(previous) = enumeration {
            if previous.name != decl.name {
                return Err(Error::new(
                    pattern.constructor.case.span(),
                    format!(
                        "This case matches a constructor of enumeration {} but previous cases were matching constructors of enumeration {}.",
                        crate::builtins::display_name(&decl.name.to_string()),
                        crate::builtins::display_name(&previous.name.to_string())
                    ),
                ));
            }
        }
        enumeration = Some(decl);
        let (case, content) = &decl.cases[index];
        let locals = match (&pattern.binding, content) {
            (Binding::None, _) => Vec::new(),
            // `Present content x`: the content's type comes from the value matched.
            (binding, Some(_)) if decl.builtin => {
                binding.names().into_iter().map(|name| Local { name: name.clone(), ty: None }).collect()
            }
            (Binding::One(x), Some(ty)) => vec![Local { name: x.clone(), ty: Some(ty.clone()) }],
            // Catala binds the content of a case without content to the unit value.
            (Binding::One(x), None) => vec![Local { name: x.clone(), ty: Some(Type::Tuple(Vec::new())) }],
            (Binding::Tuple(names, _), Some(Type::Tuple(tys))) if names.len() == tys.len() => names
                .iter()
                .zip(tys)
                .map(|(name, ty)| Local { name: name.clone(), ty: Some(ty.clone()) })
                .collect(),
            (Binding::Tuple(names, span), Some(ty)) => {
                let expected = if let Type::Tuple(tys) = ty { tys.len() } else { 1 };
                return Err(Error::new(
                    *span,
                    format!(
                        "This pattern has {} arguments, while {expected} are expected by constructor {case}.",
                        names.len()
                    ),
                ));
            }
            (Binding::Tuple(names, span), None) => {
                return Err(Error::new(
                    *span,
                    format!(
                        "This pattern has {} arguments, while the constructor {case} has no content.",
                        names.len()
                    ),
                ));
            }
        };
        for (i, local) in locals.iter().enumerate() {
            if let Some(first) = locals[..i].iter().find(|l| l.name == local.name) {
                return Err(duplicate(
                    local.name.span(),
                    format!("The variable {} is bound several times in this pattern.", local.name),
                    first.name.span(),
                ));
            }
        }
        out.push(Resolved { decl, index, pattern, locals });
    }

    let first = &out[0];
    let first_case = &first.decl.cases[first.index].0;
    for other in &out[1..] {
        let case = &other.decl.cases[other.index].0;
        for local in &other.locals {
            match first.locals.iter().find(|l| l.name == local.name) {
                None => {
                    return Err(two_places(
                        local.name.span(),
                        format!("The variable {} is bound in pattern {case} but not in pattern {first_case}.", local.name),
                        first.pattern.constructor.case.span(),
                        &format!("pattern {first_case}"),
                    ))
                }
                Some(first_local) => {
                    if let (Some(ty), Some(first_ty)) = (&local.ty, &first_local.ty) {
                        if ty != first_ty {
                            return Err(two_places(
                                local.name.span(),
                                format!(
                                    "The variable {} has type {ty} in pattern {case} but type {first_ty} in pattern {first_case}.",
                                    local.name
                                ),
                                first_local.name.span(),
                                &format!("{} in pattern {first_case}", local.name),
                            ));
                        }
                    }
                }
            }
        }
        for first_local in &first.locals {
            if !other.locals.iter().any(|l| l.name == first_local.name) {
                return Err(two_places(
                    first_local.name.span(),
                    format!(
                        "The variable {} is bound in pattern {first_case} but not in pattern {case}.",
                        first_local.name
                    ),
                    other.pattern.constructor.case.span(),
                    &format!("pattern {case}"),
                ));
            }
        }
    }
    Ok(out)
}

/// A checked `match`: each arm's patterns (empty for `anything`) and the
/// enumeration it matches.
pub struct CheckedMatch<'a, 'p> {
    pub enumeration: &'a EnumDecl,
    pub arms: Vec<Vec<Resolved<'a, 'p>>>,
}

pub fn check_match<'a, 'p>(types: &Types<'a>, arms: &'p [Arm], span: Span) -> Result<CheckedMatch<'a, 'p>> {
    let mut enumeration: Option<&'a EnumDecl> = None;
    let mut seen: Vec<(String, Span)> = Vec::new();
    let mut resolved = Vec::new();
    for (i, arm) in arms.iter().enumerate() {
        if arm.patterns.is_empty() {
            if enumeration.is_none() && arms.len() == 1 {
                return Err(Error::new(
                    arm.span,
                    "Couldn't infer the enumeration name from lonely wildcard (wildcard cannot be used as single match case).",
                ));
            }
            if i + 1 < arms.len() {
                let mut err = Error::new(arm.span, "Wildcard must be the last match case.");
                err.combine(Error::new(arms[i + 1].span, "next reachable case"));
                return Err(err);
            }
            // Catala warns when the wildcard is unreachable; Rustala accepts it silently.
            resolved.push(Vec::new());
            continue;
        }
        let alternatives = resolve_alternatives(types, &arm.patterns, enumeration)?;
        enumeration = Some(alternatives[0].decl);
        for alt in &alternatives {
            let case = alt.decl.cases[alt.index].0.to_string();
            let span = alt.pattern.constructor.case.span();
            if let Some((_, first)) = seen.iter().find(|(c, _)| *c == case) {
                return Err(duplicate(span, format!("The constructor {case} has been matched twice."), *first));
            }
            seen.push((case, span));
        }
        resolved.push(alternatives);
    }
    let enumeration = enumeration.expect("a match with a case that is not a wildcard");
    let has_wildcard = arms.last().is_some_and(|a| a.patterns.is_empty());
    if !has_wildcard {
        let missing: Vec<String> = enumeration
            .cases
            .iter()
            .map(|(c, _)| c.to_string())
            .filter(|c| !seen.iter().any(|(s, _)| s == c))
            .collect();
        if !missing.is_empty() {
            let (noun, verb) = if missing.len() == 1 { ("constructor", "is") } else { ("constructors", "are") };
            return Err(Error::new(
                span,
                format!(
                    "The {noun} {} of enum {} {verb} missing from this pattern matching",
                    missing.join(", "),
                    crate::builtins::display_name(&enumeration.name.to_string())
                ),
            ));
        }
    }
    Ok(CheckedMatch { enumeration, arms: resolved })
}

/// Checks that a value of type `ty`, when known, can be matched against
/// constructors of `enumeration`.
pub fn check_scrutinee(ty: Option<Type>, enumeration: &EnumDecl, span: Span) -> Result<()> {
    match ty {
        Some(Type::Optional(_)) if enumeration.builtin => Ok(()),
        Some(Type::Named(name)) if name == enumeration.name && !enumeration.builtin => Ok(()),
        Some(ty) => Err(Error::new(
            span,
            format!("Incompatible types: got {ty}, expected {}", crate::builtins::display_name(&enumeration.name.to_string())),
        )),
        None => Ok(()),
    }
}
