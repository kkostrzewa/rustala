//! Catala modules: `> Module Name` and `> Using Name [as Alias]`.
//!
//! Each Catala module is a `rustala!` block in its own Rust module, named
//! in lower case (`Mod_def` in `mod mod_def`), and all of them siblings.
//! A macro cannot read another macro's input, so a module exports its
//! declarations as a `macro_rules!` named `__rustala_interface`. A block with
//! `> Using A` expands, at first, to a call of `super::a::__rustala_interface!`
//! with its own tokens; that macro calls `rustala!` again with A's
//! declarations in front, as `@interface A { ... }`, and those of the
//! modules A uses.
//!
//! In the user's block, imported names are mangled: `A.x` is `a__x` and
//! `A.S` is `A__S`, and the generated code imports A's items under those
//! names with `use super::a::{S as A__S, ...}`.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::Ident;

use crate::ast::*;

/// Which module names a block can write, and what each module can write.
#[derive(Default)]
pub struct ModCx {
    /// In the block being parsed: alias → real module name.
    pub aliases: HashMap<String, String>,
    /// For each loaded module: its own aliases.
    pub module_aliases: HashMap<String, HashMap<String, String>>,
    /// For each loaded module: the names it declares but does not export.
    pub private: HashMap<String, HashSet<String>>,
    /// Parsing a module's interface rather than the block itself.
    pub in_interface: bool,
}

pub fn in_interface() -> bool {
    MODULES.with(|m| m.borrow().in_interface)
}

thread_local! {
    pub static MODULES: RefCell<ModCx> = RefCell::new(ModCx::default());
}

/// The module a name written in the current block refers to, from the
/// module `from` (`None` for the block itself).
pub fn resolve_alias(from: Option<&str>, alias: &str) -> Option<String> {
    MODULES.with(|m| {
        let m = m.borrow();
        match from {
            None => m.aliases.get(alias).cloned(),
            Some(module) => m.module_aliases.get(module).and_then(|a| a.get(alias)).cloned(),
        }
    })
}

/// The Rust module a Catala module is generated in.
pub fn rust_module(module: &str) -> Ident {
    format_ident!("{}", module.to_lowercase())
}

/// The name an item `name` of `module` has in a block that uses it.
pub fn mangle(module: &str, name: &Ident) -> Ident {
    let text = name.to_string();
    let prefix = if text.starts_with(|c: char| c.is_uppercase()) { module.to_string() } else { module.to_lowercase() };
    Ident::new(&format!("{prefix}__{text}"), name.span())
}

/// `mangle`, after checking that the module exports `name`.
pub fn mangle_public(module: &str, name: &Ident) -> syn::Result<Ident> {
    if MODULES.with(|m| m.borrow().private.get(module).is_some_and(|p| p.contains(&name.to_string()))) {
        return Err(private_error(module, name));
    }
    Ok(mangle(module, name))
}

fn private_error(module: &str, name: &Ident) -> syn::Error {
    let what = if name.to_string().starts_with(|c: char| c.is_uppercase()) { "Type" } else { "Definition" };
    syn::Error::new(
        name.span(),
        format!(
            "{what} {module}.{name} is private and cannot be used here: module {module} declares it outside its `metadata {{ ... }}` blocks"
        ),
    )
}

/// Gives the items of an imported module their mangled names, and drops
/// what a user of the module does not need: scope blocks.
pub fn mangle_import(module: &Ident, items: Vec<Item>) -> Vec<Item> {
    let module = module.to_string();
    let mut own: HashSet<String> = HashSet::new();
    for item in &items {
        match item {
            Item::Structure(s) => own.insert(s.name.to_string()),
            Item::Enumeration(e) => own.insert(e.name.to_string()),
            Item::ScopeDecl(d) => own.insert(d.name.to_string()),
            Item::TopDef(t) => own.insert(t.name.to_string()),
            Item::ScopeBlock(_) => false,
        };
    }
    let rename = |name: &mut Ident| {
        if own.contains(&name.to_string()) {
            *name = mangle(&module, name);
        }
    };
    let mut out = Vec::new();
    for mut item in items {
        match &mut item {
            Item::Structure(s) => {
                rename(&mut s.name);
                s.fields.iter_mut().for_each(|(_, t)| map_named(t, &rename));
            }
            Item::Enumeration(e) => {
                rename(&mut e.name);
                e.cases.iter_mut().flat_map(|(_, t)| t.as_mut()).for_each(|t| map_named(t, &rename));
            }
            Item::ScopeDecl(d) => {
                rename(&mut d.name);
                d.vars.iter_mut().for_each(|v| map_named(&mut v.ty, &rename));
                d.subscopes.iter_mut().for_each(|s| rename(&mut s.scope));
            }
            Item::TopDef(t) => {
                rename(&mut t.name);
                t.rust_name = t.name.clone();
                map_named(&mut t.ty, &rename);
            }
            Item::ScopeBlock(_) => continue,
        }
        out.push(item);
    }
    out
}

