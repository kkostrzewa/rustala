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
        Type::Named(name) => quote!(#name),
        Type::Tuple(types) => {
            let types = types.iter().map(rust_type);
            quote!((#(#types),*))
        }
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

pub fn generate(program: Program) -> Result<TokenStream> {
    let mut out = TokenStream::new();
    let mut decls: Vec<ScopeDecl> = Vec::new();
    let mut blocks: Vec<ScopeBlock> = Vec::new();
    let mut structs: Vec<StructDecl> = Vec::new();
    let mut enumerations: Vec<EnumDecl> = Vec::new();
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
        }
    }
    let types = Types::new(&structs.iter().collect::<Vec<_>>(), &enumerations.iter().collect::<Vec<_>>())?;
    for s in &structs {
        out.extend(structure(s));
    }
    for e in &enumerations {
        out.extend(enums::enumeration(e, rust_type, docs_attr(&e.docs)));
    }
    for block in &blocks {
        if !decls.iter().any(|d| d.name == block.name) {
            return Err(Error::new(block.name.span(), format!("scope `{}` is not declared", block.name)));
        }
    }
    for decl in &decls {
        let mine: Vec<&ScopeBlock> = blocks.iter().filter(|b| b.name == decl.name).collect();
        out.extend(scope(decl, &mine, &types)?);
    }
    Ok(out)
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
        pub struct #name { #(#fields,)* }
    }
}

/// One definition, with the law text of the block it was written in.
struct Located<'a> {
    def: &'a Def,
    law: String,
}

