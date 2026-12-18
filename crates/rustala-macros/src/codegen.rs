//! Rust code generation, and the checks Catala makes at compile time:
//! known scopes and variables, labels and exceptions, and evaluation order.

use std::collections::{BTreeMap, HashMap};

use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::{Error, Ident, Result};

use crate::ast::*;
use crate::enums::{self, Local, Types};

/// What expressions in one scope can refer to.
struct Cx<'a> {
    vars: &'a HashMap<String, &'a ScopeVar>,
    types: &'a Types<'a>,
    /// Every scope of the program, for `output of` and sub-scopes.
    scopes: &'a HashMap<String, &'a ScopeDecl>,
    /// This scope's sub-scopes, with the scope each one calls.
    subs: &'a HashMap<String, (&'a SubScope, &'a ScopeDecl)>,
    /// The program's top-level definitions.
    globals: &'a HashMap<String, &'a TopDef>,
    /// The scope's `date round up` or `date round down`, if any.
    rounding: Option<Rounding>,
    /// The type arguments (`::<(), _>`) for the polymorphic call being
    /// generated, set by [`polymorphic_call`] and taken by the call.
    pinned: std::cell::Cell<Option<TokenStream>>,
    /// Set while generating the value of an unused `let` whose `Absent`s
    /// nothing constrains: they become `None::<()>`.
    unit_absent: std::cell::Cell<bool>,
}

impl Cx<'_> {
    /// Where an operator is written, and how dates round there.
    fn site(&self, span: proc_macro2::Span) -> TokenStream {
        let rt = rt();
        let rounding = match self.rounding {
            Some(Rounding::Up) => quote!(Up),
            Some(Rounding::Down) => quote!(Down),
            None => quote!(Abort),
        };
        quote_spanned!(span=> #rt::ops::Site::new(#rt::Rounding::#rounding, file!(), line!()))
    }

    /// The top-level definition `name` refers to, unless a local or a
    /// variable or sub-scope of the scope has that name.
    fn global(&self, name: &Ident, locals: &[Local]) -> Option<&TopDef> {
        let key = name.to_string();
        if locals.iter().any(|l| l.name == *name) || self.vars.contains_key(&key) || self.subs.contains_key(&key) {
            return None;
        }
        self.globals.get(&key).copied()
    }
}

fn rt() -> TokenStream {
    quote!(::rustala::runtime)
}