/// The types of the `#[json = "..."] T` literals in an expression.
fn map_json_types(e: &mut Expr, f: &dyn Fn(&mut Ident)) {
    if let Expr::Json(_, ty, _) = e {
        map_named(ty, f);
    }
    for child in e.children_mut() {
        map_json_types(child, f);
    }
}

fn map_named(ty: &mut Type, f: &dyn Fn(&mut Ident)) {
    match ty {
        Type::Integer | Type::Decimal | Type::Money | Type::Boolean | Type::Date | Type::Duration | Type::Var(_) | Type::Location(_) => {}
        Type::Named(name) => f(name),
        Type::Tuple(types) => types.iter_mut().for_each(|t| map_named(t, f)),
        Type::List(t) | Type::Optional(t) => map_named(t, f),
        Type::Function(params, result) => {
            params.iter_mut().for_each(|(_, t)| map_named(t, f));
            map_named(result, f);
        }
    }
}

/// `use super::a::{...}` for the items of every imported module.
pub fn imports(imports: &[Import], snake_case: fn(&Ident) -> Ident) -> TokenStream {
    let mut out = TokenStream::new();
    for import in imports {
        let module = import.module.to_string();
        let path = rust_module(&module);
        let mut uses = Vec::new();
        let original = |mangled: &Ident| {
            let text = mangled.to_string();
            let prefix_len = module.len() + 2;
            Ident::new(&text[prefix_len..], mangled.span())
        };
        for item in &import.items {
            match item {
                Item::Structure(s) => {
                    let (o, m) = (original(&s.name), &s.name);
                    uses.push(quote!(#o as #m));
                }
                Item::Enumeration(e) if !e.builtin => {
                    let (o, m) = (original(&e.name), &e.name);
                    uses.push(quote!(#o as #m));
                }
                Item::ScopeDecl(d) => {
                    let (o, m) = (original(&d.name), &d.name);
                    let (oi, mi) = (format_ident!("{}In", o), format_ident!("{}In", m));
                    let (oo, mo) = (format_ident!("{}Out", o), format_ident!("{}Out", m));
                    let (of, mf) = (snake_case(&o), snake_case(m));
                    uses.push(quote!(#o as #m, #oi as #mi, #oo as #mo, #of as #mf));
                }
                Item::TopDef(t) => {
                    let (o, m) = (original(&t.name), &t.name);
                    uses.push(quote!(#o as #m));
                }
                _ => {}
            }
        }
        out.extend(quote! {
            #[allow(unused_imports, non_camel_case_types)]
            use super::#path::{#(#uses),*};
        });
    }
    out
}

/// The `macro_rules!` through which other modules load this one's
/// declarations, written back in Catala syntax.
pub fn interface(program_module: &Ident, usings: &[(Ident, Ident)], interfaces: &TokenStream, items: &[&Item], public: &[String]) -> TokenStream {
    let mut text = String::new();
    for (real, alias) in usings {
        text.push_str(&format!("> Using {real} as {alias}\n"));
    }
    let mut private: Vec<String> = Vec::new();
    let mut printed: Vec<String> = Vec::new();
    for item in items {
        let Some(name) = crate::parse::declared_name(item).map(|n| n.to_string()) else { continue };
        if !public.contains(&name) {
            if !private.contains(&name) {
                private.push(name);
            }
            continue;
        }
        if printed.contains(&name) {
            continue;
        }
        printed.push(name);
    }
    if !private.is_empty() {
        let names: Vec<String> = private.iter().map(|n| format!("[{n}]")).collect();
        text.push_str(&format!("> Private {}\n", names.join(" ")));
    }
    let mut printed: Vec<String> = Vec::new();
    for item in items {
        let Some(name) = crate::parse::declared_name(item).map(|n| n.to_string()) else { continue };
        if !public.contains(&name) || printed.contains(&name) {
            continue;
        }
        printed.push(name);
        match item {
            Item::Structure(s) if s.external => {
                text.push_str(&format!("declaration type {}: external\n", s.name));
            }
            Item::Structure(s) => {
                text.push_str(&format!("declaration structure {}:\n", s.name));
                for (f, t) in &s.fields {
                    text.push_str(&format!("  data {f} content {t}\n"));
                }
            }
            Item::Enumeration(e) if !e.builtin => {
                text.push_str(&format!("declaration enumeration {}:\n", e.name));
                for (c, t) in &e.cases {
                    match t {
                        Some(t) => text.push_str(&format!("  -- {c} content {t}\n")),
                        None => text.push_str(&format!("  -- {c}\n")),
                    }
                }
            }
            Item::ScopeDecl(d) => {
                text.push_str(&format!("declaration scope {}:\n", d.name));
                // Variables with states appear once, as callers see them.
                let mut fields: Vec<&Ident> = Vec::new();
                for v in &d.vars {
                    if !fields.contains(&v.field()) {
                        fields.push(v.field());
                    }
                }
                for field in fields {
                    let vars: Vec<&ScopeVar> = d.vars.iter().filter(|v| v.field() == field).collect();
                    let input = vars.iter().any(|v| v.kind == VarKind::Input);
                    let context = vars.iter().any(|v| v.context);
                    let output = vars.iter().any(|v| v.is_output());
                    let io = match (input, context, output) {
                        (true, _, true) => "input output",
                        (true, _, false) => "input",
                        (_, true, true) => "context output",
                        (_, true, false) => "context",
                        (_, _, true) => "output",
                        _ => continue,
                    };
                    let v = vars[0];
                    let ty = if v.condition {
                        match &v.ty {
                            Type::Function(params, _) => {
                                let params: Vec<String> = params.iter().map(|(n, t)| format!("{n} content {t}")).collect();
                                format!("condition depends on {}", params.join(", "))
                            }
                            _ => "condition".to_string(),
                        }
                    } else {
                        format!("content {}", v.ty)
                    };
                    text.push_str(&format!("  {io} {field} {ty}\n"));
                }
                for s in &d.subscopes {
                    let out = if s.output { "output " } else { "" };
                    text.push_str(&format!("  {out}{} scope {}\n", s.name, s.scope));
                }
            }
            Item::TopDef(t) => {
                text.push_str(&format!("declaration {} content {} equals impossible\n", t.name, t.ty));
            }
            _ => {}
        }
    }
    let declarations: TokenStream = text.parse().expect("interface tokens");
    let name = program_module;
    quote! {
        #[doc(hidden)]
        #[allow(unused_macros)]
        macro_rules! __rustala_interface {
            ($($rest:tt)*) => {
                ::rustala::rustala! { @interface #name { #declarations } #interfaces $($rest)* }
            };
        }
        #[allow(unused_imports)]
        pub(crate) use __rustala_interface;
    }
}

/// A type written without its module, as Catala allows when no type of
/// the block has that name: `content Mod_def` for `Mod_def.Mod_def`.
pub fn resolve_unqualified(items: &mut [Item], imports: &[Import]) -> syn::Result<()> {
    let mut local: HashSet<String> = HashSet::new();
    for item in items.iter() {
        match item {
            Item::Structure(s) => local.insert(s.name.to_string()),
            Item::Enumeration(e) => local.insert(e.name.to_string()),
            Item::ScopeDecl(d) => local.insert(d.name.to_string()),
            _ => false,
        };
    }
    let mut imported: HashMap<String, Vec<Ident>> = HashMap::new();
    for import in imports {
        let prefix_len = import.module.to_string().len() + 2;
        for item in &import.items {
            let name = match item {
                Item::Structure(s) => &s.name,
                Item::Enumeration(e) if !e.builtin => &e.name,
                Item::ScopeDecl(d) => &d.name,
                _ => continue,
            };
            imported.entry(name.to_string()[prefix_len..].to_string()).or_default().push(name.clone());
        }
    }
    let error: RefCell<Option<syn::Error>> = RefCell::new(None);
    let rename = |name: &mut Ident| {
        if local.contains(&name.to_string()) {
            return;
        }
        match imported.get(&name.to_string()).map(|v| v.as_slice()) {
            Some([only]) => *name = Ident::new(&only.to_string(), name.span()),
            Some(_) => {}
            None => {
                if let Some(import) = imports.iter().find(|i| i.private.contains(&name.to_string())) {
                    error.borrow_mut().get_or_insert(private_error(&import.module.to_string(), name));
                }
            }
        }
    };
    for item in items.iter_mut() {
        match item {
            Item::Structure(s) => s.fields.iter_mut().for_each(|(_, t)| map_named(t, &rename)),
            Item::Enumeration(e) => e.cases.iter_mut().flat_map(|(_, t)| t.as_mut()).for_each(|t| map_named(t, &rename)),
            Item::ScopeDecl(d) => d.vars.iter_mut().for_each(|v| map_named(&mut v.ty, &rename)),
            Item::TopDef(t) => {
                map_named(&mut t.ty, &rename);
                map_json_types(&mut t.body, &rename);
            }
            Item::ScopeBlock(b) => {
                for d in &mut b.definitions {
                    if let Some(c) = &mut d.condition {
                        map_json_types(c, &rename);
                    }
                    map_json_types(&mut d.consequence, &rename);
                }
                b.assertions.iter_mut().for_each(|a| map_json_types(&mut a.check, &rename));
            }
        }
    }
    match error.into_inner() {
        Some(err) => Err(err),
        None => Ok(()),
    }
}