fn scope(decl: &ScopeDecl, blocks: &[&ScopeBlock], types: &Types) -> Result<TokenStream> {
    let rt = rt();
    let vars: HashMap<String, &ScopeVar> = decl.vars.iter().map(|v| (v.name.to_string(), v)).collect();
    let cx = Cx { vars: &vars, types };

    // Definitions grouped by variable, in source order.
    let mut by_var: BTreeMap<String, Vec<Located>> = BTreeMap::new();
    for block in blocks {
        let law = block.docs.join("\n");
        for def in &block.definitions {
            let Some(var) = vars.get(&def.variable.to_string()) else {
                return Err(Error::new(
                    def.variable.span(),
                    format!("scope `{}` has no variable `{}`", decl.name, def.variable),
                ));
            };
            if var.kind == VarKind::Input {
                return Err(Error::new(
                    def.variable.span(),
                    format!("`{}` is an input of scope `{}` and cannot be defined inside it", def.variable, decl.name),
                ));
            }
            if var.condition && !matches!(def.consequence, Expr::Bool(..)) {
                return Err(Error::new(
                    def.variable.span(),
                    format!("`{}` is a condition: define it with `rule {} ... fulfilled`", def.variable, def.variable),
                ));
            }
            by_var.entry(def.variable.to_string()).or_default().push(Located { def, law: law.clone() });
        }
    }

    let mut reads_anywhere: Vec<String> = Vec::new();
    for defs in by_var.values() {
        for l in defs {
            let mut reads = Vec::new();
            if let Some(c) = &l.def.condition {
                c.variables(&mut reads);
            }
            l.def.consequence.variables(&mut reads);
            reads_anywhere.extend(reads.into_iter().map(|r| r.to_string()));
        }
    }

    // Variables computed inside the scope. A variable with no definition is
    // accepted only where Catala would not always fail on it: a context
    // variable (the caller may supply it), a condition (false by default) or
    // an internal variable that nothing reads (Catala only warns).
    let mut computed: Vec<&ScopeVar> = Vec::new();
    for var in decl.vars.iter().filter(|v| v.kind != VarKind::Input) {
        let name = var.name.to_string();
        let defined = by_var.contains_key(&name);
        if defined || var.context || var.condition || var.kind == VarKind::Output || reads_anywhere.contains(&name) {
            if !defined && !var.context && !var.condition {
                return Err(Error::new(
                    var.name.span(),
                    format!(
                        "`{}` is declared in scope `{}` but never defined, so computing the scope would always fail",
                        var.name, decl.name
                    ),
                ));
            }
            computed.push(var);
        }
    }

    let order = evaluation_order(decl, &computed, &by_var)?;

    let in_name = format_ident!("{}In", decl.name);
    let out_name = format_ident!("{}Out", decl.name);
    let fn_name = snake_case(&decl.name);
    let in_fields = decl.vars.iter().filter(|v| v.kind == VarKind::Input || v.context).map(|v| {
        let name = &v.name;
        let ty = rust_type(&v.ty);
        if v.context {
            quote!(pub #name: ::core::option::Option<#ty>)
        } else {
            quote!(pub #name: #ty)
        }
    });
    let out_fields = decl.vars.iter().filter(|v| v.kind == VarKind::Output).map(|v| {
        let name = &v.name;
        let ty = rust_type(&v.ty);
        quote!(pub #name: #ty)
    });
    let input_bindings = decl.vars.iter().filter(|v| v.kind == VarKind::Input).map(|v| {
        let name = &v.name;
        let ty = rust_type(&v.ty);
        quote!(let #name: &#ty = &input.#name;)
    });
    let mut computations = Vec::new();
    for var in &order {
        let name = &var.name;
        let name_str = name.to_string();
        let ty = rust_type(&var.ty);
        let defined = match by_var.get(&name_str) {
            Some(defs) => {
                let mut tree = definition_tree(&name_str, defs, &cx)?;
                if var.condition {
                    let span = var.name.span();
                    let info = quote_spanned! {span=>
                        #rt::SourceInfo { label: ::core::option::Option::None, law: "", file: file!(), line: line!() }
                    };
                    tree = quote!(#rt::Group::new(vec![#rt::Definition::always(#info, "false", || ::core::result::Result::Ok(false))]).with_exceptions(vec![#tree]));
                }
                quote!(#rt::resolve(#name_str, &#tree)?)
            }
            None if var.condition => quote!(false),
            None => quote!(return ::core::result::Result::Err(#rt::Error::NoDefinitionApplies { variable: #name_str })),
        };
        let value = if var.context {
            quote!(match &input.#name {
                ::core::option::Option::Some(value) => value.clone(),
                ::core::option::Option::None => #defined,
            })
        } else {
            defined
        };
        computations.push(quote! { let #name: #ty = #value; });
    }
    let outputs = decl.vars.iter().filter(|v| v.kind == VarKind::Output).map(|v| &v.name);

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

    Ok(quote! {
        #[doc = #in_doc]
        #[derive(Clone, Debug, PartialEq)]
        pub struct #in_name { #(#in_fields,)* }

        #[doc = #out_doc]
        #[derive(Clone, Debug, PartialEq)]
        pub struct #out_name { #(#out_fields,)* }

        #fn_docs
        #[allow(unused_variables, unreachable_code, unreachable_patterns, clippy::redundant_clone, clippy::diverging_sub_expression)]
        pub fn #fn_name(input: &#in_name) -> ::core::result::Result<#out_name, #rt::Error> {
            #(#input_bindings)*
            #(#computations)*
            ::core::result::Result::Ok(#out_name { #(#outputs,)* })
        }
    })
}

/// Computed variables ordered so that each comes after the ones it reads.
fn evaluation_order<'a>(
    decl: &ScopeDecl,
    computed: &[&'a ScopeVar],
    by_var: &BTreeMap<String, Vec<Located>>,
) -> Result<Vec<&'a ScopeVar>> {
    let mut deps: HashMap<String, Vec<String>> = HashMap::new();
    for var in computed {
        let mut reads = Vec::new();
        for l in by_var.get(&var.name.to_string()).into_iter().flatten() {
            if let Some(c) = &l.def.condition {
                c.variables(&mut reads);
            }
            l.def.consequence.variables(&mut reads);
        }
        let mut names: Vec<String> = Vec::new();
        for r in reads {
            let r = r.to_string();
            if computed.iter().any(|v| v.name == r) && !names.contains(&r) {
                names.push(r);
            }
        }
        deps.insert(var.name.to_string(), names);
    }

    let mut order: Vec<&ScopeVar> = Vec::new();
    let mut remaining: Vec<&ScopeVar> = computed.to_vec();
    while !remaining.is_empty() {
        let ready = remaining
            .iter()
            .position(|v| deps[&v.name.to_string()].iter().all(|d| order.iter().any(|o| o.name == *d)));
        match ready {
            Some(i) => order.push(remaining.remove(i)),
            None => {
                let names: Vec<String> = remaining.iter().map(|v| format!("`{}`", v.name)).collect();
                return Err(Error::new(
                    remaining[0].name.span(),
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
fn definition_tree(variable: &str, defs: &[Located], cx: &Cx) -> Result<TokenStream> {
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
        let consequence = expr(&l.def.consequence, cx, &[])?;
        let key = consequence.to_string();
        Ok(match &l.def.condition {
            Some(condition) => {
                let condition = expr(condition, cx, &[])?;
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
        Expr::Var(_) | Expr::Field(..) if path(e).is_some() => {
            let (root, fields) = path(e).unwrap();
            if !locals.iter().any(|l| l.name == *root) && !cx.vars.contains_key(&root.to_string()) {
                return Err(Error::new(root.span(), format!("unknown variable `{root}`")));
            }
            quote!(#root #(.#fields)* .clone())
        }
        Expr::Var(_) => unreachable!(),
        Expr::Field(base, field) => {
            let base = expr(base, cx, locals)?;
            quote!((#base).#field)
        }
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
            match op {
                BinOp::Add => quote_spanned!(*span=> (&(#a) + &(#b))),
                BinOp::Sub => quote_spanned!(*span=> (&(#a) - &(#b))),
                BinOp::Mul => quote_spanned!(*span=> (&(#a) * &(#b))),
                // Not `?`: when the division is a whole consequence, `Ok(div(..)?)`
                // trips clippy's `needless_question_mark` in the user's crate.
                BinOp::Div => quote_spanned! {*span=>
                    match #rt::ops::div(&(#a), &(#b), file!(), line!()) {
                        ::core::result::Result::Ok(q) => q,
                        ::core::result::Result::Err(e) => return ::core::result::Result::Err(e),
                    }
                },
                BinOp::Eq => quote_spanned!(*span=> ((#a) == (#b))),
                BinOp::Ne => quote_spanned!(*span=> ((#a) != (#b))),
                BinOp::Lt => quote_spanned!(*span=> ((#a) < (#b))),
                BinOp::Le => quote_spanned!(*span=> ((#a) <= (#b))),
                BinOp::Gt => quote_spanned!(*span=> ((#a) > (#b))),
                BinOp::Ge => quote_spanned!(*span=> ((#a) >= (#b))),
                BinOp::And => quote_spanned!(*span=> ((#a) && (#b))),
                BinOp::Or => quote_spanned!(*span=> ((#a) || (#b))),
            }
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
            let base = expr(base, cx, locals)?;
            let index = syn::Index { index: (*index - 1) as u32, span: *span };
            quote!((#base).#index)
        }
        Expr::Constructor(c, content) => {
            let (decl, index) = cx.types.resolve(c)?;
            let enumeration = &decl.name;
            let (case, payload) = &decl.cases[index];
            let case = Ident::new(&case.to_string(), c.case.span());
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
            enums::check_scrutinee(ty, checked.enumeration, scrutinee_span(scrutinee).unwrap_or(*span))?;
            let scrutinee = expr(scrutinee, cx, locals)?;
            let mut out = Vec::new();
            for (arm, alternatives) in arms.iter().zip(&checked.arms) {
                if alternatives.is_empty() {
                    let body = expr(&arm.body, cx, locals)?;
                    out.push(quote!(_ => #body));
                    continue;
                }
                let mut inner = locals.to_vec();
                inner.extend(alternatives[0].locals.iter().cloned());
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
            enums::check_scrutinee(ty, alternatives[0].decl, scrutinee_span(scrutinee).unwrap_or(*span))?;
            let scrutinee = expr(scrutinee, cx, locals)?;
            let then = match condition {
                Some(condition) => {
                    let mut inner = locals.to_vec();
                    inner.extend(alternatives[0].locals.iter().cloned());
                    let units = alternatives[0].unit_bindings();
                    let condition = expr(condition, cx, &inner)?;
                    quote!({ #units #condition })
                }
                None => quote!(true),
            };
            let patterns = alternatives.iter().map(|a| a.tokens());
            quote!((match #scrutinee { #(#patterns)|* => #then, _ => false }))
        }
        Expr::Impossible(span) => quote_spanned! {*span=>
            return ::core::result::Result::Err(#rt::Error::Impossible { file: file!(), line: line!() })
        },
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