fn rust_type(ty: &Type) -> TokenStream {
    let rt = rt();
    match ty {
        Type::Integer => quote!(#rt::Integer),
        Type::Decimal => quote!(#rt::Decimal),
        Type::Money => quote!(#rt::Money),
        Type::Boolean => quote!(bool),
        Type::Date => quote!(#rt::Date),
        Type::Duration => quote!(#rt::Duration),
        Type::Location(_) => quote!(#rt::CodeLocation),
        Type::Named(name) => crate::builtins::type_path(&name.to_string()).unwrap_or_else(|| quote!(#name)),
        Type::Tuple(types) => {
            let types = types.iter().map(rust_type);
            quote!((#(#types),*))
        }
        Type::List(t) => {
            let t = rust_type(t);
            quote!(::std::vec::Vec<#t>)
        }
        Type::Optional(t) => {
            let t = rust_type(t);
            quote!(::core::option::Option<#t>)
        }
        Type::Function(params, result) => {
            let argument = argument_type(params);
            let result = rust_type(result);
            quote!(#rt::Func<#argument, #result>)
        }
        Type::Var(name) => quote!(#name),
    }
}

/// A function's argument: the parameter's type, or a tuple of several.
fn argument_type(params: &[(Ident, Type)]) -> TokenStream {
    match params {
        [(_, ty)] => rust_type(ty),
        _ => {
            let types = params.iter().map(|(_, ty)| rust_type(ty));
            quote!((#(#types),*))
        }
    }
}

/// The type of a scope variable in `ScopeIn`. A `context` variable is
/// optional; a `context` function returns `None` for the arguments where the
/// caller's definitions do not apply, so that the scope's own apply instead.
fn in_type(var: &ScopeVar) -> TokenStream {
    let ty = rust_type(&var.ty);
    match (&var.ty, var.context) {
        (Type::Function(params, result), true) => {
            let rt = rt();
            let argument = argument_type(params);
            let result = rust_type(result);
            quote!(::core::option::Option<#rt::Func<#argument, ::core::option::Option<#result>>>)
        }
        (_, true) => quote!(::core::option::Option<#ty>),
        (_, false) => ty,
    }
}

/// The closure parameter for a function's parameters: `x` or `(x, y)`, and
/// the expression that rebuilds the argument from them.
fn param_pattern(names: &[Ident]) -> (TokenStream, TokenStream) {
    match names {
        [name] => (quote!(#name), quote!(#name.clone())),
        _ => (quote!((#(#names),*)), quote!((#(#names.clone()),*))),
    }
}

/// Bindings that copy the variables a function reads into the function, so
/// that it can outlive the scope's computation.
fn captures(defs: &[Located], cx: &Cx) -> TokenStream {
    let mut reads = Vec::new();
    for l in defs {
        l.def.reads(&mut reads);
    }
    let mut names: Vec<&Ident> = Vec::new();
    for r in reads {
        let known = cx.vars.contains_key(&r.to_string()) || cx.subs.contains_key(&r.to_string());
        if known && !names.contains(&r) {
            names.push(r);
        }
    }
    quote!(#(let #names = #names.clone();)*)
}

/// The parameters as locals of a function's definitions, with their types.
fn param_locals(ty: &Type) -> Vec<Local> {
    match ty {
        Type::Function(params, _) => {
            params.iter().map(|(name, ty)| Local { name: name.clone(), ty: Some(ty.clone()) }).collect()
        }
        _ => Vec::new(),
    }
}

/// A definition of a function must name the declared parameters; a definition
/// of anything else has none.
fn check_params(var: &ScopeVar, def: &Def) -> Result<()> {
    match (var.ty.as_function(), &def.params) {
        (None, None) => Ok(()),
        (Some((declared, _)), Some(params)) => {
            if declared.len() != params.len() {
                let mut err = Error::new(
                    def.variable.span(),
                    format!(
                        "`{}` has {} parameter(s) but this definition names {}",
                        var.name,
                        declared.len(),
                        params.len()
                    ),
                );
                err.combine(Error::new(var.name.span(), "declared here"));
                return Err(err);
            }
            for ((declared, _), param) in declared.iter().zip(params) {
                if declared != param {
                    let mut err = Error::new(
                        param.span(),
                        format!(
                            "Function argument name mismatch between declaration ('{declared}') and definition ('{param}')."
                        ),
                    );
                    err.combine(Error::new(declared.span(), "Argument declared here"));
                    return Err(err);
                }
            }
            Ok(())
        }
        (Some((declared, _)), None) => {
            let names: Vec<String> = declared.iter().map(|(n, _)| n.to_string()).collect();
            Err(Error::new(
                def.variable.span(),
                format!("`{}` is a function: define it with `definition {} of {} ...`", var.name, var.name, names.join(", ")),
            ))
        }
        (None, Some(_)) => Err(Error::new(
            def.variable.span(),
            format!("`{}` is not a function (it has no `depends on`), so its definition takes no parameters", var.name),
        )),
    }
}

fn docs_attr(lines: &[String]) -> TokenStream {
    let lines = lines.iter().map(|l| format!(" {l}"));
    quote!(#(#[doc = #lines])*)
}

fn snake_case(name: &Ident) -> Ident {
    let mut out = String::new();
    for (i, c) in name.to_string().chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    Ident::new(&out, name.span())
}

pub fn generate(mut program: Program) -> Result<TokenStream> {
    crate::modules::resolve_unqualified(&mut program.items, &program.imports)?;
    let mut out = TokenStream::new();
    let mut decls: Vec<ScopeDecl> = Vec::new();
    let mut blocks: Vec<ScopeBlock> = Vec::new();
    let mut structs: Vec<StructDecl> = Vec::new();
    let mut enumerations: Vec<EnumDecl> = Vec::new();
    let mut topdefs: Vec<TopDef> = Vec::new();
    out.extend(crate::modules::imports(&program.imports, snake_case));
    if let Some(module) = &program.module {
        let own: Vec<&Item> = program.items.iter().collect();
        out.extend(crate::modules::interface(module, &program.usings, &program.interfaces, &own, &program.public));
    }
    for item in program.items {
        match item {
            Item::Structure(s) => structs.push(s),
            Item::Enumeration(e) => enumerations.push(e),
            Item::ScopeDecl(d) => {
                if let Some(prev) = decls.iter().find(|p| p.name == d.name) {
                    let mut err = Error::new(d.name.span(), format!("scope `{}` is declared twice", d.name));
                    err.combine(Error::new(prev.name.span(), "first declared here"));
                    return Err(err);
                }
                decls.push(d)
            }
            Item::ScopeBlock(b) => blocks.push(b),
            Item::TopDef(t) => {
                // A signature and its definition: one top-level definition.
                if let Some(i) = topdefs.iter().position(|p| p.name == t.name && (p.signature != t.signature)) {
                    if topdefs[i].ty != t.ty {
                        let mut err = Error::new(t.name.span(), format!("this declaration of `{}` has another type than its signature", t.name));
                        err.combine(Error::new(topdefs[i].name.span(), "other declaration here"));
                        return Err(err);
                    }
                    if !t.signature {
                        topdefs[i] = t;
                    }
                    continue;
                }
                if let Some(prev) = topdefs.iter().find(|p| p.name == t.name) {
                    let mut err = Error::new(t.name.span(), format!("`{}` is declared twice", t.name));
                    err.combine(Error::new(prev.name.span(), "first declared here"));
                    return Err(err);
                }
                topdefs.push(t)
            }
        }
    }
    if program.external {
        // Written by hand in Rust: `pub fn x() -> Result<T, Error>`, or
        // `pub fn f(a: A, b: B) -> Result<R, Error>`.
        if let Some(t) = topdefs.iter().find(|t| !t.signature) {
            return Err(Error::new(t.name.span(), "an external module only declares signatures: write the definition in Rust"));
        }
        if let Some(d) = decls.first() {
            return Err(Error::new(d.name.span(), "an external module cannot declare scopes"));
        }
        topdefs.clear();
    }
    if let Some(t) = topdefs.iter().find(|t| t.signature) {
        return Err(Error::new(t.name.span(), format!("`{}` is declared without `equals` but never defined", t.name)));
    }
    // Declarations of the modules used: known to the checks, generated by
    // their own module.
    let (own_structs, own_enums, own_decls, own_topdefs) = (structs.len(), enumerations.len(), decls.len(), topdefs.len());
    for import in program.imports {
        for item in import.items {
            match item {
                Item::Structure(s) => structs.push(s),
                Item::Enumeration(e) if !e.builtin => enumerations.push(e),
                Item::ScopeDecl(d) => decls.push(d),
                Item::TopDef(t) => topdefs.push(t),
                _ => {}
            }
        }
    }
    // A top-level definition named like a scope's function, such as `assert`
    // next to scope `Assert`, gets another Rust name (Catala's backends
    // rename too).
    for t in &mut topdefs[..own_topdefs] {
        if decls.iter().any(|d| snake_case(&d.name) == t.name) {
            t.rust_name = format_ident!("{}_", t.name, span = t.name.span());
        }
    }
    check_no_type_vars(&structs, &enumerations, &decls)?;
    let stdlib_enums = crate::builtins::enum_decls();
    let stdlib_structs = crate::builtins::struct_decls();
    let mut types = Types::new(
        &structs.iter().chain(&stdlib_structs).collect::<Vec<_>>(),
        &enumerations.iter().chain(&stdlib_enums).collect::<Vec<_>>(),
    )?;
    types.imported = enumerations[own_enums..].iter().map(|e| e.name.to_string()).collect();
    types.globals = topdefs.iter().map(|t| (t.name.to_string(), t.ty.clone())).collect();
    types.scope_outputs = decls
        .iter()
        .map(|d| {
            let vars = d.vars.iter().filter(|v| v.is_output()).map(|v| v.ty.clone());
            let subs = d.subscopes.iter().filter(|s| s.output).map(|s| Type::Named(s.scope.clone()));
            (d.name.to_string(), vars.chain(subs).collect())
        })
        .collect();
    let globals: HashMap<String, &TopDef> = topdefs.iter().map(|t| (t.name.to_string(), t)).collect();
    for s in &structs[..own_structs] {
        if s.external {
            if !program.external {
                return Err(Error::new(
                    s.name.span(),
                    "External types can only be declared in modules marked as \"external\" (> Module <Name> external).",
                ));
            }
            // Written in Rust by hand, with `Clone`, `Debug`, `PartialEq`
            // and rustala's `Equal` and `Compare`.
            continue;
        }
        if s.fields.is_empty() {
            return Err(Error::new(s.name.span(), format!("No fields defined for structure `{}`. Please define at least one.", s.name)));
        }
        for (i, (field, _)) in s.fields.iter().enumerate() {
            if s.fields[..i].iter().any(|(f, _)| f == field) {
                return Err(Error::new(field.span(), format!("structure `{}` declares field `{field}` twice", s.name)));
            }
        }
        out.extend(structure(s));
        if jsonable(&Type::Named(s.name.clone()), &types, &mut Vec::new()) {
            out.extend(struct_json(s));
        }
        out.extend(struct_equal(s, &types));
        out.extend(struct_compare(s, &types));
    }
    for e in &enumerations[..own_enums] {
        out.extend(enums::enumeration(e, rust_type, docs_attr(&e.docs)));
        if jsonable(&Type::Named(e.name.clone()), &types, &mut Vec::new()) {
            out.extend(enum_json(e));
        }
        out.extend(enum_equal(e, &types));
        out.extend(enum_compare(e, &types));
    }
    for block in &blocks {
        if !decls.iter().any(|d| d.name == block.name) {
            return Err(Error::new(block.name.span(), format!("scope `{}` is not declared", block.name)));
        }
    }
    let scopes: HashMap<String, &ScopeDecl> = decls.iter().map(|d| (d.name.to_string(), d)).collect();
    for decl in &decls[..own_decls] {
        if let Some(other) = structs.iter().map(|s| &s.name).chain(enumerations.iter().map(|e| &e.name)).find(|n| **n == decl.name) {
            let mut err = Error::new(
                decl.name.span(),
                format!("scope `{}` has the name of a type: a scope's name is also the type of its result", decl.name),
            );
            err.combine(Error::new(other.span(), "type declared here"));
            return Err(err);
        }
        for (i, sub) in decl.subscopes.iter().enumerate() {
            if !scopes.contains_key(&sub.scope.to_string()) {
                return Err(Error::new(sub.scope.span(), format!("scope `{}` is not declared", sub.scope)));
            }
            let earlier = decl.vars.iter().map(|v| &v.name).chain(decl.subscopes[..i].iter().map(|s| &s.name));
            if let Some(prev) = earlier.into_iter().find(|n| **n == sub.name) {
                let mut err = Error::new(sub.name.span(), format!("`{}` is declared twice in scope `{}`", sub.name, decl.name));
                err.combine(Error::new(prev.span(), "first declared here"));
                return Err(err);
            }
        }
    }
    check_scope_cycles(&decls, &blocks)?;
    check_topdef_cycles(&topdefs[..own_topdefs])?;
    // Experimental: fix to `()` the type variables nothing determines.
    crate::infer::run(&topdefs[..own_topdefs], &decls[..own_decls], &blocks, &types, &globals);
    for t in &topdefs[..own_topdefs] {
        out.extend(topdef(t, &types, &scopes, &globals)?);
    }
    for decl in &decls[..own_decls] {
        let mine: Vec<&ScopeBlock> = blocks.iter().filter(|b| b.name == decl.name).collect();
        out.extend(scope(decl, &mine, &types, &scopes, &globals)?);
    }
    Ok(out)
}

/// The top-level definitions a top-level definition reads.
fn topdef_reads<'a>(t: &'a TopDef, topdefs: &[TopDef]) -> Vec<&'a Ident> {
    let mut bound: Vec<&Ident> = t.ty.as_function().map(|(params, _)| params.iter().map(|(n, _)| n).collect()).unwrap_or_default();
    let mut reads = Vec::new();
    t.body.free_variables(&mut bound, &mut reads);
    reads.retain(|r| topdefs.iter().any(|t| t.name == **r));
    reads
}

/// Top-level definitions cannot use each other in a cycle: Catala has no recursion.
fn check_topdef_cycles(topdefs: &[TopDef]) -> Result<()> {
    fn visit<'a>(t: &'a TopDef, topdefs: &'a [TopDef], stack: &mut Vec<&'a Ident>, done: &mut Vec<&'a Ident>) -> Result<()> {
        if done.contains(&&t.name) {
            return Ok(());
        }
        stack.push(&t.name);
        for read in topdef_reads(t, topdefs) {
            if *read == t.name {
                return Err(Error::new(
                    read.span(),
                    format!("The variable {read} is used in one of its definitions (Catala doesn't support recursion)."),
                ));
            }
            if let Some(start) = stack.iter().position(|s| *s == read) {
                let mut names: Vec<String> = stack[start..].iter().map(|s| s.to_string()).collect();
                names.push(read.to_string());
                return Err(Error::new(
                    read.span(),
                    format!(
                        "Cyclic dependency detected between the following top-level definitions: {} (Catala doesn't support recursion).",
                        names.join(" → ")
                    ),
                ));
            }
            let callee = topdefs.iter().find(|c| c.name == *read).unwrap();
            visit(callee, topdefs, stack, done)?;
        }
        stack.pop();
        done.push(&t.name);
        Ok(())
    }
    let mut done = Vec::new();
    for t in topdefs {
        visit(t, topdefs, &mut Vec::new(), &mut done)?;
    }
    Ok(())
}

/// `anything` types are only for top-level definitions: a structure, an
/// enumeration or a scope variable has one type.
fn check_no_type_vars(structs: &[StructDecl], enumerations: &[EnumDecl], decls: &[ScopeDecl]) -> Result<()> {
    let fields = structs.iter().flat_map(|s| s.fields.iter().map(|(_, t)| t));
    let cases = enumerations.iter().flat_map(|e| e.cases.iter().filter_map(|(_, t)| t.as_ref()));
    let vars = decls.iter().flat_map(|d| d.vars.iter().map(|v| &v.ty));
    match fields.chain(cases).chain(vars).find_map(|t| t.first_var()) {
        Some(var) => Err(Error::new(
            var.span(),
            "`anything` types are only allowed in the declaration of a top-level definition",
        )),
        None => Ok(()),
    }
}

/// A top-level definition becomes a Rust function: `fn x() -> Result<T, Error>`
/// for a value, `fn f(x: A, y: B) -> Result<R, Error>` for a function.
fn topdef(t: &TopDef, types: &Types, scopes: &HashMap<String, &ScopeDecl>, globals: &HashMap<String, &TopDef>) -> Result<TokenStream> {
    let rt = rt();
    let mut calls = Vec::new();
    t.body.scope_calls(&mut calls);
    if let Some((_, span)) = calls.first() {
        return Err(Error::new(*span, "Scope calls are not allowed outside of a scope."));
    }
    let vars = HashMap::new();
    let subs = HashMap::new();
    // Top-level definitions have no rounding mode, as in Catala.
    let cx = Cx { vars: &vars, types, scopes, subs: &subs, globals, rounding: None, pinned: Default::default(), unit_absent: Default::default() };
    let docs = docs_attr(&t.docs);
    let name = &t.rust_name;
    let body = expr(&t.body, &cx, &param_locals(&t.ty))?;
    let mut vars = Vec::new();
    t.ty.vars(&mut vars);
    // Each `anything of type t` is a generic parameter. Values of type `t`
    // can be copied and kept in functions, and nothing else: as in Catala,
    // `=`, `<` and arithmetic on them do not typecheck.
    let generics = if vars.is_empty() {
        quote!()
    } else {
        quote!(<#(#vars: ::core::clone::Clone + 'static),*>)
    };
    let (params, result) = match t.ty.as_function() {
        Some((params, result)) => {
            let params = params.iter().map(|(name, ty)| {
                let ty = rust_type(ty);
                quote!(#name: #ty)
            });
            (quote!(#(#params),*), rust_type(result))
        }
        None => (quote!(), rust_type(&t.ty)),
    };
    Ok(quote! {
        #docs
        #[allow(unused_variables, unreachable_code, unreachable_patterns, non_snake_case, clippy::redundant_clone, clippy::diverging_sub_expression, clippy::disallowed_names, clippy::question_mark, non_camel_case_types)]
        pub fn #name #generics (#params) -> ::core::result::Result<#result, #rt::Error> {
            ::core::result::Result::Ok(#body)
        }
    })
}

/// The parts of a value that the rest of the program never reads.
enum Unused {
    /// No part is known to be unused.
    None,
    /// The whole value.
    All,
    /// These components of a tuple (from 1).
    Components(Vec<usize>),
    /// Every component of a tuple but this one (from 1).
    AllBut(usize),
}

impl Unused {
    fn component(&self, i: usize) -> bool {
        match self {
            Unused::None => false,
            Unused::All => true,
            Unused::Components(c) => c.contains(&i),
            Unused::AllBut(j) => i != *j,
        }
    }
}

/// How `body` reads the value a `let` binds: not at all, only some of its
/// tuple components (`x.2`), or wholly. Conservative: a name that `body`
/// binds again counts as read.
fn unused_components(binder: &Binder, body: &Expr) -> Unused {
    match binder {
        Binder::One(x) => {
            let mut indices = Vec::new();
            if !only_indexed(body, x, &mut indices) {
                return Unused::None;
            }
            if indices.is_empty() {
                return Unused::All;
            }
            // Components are counted from 1; the tuple's size is not known
            // here, so list the unused ones up to a bound the caller checks.
            Unused::Components((1..=64).filter(|i| !indices.contains(i)).collect())
        }
        Binder::Tuple(names) => Unused::Components(
            names.iter().enumerate().filter(|(_, n)| !mentions(body, n)).map(|(i, _)| i + 1).collect(),
        ),
    }
}

/// Whether every occurrence of `x` in `e` is `x.i`, collecting the `i`s.
fn only_indexed(e: &Expr, x: &Ident, indices: &mut Vec<usize>) -> bool {
    match e {
        Expr::TupleIndex(base, i, _) if matches!(base.as_ref(), Expr::Var(v) if v == x) => {
            indices.push(*i);
            true
        }
        Expr::Var(v) => v != x,
        _ => e.children().into_iter().all(|c| only_indexed(c, x, indices)),
    }
}

/// Whether `e` holds an `Absent` whose option type nothing can fix: `e`
/// has no `Present` and names no variable of the scope or program, so its
/// value's type comes from its literals alone.
fn only_free_absents(e: &Expr, cx: &Cx, locals: &[Local]) -> bool {
    fn walk(e: &Expr, cx: &Cx, locals: &[Local], absent: &mut bool) -> bool {
        match e {
            Expr::Constructor(c, content) => match cx.types.resolve(c) {
                Ok((decl, 0)) if decl.builtin => {
                    *absent = true;
                    true
                }
                Ok((decl, _)) if decl.builtin => false,
                _ => content.as_deref().is_none_or(|e| walk(e, cx, locals, absent)),
            },
            Expr::Var(v) => {
                let name = v.to_string();
                !cx.vars.contains_key(&name) && !cx.globals.contains_key(&name) && !locals.iter().any(|l| l.name == *v)
            }
            _ => e.children().into_iter().all(|c| walk(c, cx, locals, absent)),
        }
    }
    let mut absent = false;
    walk(e, cx, locals, &mut absent) && absent
}

fn mentions(e: &Expr, x: &Ident) -> bool {
    match e {
        Expr::Var(v) => v == x,
        _ => e.children().into_iter().any(|c| mentions(c, x)),
    }
}

/// A call to a polymorphic top-level function whose result is partly
/// unused, generated with its type arguments: `()` for each type variable
/// that only the unused parts of the result mention, which nothing could
/// otherwise determine, and `_` for the others. `None` when `e` is no such
/// call.
fn polymorphic_call(e: &Expr, unused: &Unused, cx: &Cx, locals: &[Local]) -> Option<Result<TokenStream>> {
    let Expr::Call(function, _, _) = e else { return None };
    let Expr::Var(name) = function.as_ref() else { return None };
    let global = cx.global(name, locals)?;
    let (params, result) = global.ty.as_function()?;
    let mut all = Vec::new();
    global.ty.vars(&mut all);
    if all.is_empty() || matches!(unused, Unused::None) {
        return None;
    }
    let mut determined = Vec::new();
    params.iter().for_each(|(_, t)| t.vars(&mut determined));
    match result {
        Type::Tuple(items) => {
            for (i, item) in items.iter().enumerate() {
                if !unused.component(i + 1) {
                    item.vars(&mut determined);
                }
            }
        }
        other if !matches!(unused, Unused::All) => other.vars(&mut determined),
        _ => {}
    }
    if all.iter().all(|v| determined.contains(v)) {
        return None;
    }
    let args = all.iter().map(|v| if determined.contains(v) { quote!(_) } else { quote!(()) });
    cx.pinned.set(Some(quote!(::<#(#args),*>)));
    Some(expr(e, cx, locals))
}

/// A top-level definition used as a value: the constant's value, or the
/// function as a `Func`.
fn global_value(t: &TopDef) -> TokenStream {
    let rt = rt();
    let name = &t.rust_name;
    match t.ty.as_function() {
        None => quote! {
            (match self::#name() {
                ::core::result::Result::Ok(value) => value,
                ::core::result::Result::Err(e) => return ::core::result::Result::Err(e),
            })
        },
        Some(([_], _)) => quote!(#rt::Func::new(self::#name)),
        Some((params, _)) => {
            let names: Vec<Ident> = params.iter().map(|(n, _)| n.clone()).collect();
            let argument = argument_type(params);
            quote!(#rt::Func::new(|(#(#names),*): #argument| self::#name(#(#names),*)))
        }
    }
}

/// Scopes cannot call each other in a cycle, through sub-scopes or `output of`.
fn check_scope_cycles(decls: &[ScopeDecl], blocks: &[ScopeBlock]) -> Result<()> {
    // Each scope's callees, with where the call is written.
    let mut calls: Vec<(String, Vec<(String, proc_macro2::Span)>)> = Vec::new();
    for decl in decls {
        let mut callees: Vec<(String, proc_macro2::Span)> =
            decl.subscopes.iter().map(|s| (s.scope.to_string(), s.name.span())).collect();
        for block in blocks.iter().filter(|b| b.name == decl.name) {
            for def in &block.definitions {
                let mut found = Vec::new();
                if let Some(c) = &def.condition {
                    c.scope_calls(&mut found);
                }
                def.consequence.scope_calls(&mut found);
                callees.extend(found.into_iter().map(|(scope, span)| (scope.to_string(), span)));
            }
            for a in &block.assertions {
                let mut found = Vec::new();
                a.check.scope_calls(&mut found);
                callees.extend(found.into_iter().map(|(scope, span)| (scope.to_string(), span)));
            }
        }
        calls.push((decl.name.to_string(), callees));
    }
    fn visit(
        scope: &str,
        calls: &[(String, Vec<(String, proc_macro2::Span)>)],
        stack: &mut Vec<String>,
        done: &mut Vec<String>,
    ) -> Result<()> {
        if done.iter().any(|d| d == scope) {
            return Ok(());
        }
        stack.push(scope.to_string());
        let callees = calls.iter().find(|(s, _)| s == scope).map(|(_, c)| c.as_slice()).unwrap_or(&[]);
        for (callee, span) in callees {
            if let Some(start) = stack.iter().position(|s| s == callee) {
                // Like Catala, each scope is followed by the scope that uses it.
                let mut names: Vec<&str> = stack[start..].iter().map(|s| s.as_str()).collect();
                names.push(callee);
                names.reverse();
                return Err(Error::new(
                    *span,
                    format!("Cyclic dependency detected between the following scopes: {}", names.join(" → ")),
                ));
            }
            visit(callee, calls, stack, done)?;
        }
        stack.pop();
        done.push(scope.to_string());
        Ok(())
    }
    let mut done = Vec::new();
    for (scope, _) in &calls {
        visit(scope, &calls, &mut Vec::new(), &mut done)?;
    }
    Ok(())
}

fn structure(s: &StructDecl) -> TokenStream {
    let docs = docs_attr(&s.docs);
    let name = &s.name;
    let fields = s.fields.iter().map(|(field, ty)| {
        let ty = rust_type(ty);
        quote!(pub #field: #ty)
    });
    quote! {
        #docs
        #[derive(Clone, Debug, PartialEq)]
        #[allow(non_camel_case_types)]
        pub struct #name { #(#fields,)* }
    }
}

/// Whether Rust's `Equal` and `Compare` apply to values of this type:
/// anything but functions, and tuples, lists and optionals that hold one.
/// Structures and enumerations always implement them; comparing their
/// functions fails at run time, as in Catala, so that `A = A` works on an
/// enumeration with a function in another case.
fn comparable(ty: &Type, types: &Types, seen: &mut Vec<String>) -> bool {
    match ty {
        Type::Function(..) => false,
        Type::Tuple(items) => items.iter().all(|t| comparable(t, types, seen)),
        Type::List(t) | Type::Optional(t) => comparable(t, types, seen),
        Type::Named(name) => {
            let key = name.to_string();
            if seen.contains(&key) || types.structs.contains_key(&key) || types.enums.contains_key(&key) {
                return true;
            }
            seen.push(key.clone());
            types.scope_outputs.get(&key).is_some_and(|outputs| outputs.iter().all(|t| comparable(t, types, seen)))
        }
        _ => true,
    }
}

/// `return Err(UncomparableValues)`: Catala's run-time error on reaching a
/// function while comparing.
fn uncomparable() -> TokenStream {
    let rt = rt();
    quote!(return ::core::result::Result::Err(#rt::Error::UncomparableValues { file: site.file, line: site.line }))
}

/// Whether values of this type can be read from and written as JSON:
/// anything but external types, which are written in Rust by hand.
fn jsonable(ty: &Type, types: &Types, seen: &mut Vec<String>) -> bool {
    match ty {
        Type::Function(params, result) => params.iter().all(|(_, t)| jsonable(t, types, seen)) && jsonable(result, types, seen),
        Type::Tuple(items) => items.iter().all(|t| jsonable(t, types, seen)),
        Type::List(t) | Type::Optional(t) => jsonable(t, types, seen),
        Type::Named(name) => {
            let key = name.to_string();
            if seen.contains(&key) {
                return true;
            }
            seen.push(key.clone());
            if let Some(s) = types.structs.get(&key) {
                !s.external && s.fields.iter().all(|(_, t)| jsonable(t, types, seen))
            } else if let Some(e) = types.enums.get(&key) {
                e.cases.iter().all(|(_, t)| t.as_ref().is_none_or(|t| jsonable(t, types, seen)))
            } else {
                types.scope_outputs.get(&key).is_none_or(|outputs| outputs.iter().all(|t| jsonable(t, types, seen)))
            }
        }
        _ => true,
    }
}

/// Catala's `=` on a structure: field by field.
fn struct_equal(s: &StructDecl, types: &Types) -> TokenStream {
    let rt = rt();
    let name = &s.name;
    let checks = s.fields.iter().map(|(f, t)| {
        if comparable(t, types, &mut Vec::new()) {
            quote!(if !#rt::ops::Equal::equal(&self.#f, &other.#f, site)? {
                return ::core::result::Result::Ok(false);
            })
        } else {
            let fail = uncomparable();
            quote!(#fail;)
        }
    });
    quote! {
        impl #rt::ops::Equal for #name {
            #[allow(unreachable_code)]
            fn equal(&self, other: &Self, site: #rt::ops::Site) -> ::core::result::Result<bool, #rt::Error> {
                #(#checks)*
                ::core::result::Result::Ok(true)
            }
        }
    }
}

/// JSON for a structure: an object of its fields, in declaration order.
fn struct_json(s: &StructDecl) -> TokenStream {
    let names: Vec<&Ident> = s.fields.iter().map(|(f, _)| f).collect();
    let types: Vec<TokenStream> = s.fields.iter().map(|(_, t)| rust_type(t)).collect();
    object_json(&s.name, &s.name.to_string(), &names, &types, &[])
}

/// `FromJson` and `ToJson` for a structure, or a scope's inputs or outputs:
/// `read` are the fields read from JSON (`context` ones are optional),
/// `write` the fields written.
fn object_json(name: &Ident, schema_name: &str, read: &[&Ident], types: &[TokenStream], context: &[&Ident]) -> TokenStream {
    let write = read;
    let rt = rt();
    let keys: Vec<String> = read.iter().map(|f| f.to_string()).collect();
    let reads = read.iter().zip(&keys).map(|(f, k)| {
        if context.contains(f) {
            quote!(#f: #rt::json::context_field(o, #k)?)
        } else {
            quote!(#f: #rt::json::field(o, #k)?)
        }
    });
    let write_keys = write.iter().map(|f| f.to_string());
    let required = read.iter().map(|f| !context.contains(f));
    let what = format!("an object {name}");
    quote! {
        impl #rt::json::FromJson for #name {
            fn from_json(value: &#rt::json::Value) -> ::core::result::Result<Self, #rt::json::JsonError> {
                let o = #rt::json::object(value, #what)?;
                #rt::json::no_other_fields(o, &[#(#keys),*])?;
                ::core::result::Result::Ok(#name { #(#reads,)* })
            }
        }

        impl #rt::json::ToJson for #name {
            fn to_json(&self) -> #rt::json::Value {
                #rt::json::object_of(::std::vec![#((#write_keys, #rt::json::ToJson::to_json(&self.#write)),)*])
            }
        }

        impl #rt::json::JsonSchema for #name {
            fn json_schema(d: &mut #rt::json::Map<::std::string::String, #rt::json::Value>) -> #rt::json::Value {
                #rt::json::schema_ref(#schema_name, d, |d| {
                    #rt::json::object_schema(::std::vec![#((#keys, <#types as #rt::json::JsonSchema>::json_schema(d), #required),)*])
                })
            }
        }
    }
}

/// JSON for an enumeration: `"Case"`, or `{"Case": content}`.
fn enum_json(e: &EnumDecl) -> TokenStream {
    let rt = rt();
    let name = &e.name;
    let enum_name = name.to_string();
    let reads = e.cases.iter().map(|(case, content)| {
        let key = case.to_string();
        match content {
            Some(_) => quote!(#key => #name::#case(#rt::json::case_content(#key, content)?)),
            None => quote!(#key => { #rt::json::no_content(#key, content)?; #name::#case }),
        }
    });
    let writes = e.cases.iter().map(|(case, content)| {
        let key = case.to_string();
        match content {
            Some(_) => quote!(#name::#case(x) => #rt::json::case(#key, ::core::option::Option::Some(#rt::json::ToJson::to_json(x)))),
            None => quote!(#name::#case => #rt::json::case(#key, ::core::option::Option::None)),
        }
    });
    let schemas = e.cases.iter().map(|(case, content)| {
        let key = case.to_string();
        match content {
            Some(t) => {
                let t = rust_type(t);
                quote!((#key, ::core::option::Option::Some(<#t as #rt::json::JsonSchema>::json_schema(d))))
            }
            None => quote!((#key, ::core::option::Option::None)),
        }
    });
    quote! {
        impl #rt::json::FromJson for #name {
            fn from_json(value: &#rt::json::Value) -> ::core::result::Result<Self, #rt::json::JsonError> {
                let (case, content) = #rt::json::read_case(value, #enum_name)?;
                ::core::result::Result::Ok(match case {
                    #(#reads,)*
                    other => return ::core::result::Result::Err(#rt::json::unknown_case(other, #enum_name)),
                })
            }
        }

        impl #rt::json::ToJson for #name {
            fn to_json(&self) -> #rt::json::Value {
                match self {
                    #(#writes,)*
                }
            }
        }

        impl #rt::json::JsonSchema for #name {
            fn json_schema(d: &mut #rt::json::Map<::std::string::String, #rt::json::Value>) -> #rt::json::Value {
                #rt::json::schema_ref(#enum_name, d, |d| #rt::json::enum_schema(::std::vec![#(#schemas,)*]))
            }
        }
    }
}

/// Catala's `=` on an enumeration: the same case, with equal contents.
fn enum_equal(e: &EnumDecl, types: &Types) -> TokenStream {
    let rt = rt();
    let name = &e.name;
    let arms = e.cases.iter().map(|(case, content)| match content {
        Some(t) if !comparable(t, types, &mut Vec::new()) => {
            let fail = uncomparable();
            quote!((#name::#case(_), #name::#case(_)) => #fail)
        }
        Some(_) => quote!((#name::#case(a), #name::#case(b)) => #rt::ops::Equal::equal(a, b, site)),
        None => quote!((#name::#case, #name::#case) => ::core::result::Result::Ok(true)),
    });
    quote! {
        impl #rt::ops::Equal for #name {
            #[allow(unreachable_patterns)]
            fn equal(&self, other: &Self, site: #rt::ops::Site) -> ::core::result::Result<bool, #rt::Error> {
                match (self, other) {
                    #(#arms,)*
                    _ => ::core::result::Result::Ok(false),
                }
            }
        }
    }
}

/// Catala's `<` on a structure: field by field, in declaration order.
fn struct_compare(s: &StructDecl, types: &Types) -> TokenStream {
    let rt = rt();
    let name = &s.name;
    let checks = s.fields.iter().map(|(f, t)| {
        if comparable(t, types, &mut Vec::new()) {
            quote!(match #rt::ops::Compare::compare(&self.#f, &other.#f, site)? {
                ::core::cmp::Ordering::Equal => {}
                different => return ::core::result::Result::Ok(different),
            })
        } else {
            let fail = uncomparable();
            quote!(#fail;)
        }
    });
    quote! {
        impl #rt::ops::Compare for #name {
            #[allow(unreachable_code)]
            fn compare(&self, other: &Self, site: #rt::ops::Site) -> ::core::result::Result<::core::cmp::Ordering, #rt::Error> {
                #(#checks)*
                ::core::result::Result::Ok(::core::cmp::Ordering::Equal)
            }
        }
    }
}

/// Catala's `<` on an enumeration: by case, in declaration order, then by
/// content.
fn enum_compare(e: &EnumDecl, types: &Types) -> TokenStream {
    let rt = rt();
    let name = &e.name;
    let indices = e.cases.iter().enumerate().map(|(i, (case, content))| {
        let i = i as u32;
        match content {
            Some(_) => quote!(#name::#case(_) => #i),
            None => quote!(#name::#case => #i),
        }
    });
    let arms = e.cases.iter().filter_map(|(case, content)| {
        let t = content.as_ref()?;
        Some(if comparable(t, types, &mut Vec::new()) {
            quote!((#name::#case(a), #name::#case(b)) => #rt::ops::Compare::compare(a, b, site))
        } else {
            let fail = uncomparable();
            quote!((#name::#case(_), #name::#case(_)) => #fail)
        })
    });
    quote! {
        impl #rt::ops::Compare for #name {
            #[allow(unreachable_patterns)]
            fn compare(&self, other: &Self, site: #rt::ops::Site) -> ::core::result::Result<::core::cmp::Ordering, #rt::Error> {
                let index = |e: &Self| -> u32 {
                    match e {
                        #(#indices,)*
                    }
                };
                match (self, other) {
                    #(#arms,)*
                    _ => ::core::result::Result::Ok(index(self).cmp(&index(other))),
                }
            }
        }
    }
}

/// `match call { Ok(v) => v, Err(e) => return Err(e) }`. Not `?`: when the
/// call is a whole consequence, `Ok(call?)` trips clippy's
/// `needless_question_mark` in the user's crate.
fn fallible(call: TokenStream, span: proc_macro2::Span) -> TokenStream {
    quote_spanned! {span=>
        (match #call {
            ::core::result::Result::Ok(value) => value,
            ::core::result::Result::Err(e) => return ::core::result::Result::Err(e),
        })
    }
}

/// One definition, with the law text of the block it was written in.
struct Located<'a> {
    def: &'a Def,
    law: String,
}

/// A variable's definition tree, wrapped so that it is false when no rule
/// applies: the default of a `condition`.
fn false_by_default(tree: TokenStream, span: proc_macro2::Span) -> TokenStream {
    let rt = rt();
    let info = quote_spanned! {span=>
        #rt::SourceInfo { label: ::core::option::Option::None, law: "", file: file!(), line: line!() }
    };
    quote!(#rt::Group::new(vec![#rt::Definition::always(#info, "false", || ::core::result::Result::Ok(false))]).with_exceptions(vec![#tree]))
}

/// Something computed in a scope's function, in dependency order.
enum Node<'a> {
    Var(&'a ScopeVar),
    Sub(&'a SubScope, &'a ScopeDecl),
}

impl Node<'_> {
    fn name(&self) -> &Ident {
        match self {
            Node::Var(v) => &v.name,
            Node::Sub(s, _) => &s.name,
        }
    }

    /// The name in messages.
    fn label(&self) -> String {
        match self {
            Node::Var(v) => v.display(),
            Node::Sub(s, _) => s.name.to_string(),
        }
    }
}

fn scope(
    decl: &ScopeDecl,
    blocks: &[&ScopeBlock],
    types: &Types,
    scopes: &HashMap<String, &ScopeDecl>,
    globals: &HashMap<String, &TopDef>,
) -> Result<TokenStream> {
    let rt = rt();
    let vars: HashMap<String, &ScopeVar> = decl.vars.iter().map(|v| (v.name.to_string(), v)).collect();
    let subs: HashMap<String, (&SubScope, &ScopeDecl)> =
        decl.subscopes.iter().map(|s| (s.name.to_string(), (s, scopes[&s.scope.to_string()]))).collect();
    let rounding = scope_rounding(blocks)?;
    let cx = Cx { vars: &vars, types, scopes, subs: &subs, globals, rounding, pinned: Default::default(), unit_absent: Default::default() };

    // Definitions grouped by variable, in source order. Inputs of a
    // sub-scope `s` are grouped under `s.x`.
    let mut by_var: BTreeMap<String, Vec<Located>> = BTreeMap::new();
    let mut by_sub: BTreeMap<String, BTreeMap<String, Vec<Located>>> = BTreeMap::new();
    for block in blocks {
        let law = block.docs.join("\n");
        for def in &block.definitions {
            let var = match &def.subscope {
                Some(sub) => {
                    let Some((_, callee)) = subs.get(&sub.to_string()) else {
                        return Err(Error::new(sub.span(), format!("scope `{}` has no sub-scope `{sub}`", decl.name)));
                    };
                    let var = callee.settable(&def.variable).or_else(|| callee.vars.iter().find(|v| *v.field() == def.variable));
                    let Some(var) = var else {
                        return Err(Error::new(
                            def.variable.span(),
                            format!("scope `{}` has no variable `{}`", callee.name, def.variable),
                        ));
                    };
                    if !var.is_settable() {
                        let mut err = Error::new(
                            def.variable.span(),
                            "Invalid assignment to a subscope variable that is not tagged as input or context.",
                        );
                        err.combine(Error::new(var.name.span(), format!("`{}` is declared here", var.field())));
                        return Err(err);
                    }
                    var
                }
                None => {
                    let Some(var) = vars.get(&def.variable.to_string()) else {
                        return Err(Error::new(
                            def.variable.span(),
                            format!("scope `{}` has no variable `{}`", decl.name, def.variable),
                        ));
                    };
                    if var.kind == VarKind::Input {
                        return Err(Error::new(
                            def.variable.span(),
                            format!("`{}` is an input of scope `{}` and cannot be defined inside it", var.display(), decl.name),
                        ));
                    }
                    var
                }
            };
            check_params(var, def)?;
            // A condition can also be given by `definition c equals e`, as
            // Catala's tests/scope/good/subscope_function_arg_not_defined2 does.
            let located = Located { def, law: law.clone() };
            match &def.subscope {
                Some(sub) => by_sub.entry(sub.to_string()).or_default().entry(def.variable.to_string()).or_default().push(located),
                None => by_var.entry(def.variable.to_string()).or_default().push(located),
            }
        }
    }

    // Every input a sub-scope requires has a definition.
    for (sub, callee) in subs.values() {
        for var in callee.vars.iter().filter(|v| v.is_required()) {
            if !by_sub.get(&sub.name.to_string()).is_some_and(|defs| defs.contains_key(&var.field().to_string())) {
                let mut err = Error::new(
                    sub.name.span(),
                    format!(
                        "This subscope variable is a mandatory input but no definition was provided: `definition {}.{} equals ...`",
                        sub.name, var.field()
                    ),
                );
                err.combine(Error::new(var.name.span(), format!("input `{}` of scope `{}` is declared here", var.field(), callee.name)));
                return Err(err);
            }
        }
    }

    let reads_of = |defs: &[Located]| -> Vec<String> {
        let mut reads = Vec::new();
        for l in defs {
            l.def.reads(&mut reads);
        }
        reads.into_iter().map(|r| r.to_string()).collect()
    };
    let mut reads_anywhere: Vec<String> = Vec::new();
    for defs in by_var.values().chain(by_sub.values().flat_map(|m| m.values())) {
        reads_anywhere.extend(reads_of(defs));
    }
    let assertions: Vec<&Assertion> = blocks.iter().flat_map(|b| b.assertions.iter()).collect();
    for a in &assertions {
        let mut reads = Vec::new();
        a.check.free_variables(&mut Vec::new(), &mut reads);
        reads_anywhere.extend(reads.into_iter().map(|r| r.to_string()));
    }

    // Variables computed inside the scope. A variable with no definition is
    // computed when it is an output or something reads it: as in Catala,
    // computing it is then an error (`NoDefinitionApplies`) unless it is a
    // context variable the caller supplies or a condition (false by
    // default). Catala only warns about it at compile time, and runs the
    // program's other scopes. An internal variable that nothing reads is
    // not computed. Sub-scopes are always called, as Catala does.
    let mut computed: Vec<Node> = Vec::new();
    for var in decl.vars.iter().filter(|v| v.kind != VarKind::Input) {
        let name = var.name.to_string();
        let defined = by_var.contains_key(&name);
        if defined || var.context || var.condition || var.kind == VarKind::Output || reads_anywhere.contains(&name) {
            computed.push(Node::Var(var));
        }
    }
    for sub in &decl.subscopes {
        let (_, callee) = subs[&sub.name.to_string()];
        computed.push(Node::Sub(sub, callee));
    }

    // What each computed node reads, among the computed nodes.
    let mut deps: HashMap<String, Vec<String>> = HashMap::new();
    for node in &computed {
        let reads = match node {
            Node::Var(v) => by_var.get(&v.name.to_string()).map(|d| reads_of(d)).unwrap_or_default(),
            Node::Sub(s, _) => {
                let mut reads = Vec::new();
                for (var, defs) in by_sub.get(&s.name.to_string()).into_iter().flatten() {
                    let mut idents = Vec::new();
                    for l in defs {
                        l.def.reads(&mut idents);
                    }
                    if let Some(own) = idents.iter().find(|i| ***i == s.name) {
                        return Err(Error::new(
                            own.span(),
                            format!(
                                "The subscope {} is used in the definition of its own input {}.{} (Catala doesn't support recursion).",
                                s.name, s.name, var
                            ),
                        ));
                    }
                    reads.extend(idents.into_iter().map(|i| i.to_string()));
                }
                reads
            }
        };
        let mut names: Vec<String> = Vec::new();
        for r in reads {
            if computed.iter().any(|n| *n.name() == r) && !names.contains(&r) {
                names.push(r);
            }
        }
        deps.insert(node.name().to_string(), names);
    }
    for (var, defs) in &by_var {
        for l in defs {
            let mut reads = Vec::new();
            l.def.reads(&mut reads);
            if let Some(own) = reads.iter().find(|r| r.to_string() == *var) {
                return Err(Error::new(
                    own.span(),
                    format!("The variable {var} is used in one of its definitions (Catala doesn't support recursion)."),
                ));
            }
        }
    }
    let order = evaluation_order(decl, computed, &deps)?;

    let in_name = format_ident!("{}In", decl.name);
    let out_name = format_ident!("{}Out", decl.name);
    let fn_name = snake_case(&decl.name);
    let in_fields = decl.vars.iter().filter(|v| v.is_settable()).map(|v| {
        let name = v.field();
        let ty = in_type(v);
        quote!(pub #name: #ty)
    });
    let mut out_fields: Vec<TokenStream> = decl
        .vars
        .iter()
        .filter(|v| v.is_output())
        .map(|v| {
            let name = v.field();
            let ty = rust_type(&v.ty);
            quote!(pub #name: #ty)
        })
        .collect();
    out_fields.extend(decl.subscopes.iter().filter(|s| s.output).map(|s| {
        let name = &s.name;
        let ty = rust_type(&Type::Named(s.scope.clone()));
        quote!(pub #name: #ty)
    }));
    let input_bindings = decl.vars.iter().filter(|v| v.kind == VarKind::Input).map(|v| {
        let name = &v.name;
        let field = v.field();
        let ty = rust_type(&v.ty);
        quote!(let #name: &#ty = &input.#field;)
    });
    let mut computations = Vec::new();
    for node in &order {
        let var = match node {
            Node::Var(var) => var,
            Node::Sub(sub, callee) => {
                computations.push(subscope_call(sub, callee, by_sub.get(&sub.name.to_string()), &cx)?);
                continue;
            }
        };
        let name = &var.name;
        let field = var.field();
        let key = name.to_string();
        let name_str = var.display();
        let ty = rust_type(&var.ty);
        if var.ty.as_function().is_some() {
            let value = function_value(var, by_var.get(&key).map(|d| d.as_slice()), &cx)?;
            computations.push(quote! { let #name: #ty = #value; });
            continue;
        }
        let defined = match by_var.get(&key) {
            Some(defs) => {
                let mut tree = definition_tree(&name_str, defs, &cx, &[])?;
                if var.condition {
                    tree = false_by_default(tree, var.name.span());
                }
                quote!(#rt::resolve(#name_str, &#tree)?)
            }
            None if var.condition => quote!(false),
            None => quote!(return ::core::result::Result::Err(#rt::Error::NoDefinitionApplies { variable: #name_str })),
        };
        let value = if var.context {
            quote!(match &input.#field {
                ::core::option::Option::Some(value) => value.clone(),
                ::core::option::Option::None => #defined,
            })
        } else {
            defined
        };
        computations.push(quote! { let #name: #ty = #value; });
    }
    let mut outputs: Vec<TokenStream> = decl
        .vars
        .iter()
        .filter(|v| v.is_output())
        .map(|v| {
            let name = &v.name;
            let field = v.field();
            // Inputs are bound by reference.
            if v.kind == VarKind::Input {
                quote!(#field: #name.clone())
            } else {
                quote!(#field: #name)
            }
        })
        .collect();
    outputs.extend(decl.subscopes.iter().filter(|s| s.output).map(|s| {
        let name = &s.name;
        quote!(#name)
    }));

    // Assertions, in source order, once every variable is computed.
    let checks = assertions.iter().map(|a| assertion_check(a, &cx, &[])).collect::<Result<Vec<_>>>()?;

    let mut fn_docs = decl.docs.clone();
    for block in blocks {
        if !block.docs.is_empty() {
            if !fn_docs.is_empty() {
                fn_docs.push(String::new());
            }
            fn_docs.extend(block.docs.iter().cloned());
        }
    }
    let fn_docs = docs_attr(&fn_docs);
    let in_doc = format!(" Inputs of scope `{}`. A `context` variable is `None` unless the caller overrides it.", decl.name);
    let out_doc = format!(" Outputs of scope `{}`.", decl.name);
    let alias_doc = format!(" The result of scope `{}`, as Catala names its type.", decl.name);
    let scope_name = &decl.name;
    let out_equal = if comparable(&Type::Named(decl.name.clone()), types, &mut Vec::new()) {
        let fields = decl.vars.iter().filter(|v| v.is_output()).map(|v| v.field()).chain(decl.subscopes.iter().filter(|s| s.output).map(|s| &s.name));
        quote! {
            impl #rt::ops::Equal for #out_name {
                fn equal(&self, other: &Self, site: #rt::ops::Site) -> ::core::result::Result<bool, #rt::Error> {
                    #(if !#rt::ops::Equal::equal(&self.#fields, &other.#fields, site)? {
                        return ::core::result::Result::Ok(false);
                    })*
                    ::core::result::Result::Ok(true)
                }
            }
        }
    } else {
        TokenStream::new()
    };

    let in_vars: Vec<&Ident> = decl.vars.iter().filter(|v| v.is_settable()).map(|v| v.field()).collect();
    let context_vars: Vec<&Ident> = decl.vars.iter().filter(|v| v.is_settable() && v.context).map(|v| v.field()).collect();
    let in_jsonable = decl.vars.iter().filter(|v| v.is_settable()).all(|v| jsonable(&v.ty, types, &mut Vec::new()));
    let in_types: Vec<TokenStream> = decl.vars.iter().filter(|v| v.is_settable()).map(|v| rust_type(&v.ty)).collect();
    let in_json = if in_jsonable {
        object_json(&in_name, &format!("{}_in", decl.name), &in_vars, &in_types, &context_vars)
    } else {
        TokenStream::new()
    };
    let out_vars: Vec<&Ident> = decl
        .vars
        .iter()
        .filter(|v| v.is_output())
        .map(|v| v.field())
        .chain(decl.subscopes.iter().filter(|s| s.output).map(|s| &s.name))
        .collect();
    let out_json = if jsonable(&Type::Named(decl.name.clone()), types, &mut Vec::new()) {
        let out_types: Vec<TokenStream> = decl
            .vars
            .iter()
            .filter(|v| v.is_output())
            .map(|v| rust_type(&v.ty))
            .chain(decl.subscopes.iter().filter(|s| s.output).map(|s| rust_type(&Type::Named(s.scope.clone()))))
            .collect();
        object_json(&out_name, &decl.name.to_string(), &out_vars, &out_types, &[])
    } else {
        TokenStream::new()
    };
    Ok(quote! {
        #[doc = #in_doc]
        #[derive(Clone, Debug, PartialEq)]
        #[allow(non_camel_case_types, non_snake_case)]
        pub struct #in_name { #(#in_fields,)* }

        #[doc = #out_doc]
        #[derive(Clone, Debug, PartialEq)]
        #[allow(non_camel_case_types, non_snake_case)]
        pub struct #out_name { #(#out_fields,)* }

        #[doc = #alias_doc]
        #[allow(non_camel_case_types)]
        pub type #scope_name = #out_name;

        #in_json
        #out_json
        #out_equal

        #fn_docs
        #[allow(unused_variables, unreachable_code, unreachable_patterns, non_snake_case, clippy::redundant_clone, clippy::diverging_sub_expression, clippy::disallowed_names, clippy::question_mark)]
        pub fn #fn_name(input: &#in_name) -> ::core::result::Result<#out_name, #rt::Error> {
            #(#input_bindings)*
            #(#computations)*
            #(#checks)*
            ::core::result::Result::Ok(#out_name { #(#outputs,)* })
        }
    })
}

/// The scope's rounding mode for dates: at most one `date round ...` across
/// all its blocks, as Catala requires.
fn scope_rounding(blocks: &[&ScopeBlock]) -> Result<Option<Rounding>> {
    let mut all = blocks.iter().flat_map(|b| b.rounding.iter());
    let first = all.next();
    if let (Some((_, first)), Some((_, second))) = (first, all.next()) {
        let mut err = Error::new(*first, "You cannot set multiple date rounding modes.");
        err.combine(Error::new(*second, "another rounding mode is set here"));
        return Err(err);
    }
    Ok(first.map(|(mode, _)| *mode))
}

/// A function variable of the scope: a closure that evaluates the variable's
/// definitions for its argument. A `context` function first asks the
/// caller's function, which returns `None` where none of the caller's
/// definitions applies.
fn function_value(var: &ScopeVar, defs: Option<&[Located]>, cx: &Cx) -> Result<TokenStream> {
    let rt = rt();
    let field = var.field();
    let name_str = var.display();
    let (params, result) = var.ty.as_function().unwrap();
    let names: Vec<Ident> = params.iter().map(|(n, _)| n.clone()).collect();
    let (pattern, argument) = param_pattern(&names);
    let argument_ty = argument_type(params);
    let result_ty = rust_type(result);
    let body = match defs {
        Some(defs) => {
            let mut tree = definition_tree(&name_str, defs, cx, &param_locals(&var.ty))?;
            if var.condition {
                tree = false_by_default(tree, var.name.span());
            }
            quote!(#rt::resolve(#name_str, &#tree))
        }
        None if var.condition => quote!(::core::result::Result::Ok(false)),
        None => quote!(::core::result::Result::Err(#rt::Error::NoDefinitionApplies { variable: #name_str })),
    };
    let captures = defs.map(|d| captures(d, cx)).unwrap_or_default();
    let (overridden, ask_caller) = if var.context {
        (
            quote!(let caller = input.#field.clone();),
            quote! {
                if let ::core::option::Option::Some(caller) = &caller {
                    if let ::core::option::Option::Some(value) = caller.call(#argument)? {
                        return ::core::result::Result::Ok(value);
                    }
                }
            },
        )
    } else {
        (quote!(), quote!())
    };
    Ok(quote! {{
        #captures
        #overridden
        #rt::Func::new(move |#pattern: #argument_ty| -> ::core::result::Result<#result_ty, #rt::Error> {
            #ask_caller
            #body
        })
    }})
}

/// `let sub: Callee = callee(&CalleeIn { ... })?;`, with each input from the
/// caller's `definition sub.x ...`.
fn subscope_call(sub: &SubScope, callee: &ScopeDecl, defs: Option<&BTreeMap<String, Vec<Located>>>, cx: &Cx) -> Result<TokenStream> {
    let rt = rt();
    let mut fields = Vec::new();
    for var in callee.vars.iter().filter(|v| v.is_settable()) {
        let name = var.field();
        let qualified = format!("{}.{}", sub.name, name);
        let value = match defs.and_then(|d| d.get(&name.to_string())) {
            None if var.context => quote!(::core::option::Option::None),
            // Required inputs were checked above: this is an input condition.
            None if var.ty.as_function().is_some() => quote!(#rt::Func::new(|_| ::core::result::Result::Ok(false))),
            None => quote!(false),
            Some(defs) if var.ty.as_function().is_some() => {
                let (params, result) = var.ty.as_function().unwrap();
                // The names as the caller writes them: the callee's may come
                // from another module, and Rust's hygiene tells them apart.
                let names: Vec<Ident> = defs[0].def.params.clone().unwrap_or_else(|| params.iter().map(|(n, _)| n.clone()).collect());
                let (pattern, _) = param_pattern(&names);
                let argument_ty = argument_type(params);
                let result_ty = rust_type(result);
                let mut tree = definition_tree(&qualified, defs, cx, &param_locals(&var.ty))?;
                let captures = captures(defs, cx);
                let (body, result_ty) = if var.context {
                    (quote!(#rt::resolve_optional(#qualified, &#tree)), quote!(::core::option::Option<#result_ty>))
                } else {
                    if var.condition {
                        tree = false_by_default(tree, var.name.span());
                    }
                    (quote!(#rt::resolve(#qualified, &#tree)), result_ty)
                };
                let function = quote! {{
                    #captures
                    #rt::Func::new(move |#pattern: #argument_ty| -> ::core::result::Result<#result_ty, #rt::Error> { #body })
                }};
                if var.context {
                    quote!(::core::option::Option::Some(#function))
                } else {
                    function
                }
            }
            Some(defs) => {
                let tree = definition_tree(&qualified, defs, cx, &[])?;
                if var.context {
                    // The callee's own definitions apply when none of the caller's does.
                    quote!(#rt::resolve_optional(#qualified, &#tree)?)
                } else if var.condition {
                    let tree = false_by_default(tree, var.name.span());
                    quote!(#rt::resolve(#qualified, &#tree)?)
                } else {
                    quote!(#rt::resolve(#qualified, &#tree)?)
                }
            }
        };
        fields.push(quote!(#name: #value));
    }
    let name = &sub.name;
    let ty = &callee.name;
    let in_name = format_ident!("{}In", callee.name);
    let fn_name = snake_case(&callee.name);
    Ok(quote! {
        let #name: #ty = self::#fn_name(&#in_name { #(#fields,)* })?;
    })
}

/// Computed nodes ordered so that each comes after the ones it reads.
fn evaluation_order<'a>(decl: &ScopeDecl, computed: Vec<Node<'a>>, deps: &HashMap<String, Vec<String>>) -> Result<Vec<Node<'a>>> {
    let mut order: Vec<Node> = Vec::new();
    let mut remaining = computed;
    while !remaining.is_empty() {
        let ready = remaining
            .iter()
            .position(|n| deps[&n.name().to_string()].iter().all(|d| order.iter().any(|o| *o.name() == *d)));
        match ready {
            Some(i) => order.push(remaining.remove(i)),
            None => {
                let names: Vec<String> = remaining.iter().map(|n| format!("`{}`", n.label())).collect();
                return Err(Error::new(
                    remaining[0].name().span(),
                    format!("in scope `{}`, these variables depend on each other in a cycle: {}", decl.name, names.join(", ")),
                ));
            }
        }
    }
    Ok(order)
}

/// A group of definitions at one level of a variable's exception tree.
#[derive(Clone, PartialEq, Eq, Debug)]
enum GroupId {
    /// Unlabelled definitions that are not exceptions.
    Base,
    /// Definitions with this label.
    Label(String),
    /// Unlabelled exceptions to this group.
    ExceptionsTo(Box<GroupId>),
}

/// What a definition's `exception` clause points to.
fn target_of(l: &Located) -> Option<GroupId> {
    l.def.exception.as_ref().map(|e| match &e.label {
        Some(label) => GroupId::Label(label.to_string()),
        None => GroupId::Base,
    })
}

fn group_of(l: &Located) -> GroupId {
    match (&l.def.label, target_of(l)) {
        (Some(label), _) => GroupId::Label(label.to_string()),
        (None, None) => GroupId::Base,
        (None, Some(target)) => GroupId::ExceptionsTo(Box::new(target)),
    }
}

/// The `Group` tree for one variable, after checking its labels and exceptions
/// the way Catala does.
fn definition_tree(variable: &str, defs: &[Located], cx: &Cx, locals: &[Local]) -> Result<TokenStream> {
    let rt = rt();

    // Groups in order of first appearance, with their definitions and parent.
    let mut groups: Vec<(GroupId, Vec<&Located>, Option<GroupId>)> = Vec::new();
    for l in defs {
        let id = group_of(l);
        let parent = target_of(l);
        match groups.iter_mut().find(|(g, ..)| *g == id) {
            Some((_, members, existing_parent)) => {
                if *existing_parent != parent {
                    let label = l.def.label.as_ref().unwrap();
                    return Err(Error::new(
                        label.span(),
                        format!("definitions labelled `{label}` must all be exceptions to the same label"),
                    ));
                }
                members.push(l);
            }
            None => groups.push((id, vec![l], parent)),
        }
    }

    // Every exception points to a group of this variable.
    for l in defs {
        let Some(exception) = &l.def.exception else { continue };
        match &exception.label {
            Some(target) => {
                if l.def.label.as_ref() == Some(target) {
                    return Err(Error::new(target.span(), "a definition cannot be an exception to itself"));
                }
                let id = GroupId::Label(target.to_string());
                if !groups.iter().any(|(g, ..)| *g == id) {
                    return Err(Error::new(
                        target.span(),
                        format!("unknown label for the variable `{variable}`: `{target}`"),
                    ));
                }
            }
            None => {
                let base = groups.iter().find(|(g, ..)| *g == GroupId::Base).map(|(_, m, _)| m.len()).unwrap_or(0);
                if base == 0 {
                    return Err(Error::new(
                        exception.span,
                        format!("this exception has no unlabelled definition of `{variable}` to apply to"),
                    ));
                }
                if base > 1 {
                    return Err(Error::new(
                        exception.span,
                        format!(
                            "this exception could apply to any of the {base} unlabelled definitions of `{variable}`; use labels to say which"
                        ),
                    ));
                }
            }
        }
    }

    // Labels must not form a cycle of exceptions.
    for (start, members, _) in &groups {
        let GroupId::Label(_) = start else { continue };
        let mut path = vec![start.clone()];
        let mut current = start.clone();
        while let Some((_, _, Some(parent))) = groups.iter().find(|(g, ..)| *g == current) {
            if path.contains(parent) {
                path.push(parent.clone());
                let names: Vec<String> = path
                    .iter()
                    .map(|g| match g {
                        GroupId::Label(l) => l.clone(),
                        _ => "?".into(),
                    })
                    .collect();
                return Err(Error::new(
                    members[0].def.label.as_ref().unwrap().span(),
                    format!("exceptions to `{variable}` form a cycle: {}", names.join(" → ")),
                ));
            }
            path.push(parent.clone());
            current = parent.clone();
        }
    }

    let definition = |l: &Located| -> Result<TokenStream> {
        let label = match &l.def.label {
            Some(label) => {
                let s = label.to_string();
                quote!(::core::option::Option::Some(#s))
            }
            None => quote!(::core::option::Option::None),
        };
        let law = &l.law;
        let info = quote_spanned! {l.def.span=>
            #rt::SourceInfo { label: #label, law: #law, file: file!(), line: line!() }
        };
        let consequence = expr(&l.def.consequence, cx, locals)?;
        let key = consequence.to_string();
        Ok(match &l.def.condition {
            Some(condition) => {
                let condition = expr(condition, cx, locals)?;
                quote!(#rt::Definition::new(#info, #key, || ::core::result::Result::Ok(#condition), || ::core::result::Result::Ok(#consequence)))
            }
            None => quote!(#rt::Definition::always(#info, #key, || ::core::result::Result::Ok(#consequence))),
        })
    };

    fn build(
        parent: Option<&GroupId>,
        groups: &[(GroupId, Vec<&Located>, Option<GroupId>)],
        definition: &dyn Fn(&Located) -> Result<TokenStream>,
    ) -> Result<Vec<TokenStream>> {
        let rt = self::rt();
        let mut out = Vec::new();
        for (id, members, group_parent) in groups {
            // `ExceptionsTo` groups hang under their target; others under their `exception` target.
            let actual_parent = match id {
                GroupId::ExceptionsTo(target) => Some(target.as_ref()),
                _ => group_parent.as_ref(),
            };
            if actual_parent != parent {
                continue;
            }
            let own = members.iter().map(|l| definition(l)).collect::<Result<Vec<_>>>()?;
            let children = build(Some(id), groups, definition)?;
            out.push(quote!(#rt::Group::new(vec![#(#own),*]).with_exceptions(vec![#(#children),*])));
        }
        Ok(out)
    }

    let mut roots = build(None, &groups, &definition)?;
    Ok(match roots.len() {
        1 => roots.pop().unwrap(),
        _ => quote!(#rt::Group::new(vec![]).with_exceptions(vec![#(#roots),*])),
    })
}

fn expr(e: &Expr, cx: &Cx, locals: &[Local]) -> Result<TokenStream> {
    let rt = rt();
    Ok(match e {
        Expr::Integer(text, span) => quote_spanned!(*span=> #rt::lit::integer(#text)),
        Expr::Decimal(text, span) => quote_spanned!(*span=> #rt::lit::decimal(#text)),
        Expr::Percent(text, span) => quote_spanned!(*span=> #rt::lit::percent(#text)),
        Expr::Money(cents, span) => quote_spanned!(*span=> #rt::lit::money_cents(#cents)),
        Expr::Bool(b, span) => quote_spanned!(*span=> #b),
        Expr::Date(year, month, day, span) => {
            let (year, month, day) = (year.to_string(), month.to_string(), day.to_string());
            quote_spanned!(*span=> #rt::lit::date(#year, #month, #day))
        }
        Expr::Duration([years, months, days], span) => quote_spanned!(*span=> #rt::lit::duration(#years, #months, #days)),
        Expr::Builtin(module, function) => {
            return Err(Error::new(
                function.span(),
                format!("`{module}.{function}` is a function: call it with `{module}.{function} of ...`"),
            ))
        }
        Expr::Var(_) | Expr::Field(..) if path(e).is_some() && cx.global(path(e).unwrap().0, locals).is_some() => {
            let (root, fields) = path(e).unwrap();
            let value = global_value(cx.global(root, locals).unwrap());
            if fields.is_empty() {
                value
            } else {
                quote!((#value) #(.#fields)* .clone())
            }
        }
        Expr::Var(_) | Expr::Field(..) if path(e).is_some() => {
            let (root, fields) = path(e).unwrap();
            if !locals.iter().any(|l| l.name == *root) && !cx.vars.contains_key(&root.to_string()) {
                match cx.subs.get(&root.to_string()) {
                    Some((_, callee)) => {
                        if let Some(field) = fields.first() {
                            check_output(callee, field)?;
                        }
                    }
                    None => return Err(Error::new(root.span(), format!("unknown variable `{root}`"))),
                }
            }
            let untyped = fields.is_empty() && locals.iter().rev().find(|l| l.name == *root).is_some_and(|l| l.ty.is_none());
            if untyped {
                // `x.clone()` can't be resolved before Rust knows `x`'s
                // type, as for `among []`, but `Clone::clone(&x)` can.
                quote!(::core::clone::Clone::clone(&#root))
            } else {
                quote!(#root #(.#fields)* .clone())
            }
        }
        Expr::Var(_) => unreachable!(),
        // Lowered by `states::lower`.
        Expr::State(..) => unreachable!(),
        Expr::AsStruct(base, name) => {
            if !cx.types.structs.contains_key(&name.to_string()) {
                return Err(Error::new(name.span(), format!("`{name}` is not a structure")));
            }
            let base = expr(base, cx, locals)?;
            let value = Ident::new("value", proc_macro2::Span::mixed_site());
            quote_spanned!(name.span()=> { let #value: #name = #base; #value })
        }
        Expr::Replace(base, fields, span) => {
            let base = expr(base, cx, locals)?;
            let value = Ident::new("value", proc_macro2::Span::mixed_site());
            let mut seen: Vec<String> = Vec::new();
            let mut sets = Vec::new();
            for (field, e) in fields {
                if seen.contains(&field.to_string()) {
                    return Err(Error::new(field.span(), format!("field `{field}` is replaced twice")));
                }
                seen.push(field.to_string());
                let e = expr(e, cx, locals)?;
                sets.push(quote_spanned!(field.span()=> #value.#field = #e;));
            }
            quote_spanned!(*span=> { let mut #value = #base; #(#sets)* #value })
        }
        Expr::Field(base, field) => {
            if let Expr::ScopeCall(scope, ..) = base.as_ref() {
                if let Some(callee) = cx.scopes.get(&scope.to_string()) {
                    check_output(callee, field)?;
                }
            }
            let base = expr(base, cx, locals)?;
            quote!((#base).#field)
        }
        Expr::Let(binder, value, body) => {
            let ty = cx.types.static_type(value, cx.vars, locals);
            let unused = unused_components(binder, body);
            let unconstrained = matches!(unused, Unused::All) && ty.is_none() && only_free_absents(value, cx, locals);
            cx.unit_absent.set(unconstrained);
            let value = match polymorphic_call(value, &unused, cx, locals) {
                Some(call) => call,
                None => expr(value, cx, locals),
            };
            cx.unit_absent.set(false);
            let value = value?;
            let mut inner = locals.to_vec();
            inner.extend(binder_locals(binder, ty));
            let body = expr(body, cx, &inner)?;
            let pattern = binder_pattern(binder);
            quote!({ let #pattern = #value; #body })
        }
        Expr::List(items, span) => {
            if items.is_empty() && matches!(crate::infer::pin(e), Some(crate::infer::Pin::Unit)) {
                return Ok(quote_spanned!(*span=> ::std::vec::Vec::<()>::new()));
            }
            let items = items.iter().map(|e| expr(e, cx, locals)).collect::<Result<Vec<_>>>()?;
            quote_spanned!(*span=> ::std::vec![#(#items),*])
        }
        Expr::ListOp(op, span) => list_op(op, *span, cx, locals)?,
        Expr::StructLit(name, fields) => {
            let values = fields.iter().map(|(_, e)| expr(e, cx, locals)).collect::<Result<Vec<_>>>()?;
            let names = fields.iter().map(|(f, _)| f);
            let path = crate::builtins::type_path(&name.to_string()).unwrap_or_else(|| quote!(#name));
            quote!(#path { #(#names: #values,)* })
        }
        Expr::ScopeCall(scope, args, span) => scope_call(scope, args, *span, cx, locals)?,
        Expr::Neg(inner, span) => {
            let inner = expr(inner, cx, locals)?;
            quote_spanned!(*span=> (-&(#inner)))
        }
        Expr::Not(inner, span) => {
            let inner = expr(inner, cx, locals)?;
            quote_spanned!(*span=> (!(#inner)))
        }
        Expr::Binary(op, a, b, span) => {
            let a = expr(a, cx, locals)?;
            let b = expr(b, cx, locals)?;
            let function = match op {
                BinOp::And => return Ok(quote_spanned!(*span=> ((#a) && (#b)))),
                BinOp::Or => return Ok(quote_spanned!(*span=> ((#a) || (#b)))),
                BinOp::Xor => return Ok(quote_spanned!(*span=> (::core::convert::identity::<bool>(#a) != ::core::convert::identity::<bool>(#b)))),
                BinOp::Add => quote!(add),
                BinOp::Sub => quote!(sub),
                BinOp::Mul => quote!(mul),
                BinOp::Div => quote!(div),
                BinOp::Eq => quote!(eq),
                BinOp::Ne => quote!(ne),
                BinOp::Lt => quote!(lt),
                BinOp::Le => quote!(le),
                BinOp::Gt => quote!(gt),
                BinOp::Ge => quote!(ge),
            };
            let site = cx.site(*span);
            // Every token spanned at the operator, so that a type error
            // points at it alone.
            let function = quote_spanned!(*span=> ::rustala::runtime::ops::#function);
            fallible(quote_spanned!(*span=> #function(&(#a), &(#b), #site)), *span)
        }
        Expr::If(c, a, b) => {
            let c = expr(c, cx, locals)?;
            let a = expr(a, cx, locals)?;
            let b = expr(b, cx, locals)?;
            quote!((if #c { #a } else { #b }))
        }
        Expr::Tuple(items, span) => {
            let items = items.iter().map(|e| expr(e, cx, locals)).collect::<Result<Vec<_>>>()?;
            quote_spanned!(*span=> (#(#items),*))
        }
        Expr::TupleIndex(base, index, span) => {
            let others = Unused::AllBut(*index);
            let base = match polymorphic_call(base, &others, cx, locals) {
                Some(call) => call?,
                None => expr(base, cx, locals)?,
            };
            let index = syn::Index { index: (*index - 1) as u32, span: *span };
            quote!((#base).#index)
        }
        Expr::Constructor(c, content) => {
            let (decl, index) = cx.types.resolve(c)?;
            let enumeration = enums::path(decl);
            let (case, payload) = &decl.cases[index];
            let case = Ident::new(&case.to_string(), c.case.span());
            if decl.builtin {
                return match (index, content) {
                    (0, None) if cx.unit_absent.get() || matches!(crate::infer::pin(e), Some(crate::infer::Pin::Unit)) => Ok(quote_spanned!(c.case.span()=> ::core::option::Option::<()>::None)),
                    (0, None) => Ok(quote_spanned!(c.case.span()=> ::core::option::Option::None)),
                    (0, Some(_)) => Err(Error::new(c.case.span(), "the constructor Absent has no content")),
                    (_, Some(content)) => {
                        let content = expr(content, cx, locals)?;
                        Ok(quote_spanned!(c.case.span()=> ::core::option::Option::Some(#content)))
                    }
                    (_, None) => Err(Error::new(c.case.span(), "the constructor Present needs content: `Present content ...`")),
                };
            }
            match (content, payload) {
                (None, None) => quote!(#enumeration::#case),
                (Some(content), Some(_)) => {
                    let content = expr(content, cx, locals)?;
                    quote!(#enumeration::#case(#content))
                }
                (Some(_), None) => {
                    return Err(Error::new(c.case.span(), format!("the constructor {case} of {enumeration} has no content")))
                }
                (None, Some(ty)) => {
                    return Err(Error::new(
                        c.case.span(),
                        format!("the constructor {case} of {enumeration} needs content of type {ty}: `{case} content ...`"),
                    ))
                }
            }
        }
        Expr::Match(scrutinee, arms, span) => {
            let checked = enums::check_match(cx.types, arms, *span)?;
            let ty = cx.types.static_type(scrutinee, cx.vars, locals);
            enums::check_scrutinee(ty.clone(), checked.enumeration, scrutinee_span(scrutinee).unwrap_or(*span))?;
            let scrutinee = expr(scrutinee, cx, locals)?;
            let mut out = Vec::new();
            for (arm, alternatives) in arms.iter().zip(&checked.arms) {
                if alternatives.is_empty() {
                    let body = expr(&arm.body, cx, locals)?;
                    out.push(quote!(_ => #body));
                    continue;
                }
                let mut inner = locals.to_vec();
                inner.extend(typed_locals(&alternatives[0], ty.as_ref()));
                let body = expr(&arm.body, cx, &inner)?;
                let units = alternatives[0].unit_bindings();
                let patterns = alternatives.iter().map(|a| a.tokens());
                out.push(quote!(#(#patterns)|* => { #units #body }));
            }
            quote!((match #scrutinee { #(#out,)* }))
        }
        Expr::TestPattern(scrutinee, patterns, condition, span) => {
            let alternatives = enums::resolve_alternatives(cx.types, patterns, None)?;
            let ty = cx.types.static_type(scrutinee, cx.vars, locals);
            enums::check_scrutinee(ty.clone(), alternatives[0].decl, scrutinee_span(scrutinee).unwrap_or(*span))?;
            // A bare `Absent` tested without a condition never leaves this
            // expression, so nothing fixes its option type: Rust needs one.
            let bare_absent = condition.is_none()
                && matches!(scrutinee.as_ref(), Expr::Constructor(c, None)
                    if matches!(cx.types.resolve(c), Ok((decl, 0)) if decl.builtin));
            let scrutinee = if bare_absent {
                quote!(::core::option::Option::<()>::None)
            } else {
                expr(scrutinee, cx, locals)?
            };
            let then = match condition {
                Some(condition) => {
                    let mut inner = locals.to_vec();
                    inner.extend(typed_locals(&alternatives[0], ty.as_ref()));
                    let units = alternatives[0].unit_bindings();
                    let condition = expr(condition, cx, &inner)?;
                    quote!({ #units #condition })
                }
                None => quote!(true),
            };
            let patterns = alternatives.iter().map(|a| a.tokens());
            quote!((match #scrutinee { #(#patterns)|* => #then, _ => false }))
        }
        Expr::Call(function, args, span) if matches!(function.as_ref(), Expr::Builtin(..)) => {
            let Expr::Builtin(module, name) = function.as_ref() else { unreachable!() };
            builtin_call(module, name, args, *span, cx, locals)?
        }
        Expr::Call(function, args, span) => {
            // The inference pass's type arguments, when it found any, cover
            // those of `polymorphic_call`.
            let pinned = cx.pinned.take();
            let pinned = match crate::infer::pin(e) {
                Some(crate::infer::Pin::Call(pins)) => {
                    let args = pins.iter().map(|&p| if p { quote!(()) } else { quote!(_) });
                    Some(quote!(::<#(#args),*>))
                }
                _ => pinned,
            };
            // Like Catala, a function of several parameters may be given one
            // tuple of its arguments. Parameters marked
            // `#[implicit_position_argument]` are not written by the caller.
            let mut arity = args.len();
            let mut implicit: Vec<bool> = Vec::new();
            if let Some(ty) = cx.types.static_type(function, cx.vars, locals) {
                let Some((params, _)) = ty.as_function() else {
                    return Err(Error::new(*span, format!("this is not a function: its type is {ty}")));
                };
                implicit = params.iter().map(|(_, t)| matches!(t, Type::Location(true))).collect();
                arity = Type::explicit_params(params);
                let one_tuple = args.len() == 1 && arity > 1;
                if arity != args.len() && !one_tuple {
                    return Err(Error::new(
                        *span,
                        format!("this function takes {} argument(s) but is given {}", arity, args.len()),
                    ));
                }
            }
            let args = args.iter().map(|a| expr(a, cx, locals)).collect::<Result<Vec<_>>>()?;
            // A top-level function is called directly.
            if let Expr::Var(name) = function.as_ref() {
                if let Some(t) = cx.global(name, locals).filter(|t| t.ty.as_function().is_some()) {
                    let length = name.to_string().chars().count() as u32;
                    let here = quote_spanned!(name.span()=> #rt::CodeLocation::of_name(file!(), line!(), column!(), #length));
                    // The arguments in parameter order, with each call's own
                    // position for the implicit parameters.
                    let with_positions = |explicit: Vec<TokenStream>| -> Vec<TokenStream> {
                        let mut explicit = explicit.into_iter();
                        if implicit.is_empty() {
                            return explicit.collect();
                        }
                        implicit
                            .iter()
                            .map(|&i| if i { here.clone() } else { explicit.next().expect("as many arguments as explicit parameters") })
                            .collect()
                    };
                    let rust_name = &t.rust_name;
                    let name = quote!(#rust_name #pinned);
                    if args.len() == 1 && arity > 1 {
                        let tuple = &args[0];
                        let names: Vec<Ident> = (0..arity).map(|i| format_ident!("arg{i}", span = proc_macro2::Span::mixed_site())).collect();
                        let all = with_positions(names.iter().map(|n| quote!(#n)).collect());
                        return Ok(quote_spanned! {*span=>
                            (match { let (#(#names),*) = #tuple; self::#name(#(#all),*) } {
                                ::core::result::Result::Ok(value) => value,
                                ::core::result::Result::Err(e) => return ::core::result::Result::Err(e),
                            })
                        });
                    }
                    let all = with_positions(args);
                    return Ok(quote_spanned! {*span=>
                        (match self::#name(#(#all),*) {
                            ::core::result::Result::Ok(value) => value,
                            ::core::result::Result::Err(e) => return ::core::result::Result::Err(e),
                        })
                    });
                }
            }
            let function = expr(function, cx, locals)?;
            let argument = if args.len() == 1 { quote!(#(#args)*) } else { quote!((#(#args),*)) };
            // Not `?`, for the same reason as division.
            quote_spanned! {*span=>
                (match (#function).call(#argument) {
                    ::core::result::Result::Ok(value) => value,
                    ::core::result::Result::Err(e) => return ::core::result::Result::Err(e),
                })
            }
        }
        Expr::Convert(conversion, inner, span) => {
            let inner = expr(inner, cx, locals)?;
            let function = match conversion {
                Conversion::Integer => quote!(integer_of),
                Conversion::Money => quote!(money_of),
                Conversion::Round => quote!(round),
            };
            quote_spanned!(*span=> #rt::ops::#function(&(#inner)))
        }
        Expr::DecimalOf(inner, span) => {
            let inner = expr(inner, cx, locals)?;
            quote_spanned!(*span=> #rt::ops::decimal_of(&(#inner)))
        }
        Expr::Json(text, ty, span) => {
            let ty = rust_type(ty);
            let site = cx.site(*span);
            fallible(quote_spanned!(*span=> #rt::json::literal::<#ty>(#text, #site)), *span)
        }
        Expr::Impossible(span, message) => {
            let message = optional_str(message);
            quote_spanned! {*span=>
                return ::core::result::Result::Err(#rt::Error::Impossible { message: #message, file: file!(), line: line!() })
            }
        }
        Expr::Assert(assertion, body) => {
            let check = assertion_check(assertion, cx, locals)?;
            let body = expr(body, cx, locals)?;
            quote!({ #check #body })
        }
    })
}

/// The variables a pattern binds, with the type of `Present content x`
/// taken from the `optional` matched.
fn typed_locals(alternative: &enums::Resolved, scrutinee: Option<&Type>) -> Vec<Local> {
    match (alternative.decl.builtin, scrutinee) {
        (true, Some(Type::Optional(content))) => {
            let binder = match &alternative.pattern.binding {
                Binding::None => return Vec::new(),
                Binding::One(x) => Binder::One(x.clone()),
                Binding::Tuple(names, _) => Binder::Tuple(names.clone()),
            };
            binder_locals(&binder, Some((**content).clone()))
        }
        _ => alternative.locals.clone(),
    }
}

/// The pattern a binder binds: `x` or `(x, y)`.
fn binder_pattern(binder: &Binder) -> TokenStream {
    match binder {
        Binder::One(name) => quote!(#name),
        Binder::Tuple(names) => quote!((#(#names),*)),
    }
}

/// The locals a binder introduces, given the type of the value it binds.
pub(crate) fn binder_locals(binder: &Binder, ty: Option<Type>) -> Vec<Local> {
    match binder {
        Binder::One(name) => vec![Local { name: name.clone(), ty }],
        Binder::Tuple(names) => {
            let types = match ty {
                Some(Type::Tuple(types)) if types.len() == names.len() => types.into_iter().map(Some).collect(),
                _ => vec![None; names.len()],
            };
            names.iter().zip(types).map(|(name, ty)| Local { name: name.clone(), ty }).collect()
        }
    }
}

/// The list an `among` ranges over: the list itself, or the lists zipped.
fn among_list(among: &Among, cx: &Cx, locals: &[Local]) -> Result<TokenStream> {
    let rt = rt();
    let lists = among.lists.iter().map(|e| expr(e, cx, locals)).collect::<Result<Vec<_>>>()?;
    if lists.len() == 1 {
        let list = &lists[0];
        return Ok(quote!(&(#list)));
    }
    let zip = match lists.len() {
        2 => quote!(zip2),
        3 => quote!(zip3),
        4 => quote!(zip4),
        n => return Err(Error::new(among.span, format!("rustala takes at most 4 lists side by side, not {n}"))),
    };
    let site = cx.site(among.span);
    let call = fallible(quote!(#rt::list::#zip(#(&(#lists),)* #site)), among.span);
    Ok(quote!(&#call))
}

/// A closure over the elements of `among`, returning `body` in a `Result`.
fn among_lambda(among: &Among, extra: Option<&Binder>, extra_ty: Option<Type>, body: &Expr, cx: &Cx, locals: &[Local]) -> Result<TokenStream> {
    among_lambda_with(among, extra, extra_ty, None, cx, locals, |inner| expr(body, cx, inner))
}

/// Whether a type has parts that cannot be written in Rust: none so far.
fn has_unknown(_: &Type) -> bool {
    false
}

/// `element_hint` is the elements' type when the list's own type is unknown,
/// as for `[]`.
fn among_lambda_with(
    among: &Among,
    extra: Option<&Binder>,
    extra_ty: Option<Type>,
    element_hint: Option<Type>,
    cx: &Cx,
    locals: &[Local],
    body: impl FnOnce(&[Local]) -> Result<TokenStream>,
) -> Result<TokenStream> {
    let rt = rt();
    let mut inner = locals.to_vec();
    let mut patterns = Vec::new();
    // Each parameter's type, where it is known, so that Rust need not infer
    // it from the closure's body (`m.income` on an element of `[]`).
    let typed = |binder: &Binder, ty: &Option<Type>| {
        let pattern = binder_pattern(binder);
        match (ty, binder) {
            (Some(ty), _) if !has_unknown(ty) => {
                let ty = rust_type(ty);
                quote!(#pattern: #ty)
            }
            // A tuple pattern needs a tuple type, even one Rust infers later.
            (_, Binder::Tuple(names)) => {
                let holes = names.iter().map(|_| quote!(_));
                quote!(#pattern: (#(#holes),*))
            }
            _ => pattern,
        }
    };
    if let Some(acc) = extra {
        inner.extend(binder_locals(acc, extra_ty.clone()));
        patterns.push(typed(acc, &extra_ty));
    }
    let element = cx.types.among_type(among, cx.vars, locals).or(element_hint);
    inner.extend(binder_locals(&among.binder, element.clone()));
    patterns.push(typed(&among.binder, &element));
    let body = body(&inner)?;
    Ok(quote!(|#(#patterns),*| -> ::core::result::Result<_, #rt::Error> { ::core::result::Result::Ok(#body) }))
}

/// Catala's list operations, through `rustala::runtime::list`.
fn list_op(op: &ListOp, span: proc_macro2::Span, cx: &Cx, locals: &[Local]) -> Result<TokenStream> {
    let rt = rt();
    let site = cx.site(span);
    let call = |c: TokenStream| fallible(quote_spanned!(span=> #rt::list::#c), span);
    Ok(match op {
        ListOp::Concat(a, b) => {
            let (a, b) = (expr(a, cx, locals)?, expr(b, cx, locals)?);
            quote_spanned!(span=> #rt::list::concat(&(#a), &(#b)))
        }
        ListOp::Contains(l, x) => {
            let (l, x) = (expr(l, cx, locals)?, expr(x, cx, locals)?);
            call(quote!(contains(&(#l), &(#x), #site)))
        }
        ListOp::Exists(among, p) => {
            let (list, p) = (among_list(among, cx, locals)?, among_lambda(among, None, None, p, cx, locals)?);
            call(quote!(exists(#list, #p)))
        }
        ListOp::ForAll(among, p) => {
            let (list, p) = (among_list(among, cx, locals)?, among_lambda(among, None, None, p, cx, locals)?);
            call(quote!(for_all(#list, #p)))
        }
        ListOp::Find(among, p) => {
            let (list, p) = (among_list(among, cx, locals)?, among_lambda(among, None, None, p, cx, locals)?);
            call(quote!(find(#list, #p)))
        }
        ListOp::Filter(among, p) => {
            let (list, p) = (among_list(among, cx, locals)?, among_lambda(among, None, None, p, cx, locals)?);
            call(quote!(filter(#list, #p)))
        }
        ListOp::Map(among, filter, f) => {
            let list = among_list(among, cx, locals)?;
            let f = among_lambda(among, None, None, f, cx, locals)?;
            match filter {
                None => call(quote!(map(#list, #f))),
                Some(p) => {
                    let p = among_lambda(among, None, None, p, cx, locals)?;
                    let kept = Ident::new("kept", proc_macro2::Span::mixed_site());
                    let filtered = call(quote!(filter(#list, #p)));
                    let mapped = call(quote!(map(&#kept, #f)));
                    quote!({ let #kept = #filtered; #mapped })
                }
            }
        }
        ListOp::Fold(among, acc, init, f) => {
            let list = among_list(among, cx, locals)?;
            let acc_ty = cx.types.static_type(init, cx.vars, locals);
            let init = expr(init, cx, locals)?;
            let f = among_lambda(among, Some(acc), acc_ty, f, cx, locals)?;
            call(quote!(fold(#list, #init, #f)))
        }
        ListOp::Sum(ty, l) => {
            let zero = match ty {
                Type::Integer => quote!(#rt::lit::integer("0")),
                Type::Decimal => quote!(#rt::lit::decimal("0")),
                Type::Money => quote!(#rt::lit::money_cents("0")),
                Type::Duration => quote!(#rt::lit::duration("0", "0", "0")),
                other => return Err(Error::new(span, format!("It is impossible to sum values of type {other} together."))),
            };
            let l = expr(l, cx, locals)?;
            let elem = rust_type(ty);
            call(quote!(sum::<#elem>(&(#l), #zero, #site)))
        }
        ListOp::Count(l) => {
            let l = expr(l, cx, locals)?;
            quote_spanned!(span=> #rt::list::count(&(#l)))
        }
        ListOp::Extremum { max, list, default } => {
            let list = expr(list, cx, locals)?;
            let found = call(quote!(extremum(&(#list), #max, #site)));
            or_if_empty(found, default.as_ref(), span, cx, locals)?
        }
        ListOp::ArgExtremum { max, among, weight, default } => {
            let list = among_list(among, cx, locals)?;
            let hint = default.as_ref().and_then(|d| cx.types.static_type(d, cx.vars, locals));
            let weight = among_lambda_with(among, None, None, hint, cx, locals, |inner| expr(weight, cx, inner))?;
            let found = call(quote!(arg_extremum(#list, #max, #weight, #site)));
            or_if_empty(found, default.as_ref(), span, cx, locals)?
        }
        ListOp::Sort { among, keys, descending } => {
            let list = among_list(among, cx, locals)?;
            let key = match keys {
                None => quote!(|x| -> ::core::result::Result<_, #rt::Error> { ::core::result::Result::Ok(x) }),
                Some(keys) if keys.len() == 1 => among_lambda(among, None, None, &keys[0], cx, locals)?,
                Some(keys) => among_lambda_with(among, None, None, None, cx, locals, |inner| {
                    let keys = keys.iter().map(|k| expr(k, cx, inner)).collect::<Result<Vec<_>>>()?;
                    Ok(quote!((#(#keys),*)))
                })?,
            };
            call(quote!(sort(#list, #descending, #key, #site)))
        }
    })
}

/// The value of an extremum: `found` (an `Option`), or the default, or
/// `Error::ListEmpty`.
fn or_if_empty(found: TokenStream, default: Option<&Expr>, span: proc_macro2::Span, cx: &Cx, locals: &[Local]) -> Result<TokenStream> {
    let rt = rt();
    let site = cx.site(span);
    let none = match default {
        Some(d) => expr(d, cx, locals)?,
        None => quote!(return ::core::result::Result::Err(#rt::list::empty(#site))),
    };
    Ok(quote!((match #found {
        ::core::option::Option::Some(value) => value,
        ::core::option::Option::None => #none,
    })))
}

fn optional_str(text: &Option<String>) -> TokenStream {
    match text {
        Some(text) => quote!(::core::option::Option::Some(#text)),
        None => quote!(::core::option::Option::None),
    }
}

/// `if !check { return Err(AssertionFailed) }`.
fn assertion_check(assertion: &Assertion, cx: &Cx, locals: &[Local]) -> Result<TokenStream> {
    let rt = rt();
    let check = expr(&assertion.check, cx, locals)?;
    let message = optional_str(&assertion.message);
    // Spanned at `assertion`, so that `line!()` names its line; `identity::<bool>`
    // makes a check that is not a boolean a type error.
    Ok(quote_spanned! {assertion.span=>
        if !::core::convert::identity::<bool>(#check) {
            return ::core::result::Result::Err(#rt::Error::AssertionFailed { message: #message, file: file!(), line: line!() });
        }
    })
}

/// `Date.get_year of d`: a call to the runtime's `stdlib::date::get_year`.
/// Like Catala, a function of several parameters may be given one tuple.
fn builtin_call(module: &Ident, name: &Ident, args: &[Expr], span: proc_macro2::Span, cx: &Cx, locals: &[Local]) -> Result<TokenStream> {
    let rt = rt();
    let Some((arity, _)) = crate::builtins::signature(&module.to_string(), &name.to_string()) else {
        return Err(Error::new(name.span(), format!("`{module}.{name}` is not a function of Catala's standard library that rustala supports")));
    };
    let path_module = Ident::new(&module.to_string().to_lowercase(), module.span());
    let function = quote_spanned!(name.span()=> #rt::stdlib::#path_module::#name);
    let site = cx.site(span);
    if args.len() == arity {
        let args = args.iter().map(|a| expr(a, cx, locals)).collect::<Result<Vec<_>>>()?;
        return Ok(fallible(quote_spanned!(span=> #function(#(&(#args),)* #site)), span));
    }
    if args.len() == 1 && arity > 1 {
        let tuple = expr(&args[0], cx, locals)?;
        let names: Vec<Ident> = (0..arity).map(|i| format_ident!("arg{i}")).collect();
        let call = fallible(quote_spanned!(span=> #function(#(&#names,)* #site)), span);
        return Ok(quote!({ let (#(#names),*) = #tuple; #call }));
    }
    Err(Error::new(span, format!("`{module}.{name}` takes {} argument(s) but is given {}", arity, args.len())))
}

/// Callers can read only a scope's outputs.
fn check_output(callee: &ScopeDecl, field: &Ident) -> Result<()> {
    let is_output = callee.vars.iter().any(|v| v.name == *field && v.is_output())
        || callee.subscopes.iter().any(|s| s.name == *field && s.output);
    if is_output {
        return Ok(());
    }
    let mut err = Error::new(field.span(), format!("Variable {field} is not a declared output of scope {}.", callee.name));
    err.combine(Error::new(callee.name.span(), format!("scope {} is declared here", callee.name)));
    Err(err)
}

/// `output of Scope with { -- x: e ... }`, checked the way Catala does.
fn scope_call(scope: &Ident, args: &[(Ident, Expr)], span: proc_macro2::Span, cx: &Cx, locals: &[Local]) -> Result<TokenStream> {
    let rt = rt();
    let Some(callee) = cx.scopes.get(&scope.to_string()) else {
        return Err(Error::new(scope.span(), format!("scope `{scope}` is not declared")));
    };
    for (i, (name, _)) in args.iter().enumerate() {
        if args[..i].iter().any(|(earlier, _)| earlier == name) {
            return Err(Error::new(name.span(), format!("Duplicate definition of scope input variable '{name}'.")));
        }
    }
    // In Catala's order: unknown names, then missing inputs, then variables
    // that are not inputs.
    let no_input = |name: &Ident| {
        let mut err = Error::new(name.span(), format!("Scope {} has no input variable {name}.", callee.name));
        err.combine(Error::new(callee.name.span(), format!("Scope {} declared here", callee.name)));
        err
    };
    for (name, _) in args {
        if !callee.vars.iter().any(|v| v.field() == name) {
            return Err(no_input(name));
        }
    }
    for var in callee.vars.iter().filter(|v| v.is_required()) {
        if !args.iter().any(|(name, _)| name == var.field()) {
            let mut err = Error::new(span, format!("Definition of input variable '{}' missing in this scope call", var.field()));
            err.combine(Error::new(var.name.span(), "Declaration of the missing input variable"));
            return Err(err);
        }
    }
    for (name, _) in args {
        if callee.settable(name).is_none() {
            return Err(no_input(name));
        }
    }
    let mut fields = Vec::new();
    for var in callee.vars.iter().filter(|v| v.is_settable()) {
        let name = var.field();
        let value = match args.iter().find(|(arg, _)| arg == name) {
            Some((_, e)) => {
                let e = expr(e, cx, locals)?;
                match (&var.ty, var.context) {
                    (Type::Function(..), true) => quote!(::core::option::Option::Some((#e).always_applies())),
                    (_, true) => quote!(::core::option::Option::Some(#e)),
                    (_, false) => e,
                }
            }
            None if var.context => quote!(::core::option::Option::None),
            None if var.ty.as_function().is_some() => quote!(#rt::Func::new(|_| ::core::result::Result::Ok(false))),
            None => quote!(false),
        };
        fields.push(quote!(#name: #value));
    }
    let in_name = format_ident!("{}In", callee.name);
    let fn_name = snake_case(&callee.name);
    // Not `?`, for the same reason as division.
    Ok(quote_spanned! {span=>
        (match self::#fn_name(&#in_name { #(#fields,)* }) {
            ::core::result::Result::Ok(result) => result,
            ::core::result::Result::Err(e) => return ::core::result::Result::Err(e),
        })
    })
}

/// `a.b.c` as the root variable and its field names.
fn path(e: &Expr) -> Option<(&Ident, Vec<&Ident>)> {
    match e {
        Expr::Var(name) => Some((name, Vec::new())),
        Expr::Field(base, field) => {
            let (root, mut fields) = path(base)?;
            fields.push(field);
            Some((root, fields))
        }
        _ => None,
    }
}

/// Where to report a type error about an expression, when it has a span of its own.
fn scrutinee_span(e: &Expr) -> Option<proc_macro2::Span> {
    match e {
        Expr::Var(name) => Some(name.span()),
        Expr::Field(_, field) => Some(field.span()),
        Expr::Constructor(c, _) => Some(c.case.span()),
        _ => None,
    }
}
