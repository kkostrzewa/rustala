//! Rust code generation, and the checks Catala makes at compile time:
//! known scopes and variables, labels and exceptions, and evaluation order.

use std::collections::{BTreeMap, HashMap};

use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::{Error, Ident, Result};

use crate::ast::*;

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
    for item in program.items {
        match item {
            Item::Structure(s) => out.extend(structure(&s)),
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
    for block in &blocks {
        if !decls.iter().any(|d| d.name == block.name) {
            return Err(Error::new(block.name.span(), format!("scope `{}` is not declared", block.name)));
        }
    }
    for decl in &decls {
        let mine: Vec<&ScopeBlock> = blocks.iter().filter(|b| b.name == decl.name).collect();
        out.extend(scope(decl, &mine)?);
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

fn scope(decl: &ScopeDecl, blocks: &[&ScopeBlock]) -> Result<TokenStream> {
    let rt = rt();
    let vars: HashMap<String, &ScopeVar> = decl.vars.iter().map(|v| (v.name.to_string(), v)).collect();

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
            by_var.entry(def.variable.to_string()).or_default().push(Located { def, law: law.clone() });
        }
    }

    let computed: Vec<&ScopeVar> = decl.vars.iter().filter(|v| v.kind != VarKind::Input).collect();
    for var in &computed {
        if !by_var.contains_key(&var.name.to_string()) {
            return Err(Error::new(
                var.name.span(),
                format!("`{}` is declared in scope `{}` but never defined", var.name, decl.name),
            ));
        }
    }
    check_labels(&by_var)?;
    let order = evaluation_order(decl, &computed, &by_var)?;

    let in_name = format_ident!("{}In", decl.name);
    let out_name = format_ident!("{}Out", decl.name);
    let fn_name = snake_case(&decl.name);
    let field = |kind: VarKind| {
        decl.vars.iter().filter(move |v| v.kind == kind).map(|v| {
            let name = &v.name;
            let ty = rust_type(&v.ty);
            quote!(pub #name: #ty)
        })
    };
    let in_fields = field(VarKind::Input);
    let out_fields = field(VarKind::Output);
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
        let tree = definition_tree(&by_var[&name_str], &vars)?;
        computations.push(quote! {
            let #name: #ty = #rt::resolve(#name_str, &#tree)?;
        });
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
    let in_doc = format!(" Inputs of scope `{}`.", decl.name);
    let out_doc = format!(" Outputs of scope `{}`.", decl.name);

    Ok(quote! {
        #[doc = #in_doc]
        #[derive(Clone, Debug, PartialEq)]
        pub struct #in_name { #(#in_fields,)* }

        #[doc = #out_doc]
        #[derive(Clone, Debug, PartialEq)]
        pub struct #out_name { #(#out_fields,)* }

        #fn_docs
        #[allow(unused_variables, clippy::redundant_clone)]
        pub fn #fn_name(input: &#in_name) -> ::core::result::Result<#out_name, #rt::Error> {
            #(#input_bindings)*
            #(#computations)*
            ::core::result::Result::Ok(#out_name { #(#outputs,)* })
        }
    })
}

/// Each label belongs to one variable, its definitions agree on what they are
/// an exception to, that target exists, and exceptions do not form a cycle.
fn check_labels(by_var: &BTreeMap<String, Vec<Located>>) -> Result<()> {
    let mut owner: HashMap<String, (&str, &Ident)> = HashMap::new();
    for (var, defs) in by_var {
        for l in defs {
            if let Some(label) = &l.def.label {
                if let Some((other, first)) = owner.get(&label.to_string()) {
                    if *other != var.as_str() {
                        let mut err = Error::new(
                            label.span(),
                            format!("label `{label}` is already used for `{other}`; a label belongs to one variable"),
                        );
                        err.combine(Error::new(first.span(), "first used here"));
                        return Err(err);
                    }
                } else {
                    owner.insert(label.to_string(), (var.as_str(), label));
                }
            }
        }
    }
    for (var, defs) in by_var {
        let mut target_of: HashMap<String, Option<String>> = HashMap::new();
        for l in defs {
            if let Some(target) = &l.def.exception {
                match owner.get(&target.to_string()) {
                    None => return Err(Error::new(target.span(), format!("no definition has the label `{target}`"))),
                    Some((other, _)) if *other != var.as_str() => {
                        return Err(Error::new(
                            target.span(),
                            format!("label `{target}` belongs to `{other}`, but this defines `{var}`"),
                        ))
                    }
                    Some(_) => {}
                }
            }
            if let Some(label) = &l.def.label {
                let target = l.def.exception.as_ref().map(|t| t.to_string());
                match target_of.get(&label.to_string()) {
                    Some(previous) if *previous != target => {
                        return Err(Error::new(
                            label.span(),
                            format!("definitions labelled `{label}` must all be exceptions to the same label"),
                        ))
                    }
                    _ => {
                        target_of.insert(label.to_string(), target);
                    }
                }
            }
        }
        for l in defs {
            let Some(start) = &l.def.label else { continue };
            let mut seen = vec![start.to_string()];
            let mut current = start.to_string();
            while let Some(Some(next)) = target_of.get(&current) {
                if seen.contains(next) {
                    seen.push(next.clone());
                    return Err(Error::new(
                        start.span(),
                        format!("exceptions form a cycle: {}", seen.join(" → ")),
                    ));
                }
                seen.push(next.clone());
                current = next.clone();
            }
        }
    }
    Ok(())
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
        for l in &by_var[&var.name.to_string()] {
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

/// The `Group` tree for one variable: base definitions at the root, and each
/// label's exceptions nested under it.
fn definition_tree(defs: &[Located], vars: &HashMap<String, &ScopeVar>) -> Result<TokenStream> {
    let rt = rt();

    let mut labels: Vec<String> = Vec::new();
    for l in defs {
        if let Some(label) = &l.def.label {
            if !labels.contains(&label.to_string()) {
                labels.push(label.to_string());
            }
        }
    }
    let target = |l: &Located| l.def.exception.as_ref().map(|t| t.to_string());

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
        let consequence = expr(&l.def.consequence, vars)?;
        Ok(match &l.def.condition {
            Some(condition) => {
                let condition = expr(condition, vars)?;
                quote!(#rt::Definition::new(#info, || ::core::result::Result::Ok(#condition), || ::core::result::Result::Ok(#consequence)))
            }
            None => quote!(#rt::Definition::always(#info, || ::core::result::Result::Ok(#consequence))),
        })
    };

    // Exceptions to `parent`: labelled groups targeting it, then its unlabelled exceptions as one group.
    fn group_for(
        parent: Option<&str>,
        own: Vec<TokenStream>,
        defs: &[Located],
        labels: &[String],
        target: &dyn Fn(&Located) -> Option<String>,
        definition: &dyn Fn(&Located) -> Result<TokenStream>,
    ) -> Result<TokenStream> {
        let rt = self::rt();
        let mut exceptions = Vec::new();
        for label in labels {
            let first = defs.iter().find(|l| l.def.label.as_ref().is_some_and(|x| x == label)).unwrap();
            if target(first).as_deref() == parent && parent.is_some() {
                let own = defs
                    .iter()
                    .filter(|l| l.def.label.as_ref().is_some_and(|x| x == label))
                    .map(definition)
                    .collect::<Result<Vec<_>>>()?;
                exceptions.push(group_for(Some(label), own, defs, labels, target, definition)?);
            }
        }
        if let Some(parent) = parent {
            let unlabelled = defs
                .iter()
                .filter(|l| l.def.label.is_none() && target(l).as_deref() == Some(parent))
                .map(definition)
                .collect::<Result<Vec<_>>>()?;
            if !unlabelled.is_empty() {
                exceptions.push(quote!(#rt::Group::new(vec![#(#unlabelled),*])));
            }
        }
        Ok(quote!(#rt::Group::new(vec![#(#own),*]).with_exceptions(vec![#(#exceptions),*])))
    }

    let mut roots = Vec::new();
    for label in &labels {
        let mine: Vec<&Located> = defs.iter().filter(|l| l.def.label.as_ref().is_some_and(|x| x == label)).collect();
        if target(mine[0]).is_none() {
            let own = mine.into_iter().map(definition).collect::<Result<Vec<_>>>()?;
            roots.push(group_for(Some(label), own, defs, &labels, &target, &definition)?);
        }
    }
    let base: Vec<TokenStream> = defs
        .iter()
        .filter(|l| l.def.label.is_none() && l.def.exception.is_none())
        .map(definition)
        .collect::<Result<_>>()?;
    if !base.is_empty() {
        roots.push(quote!(#rt::Group::new(vec![#(#base),*])));
    }
    Ok(match roots.len() {
        1 => roots.pop().unwrap(),
        _ => quote!(#rt::Group::new(vec![]).with_exceptions(vec![#(#roots),*])),
    })
}

fn expr(e: &Expr, vars: &HashMap<String, &ScopeVar>) -> Result<TokenStream> {
    let rt = rt();
    Ok(match e {
        Expr::Integer(text, span) => quote_spanned!(*span=> #rt::lit::integer(#text)),
        Expr::Decimal(text, span) => quote_spanned!(*span=> #rt::lit::decimal(#text)),
        Expr::Percent(text, span) => quote_spanned!(*span=> #rt::lit::percent(#text)),
        Expr::Money(cents, span) => quote_spanned!(*span=> #rt::lit::money_cents(#cents)),
        Expr::Bool(b, span) => quote_spanned!(*span=> #b),
        Expr::Var(_) | Expr::Field(..) if path(e).is_some() => {
            let (root, fields) = path(e).unwrap();
            if !vars.contains_key(&root.to_string()) {
                return Err(Error::new(root.span(), format!("unknown variable `{root}`")));
            }
            quote!(#root #(.#fields)* .clone())
        }
        Expr::Var(_) => unreachable!(),
        Expr::Field(base, field) => {
            let base = expr(base, vars)?;
            quote!((#base).#field)
        }
        Expr::Neg(inner, span) => {
            let inner = expr(inner, vars)?;
            quote_spanned!(*span=> (-&(#inner)))
        }
        Expr::Not(inner, span) => {
            let inner = expr(inner, vars)?;
            quote_spanned!(*span=> (!(#inner)))
        }
        Expr::Binary(op, a, b, span) => {
            let a = expr(a, vars)?;
            let b = expr(b, vars)?;
            match op {
                BinOp::Add => quote_spanned!(*span=> (&(#a) + &(#b))),
                BinOp::Sub => quote_spanned!(*span=> (&(#a) - &(#b))),
                BinOp::Mul => quote_spanned!(*span=> (&(#a) * &(#b))),
                BinOp::Div => quote_spanned!(*span=> (&(#a) / &(#b))),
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
            let c = expr(c, vars)?;
            let a = expr(a, vars)?;
            let b = expr(b, vars)?;
            quote!((if #c { #a } else { #b }))
        }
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
