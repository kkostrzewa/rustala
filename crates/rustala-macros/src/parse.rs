//! Parser from Rust tokens to the Rustala syntax tree.
//!
//! Catala's grammar is driven by keywords, so the parser never needs
//! indentation: each item starts with `declaration`, `scope`, `label`,
//! `exception` or `definition`, and an expression ends at the first token
//! that cannot continue it.

use proc_macro2::Span;
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Expr as RustExpr, Ident, Lit, LitFloat, LitInt, Meta, Result, Token};

use crate::ast::*;

/// Words that cannot be used as variable names in an expression.
const KEYWORDS: &[&str] = &[
    "declaration", "structure", "scope", "data", "content", "input", "internal", "output", "context",
    "label", "exception", "definition", "rule", "under", "condition", "consequence", "equals", "fulfilled",
    "if", "then", "else", "and", "or", "xor", "not", "true", "false", "enumeration", "match", "with", "pattern",
    "anything", "impossible", "let", "in", "of", "depends", "year", "month", "day", "assertion",
    "contains", "sum", "for", "all", "exists", "among", "combine", "to", "such", "that", "sort",
    "maximum", "minimum", "is", "initially", "but", "replace", "state",
];

/// Whether the next identifiers are `words`, as for Catala's tokens of
/// several words such as `or if list empty` or `map each`.
fn peek_words(input: ParseStream, words: &[&str]) -> bool {
    let mut cursor = input.cursor();
    for word in words {
        match cursor.ident() {
            Some((ident, next)) if ident == word => cursor = next,
            _ => return false,
        }
    }
    true
}

fn words(input: ParseStream, words: &[&str]) -> Result<Span> {
    let mut span = None;
    for word in words {
        let s = kw(input, word)?;
        span.get_or_insert(s);
    }
    Ok(span.unwrap())
}

fn peek_kw(input: ParseStream, kw: &str) -> bool {
    input.cursor().ident().is_some_and(|(ident, _)| ident == kw)
}

/// `--`, which starts an enumeration case or a match arm. Rust sees two `-`.
fn peek_alt(input: ParseStream) -> bool {
    let Some((first, rest)) = input.cursor().punct() else { return false };
    first.as_char() == '-'
        && (first.spacing() == proc_macro2::Spacing::Joint || crate::modules::in_interface())
        && rest.punct().is_some_and(|(second, _)| second.as_char() == '-')
}

fn alt(input: ParseStream) -> Result<Span> {
    if !peek_alt(input) {
        return Err(input.error("expected `--`"));
    }
    let span = input.parse::<Token![-]>()?.span;
    input.parse::<Token![-]>()?;
    Ok(span)
}

/// Catala tells constructors from variables by case: constructors, like
/// enumeration and structure names, start with a capital letter.
fn is_uident(ident: &Ident) -> bool {
    ident.to_string().chars().next().is_some_and(|c| c.is_uppercase())
}

fn peek_uident(input: ParseStream) -> bool {
    input.cursor().ident().is_some_and(|(ident, _)| is_uident(&ident))
}

fn kw(input: ParseStream, kw: &str) -> Result<Span> {
    if peek_kw(input, kw) {
        Ok(Ident::parse_any(input)?.span())
    } else {
        Err(input.error(format!("expected `{kw}`")))
    }
}

/// A name chosen by the program (a variable, field, scope, structure or label).
fn name(input: ParseStream, what: &str) -> Result<Ident> {
    match input.cursor().ident() {
        Some((ident, _)) if KEYWORDS.contains(&ident.to_string().as_str()) => Err(syn::Error::new(
            ident.span(),
            format!("expected {what}, found the keyword `{ident}`"),
        )),
        Some(_) => Ident::parse_any(input),
        None => Err(input.error(format!("expected {what}"))),
    }
}

/// The text of `///` or `//!` comments, one entry per line.
fn doc_lines(attrs: &[Attribute]) -> Result<Vec<String>> {
    let mut lines = Vec::new();
    for attr in attrs {
        if !attr.path().is_ident("doc") {
            return Err(syn::Error::new_spanned(attr, "only doc comments are allowed here"));
        }
        if let Meta::NameValue(nv) = &attr.meta {
            if let RustExpr::Lit(lit) = &nv.value {
                if let Lit::Str(s) = &lit.lit {
                    let text = s.value();
                    for line in text.lines() {
                        lines.push(line.strip_prefix(' ').unwrap_or(line).to_string());
                    }
                    continue;
                }
            }
        }
        return Err(syn::Error::new_spanned(attr, "expected a doc comment"));
    }
    Ok(lines)
}

/// The attributes before an item: the text of its `///` comments (and
/// `#[doc = "..."]`), one entry per line. Other attributes, such as
/// `#[test]` or `#[passthrough.attr = "..."]`, are ignored.
fn item_attributes(input: ParseStream) -> Result<Vec<String>> {
    let mut lines = Vec::new();
    while input.peek(Token![#]) && input.peek2(syn::token::Bracket) {
        input.parse::<Token![#]>()?;
        let content;
        syn::bracketed!(content in input);
        let first = Ident::parse_any(&content)?;
        if first == "doc" && content.peek(Token![=]) && content.peek2(syn::LitStr) {
            content.parse::<Token![=]>()?;
            let text = content.parse::<syn::LitStr>()?.value();
            for line in text.lines() {
                lines.push(line.strip_prefix(' ').unwrap_or(line).to_string());
            }
        }
        content.parse::<proc_macro2::TokenStream>()?;
    }
    Ok(lines)
}

/// `Alias.` (or `Alias.Inner.` through the modules that one uses), when the
/// next names are modules: the module they lead to, consumed.
fn module_prefix(input: ParseStream) -> Result<Option<String>> {
    let mut module: Option<String> = None;
    while let Some((ident, _)) = input.cursor().ident() {
        if !input.peek2(Token![.]) {
            break;
        }
        let Some(real) = crate::modules::resolve_alias(module.as_deref(), &ident.to_string()) else { break };
        Ident::parse_any(input)?;
        input.parse::<Token![.]>()?;
        module = Some(real);
    }
    Ok(module)
}

/// A name, possibly qualified by a module: `S` or `Mod.S`.
fn qualified_name(input: ParseStream, what: &str) -> Result<Ident> {
    match module_prefix(input)? {
        Some(module) => crate::modules::mangle_public(&module, &Ident::parse_any(input)?),
        None => name(input, what),
    }
}

/// A module's `> Using` directives and declarations.
type Interface = (Vec<(Ident, Ident)>, Vec<String>, Vec<Item>);

/// `> Word`, as Catala writes module directives.
fn peek_directive(input: ParseStream, word: &str) -> bool {
    let fork = input.fork();
    fork.parse::<Token![>]>().is_ok() && peek_kw(&fork, word)
}

/// `> Using Name [as Alias]` directives.
fn parse_usings(input: ParseStream) -> Result<Vec<(Ident, Ident)>> {
    let mut usings = Vec::new();
    while peek_directive(input, "Using") {
        input.parse::<Token![>]>()?;
        kw(input, "Using")?;
        let real = Ident::parse_any(input)?;
        let alias = if input.peek(Token![as]) {
            input.parse::<Token![as]>()?;
            Ident::parse_any(input)?
        } else {
            real.clone()
        };
        usings.push((real, alias));
    }
    Ok(usings)
}

impl Parse for Program {
    fn parse(input: ParseStream) -> Result<Self> {
        use crate::modules::MODULES;
        MODULES.with(|m| m.borrow_mut().aliases.clear());
        // `@interface Name { ... }`: declarations of a module, put in front
        // of the block by that module's `__rustala_interface!`.
        let mut raw_interfaces: Vec<(Ident, proc_macro2::TokenStream)> = Vec::new();
        while input.peek(Token![@]) {
            let at = input.parse::<Token![@]>()?;
            let word = Ident::parse_any(input)?;
            let name = Ident::parse_any(input)?;
            let group: proc_macro2::Group = input.parse()?;
            if !raw_interfaces.iter().any(|(n, _)| *n == name) {
                let mut tokens = quote::quote!(#at #word #name);
                tokens.extend(std::iter::once(proc_macro2::TokenTree::Group(group)));
                raw_interfaces.push((name, tokens));
            }
        }
        let mut imports = Vec::new();
        let mut interfaces = proc_macro2::TokenStream::new();
        for (name, tokens) in &raw_interfaces {
            interfaces.extend(tokens.clone());
            let group = tokens.clone().into_iter().last().unwrap();
            let proc_macro2::TokenTree::Group(group) = group else { unreachable!() };
            // Tokens that went through `macro_rules!` may have lost the
            // spacing that tells `--` from `- -`; interfaces have no `- -`.
            MODULES.with(|m| m.borrow_mut().in_interface = true);
            // `Period` there is the module's own if it declares one.
            let parsed = crate::builtins::with_declared_types(group.stream(), || syn::parse::Parser::parse2(
                |input: ParseStream| -> Result<Interface> {
                    let usings = parse_usings(input)?;
                    // `> Private a b c`: names declared but not exported.
                    let mut private = Vec::new();
                    if peek_directive(input, "Private") {
                        input.parse::<Token![>]>()?;
                        kw(input, "Private")?;
                        while input.peek(syn::token::Bracket) {
                            let content;
                            syn::bracketed!(content in input);
                            private.push(Ident::parse_any(&content)?.to_string());
                        }
                    }
                    Ok((usings, private, parse_items(input, &mut Vec::new())?))
                },
                group.stream(),
            ));
            MODULES.with(|m| m.borrow_mut().in_interface = false);
            let (usings, private, items) = parsed?;
            MODULES.with(|m| {
                let mut m = m.borrow_mut();
                m.module_aliases.insert(name.to_string(), usings.iter().map(|(r, a)| (a.to_string(), r.to_string())).collect());
                m.private.insert(name.to_string(), private.iter().cloned().collect());
            });
            imports.push(Import { module: name.clone(), items: crate::modules::mangle_import(name, items), private });
        }
        // `//!` comments: the document's preamble. Accepted and not used yet.
        doc_lines(&input.call(Attribute::parse_inner)?)?;
        let mut module = None;
        let mut external = false;
        if peek_directive(input, "Module") {
            input.parse::<Token![>]>()?;
            kw(input, "Module")?;
            module = Some(Ident::parse_any(input)?);
            if peek_kw(input, "external") {
                kw(input, "external")?;
                external = true;
            }
        }
        let usings = parse_usings(input)?;
        let missing = usings.iter().map(|(real, _)| real).find(|real| !raw_interfaces.iter().any(|(n, _)| n == *real)).cloned();
        if missing.is_some() {
            input.parse::<proc_macro2::TokenStream>()?;
            return Ok(Program { items: Vec::new(), module, external, usings, imports, interfaces, missing, public: Vec::new() });
        }
        MODULES.with(|m| m.borrow_mut().aliases = usings.iter().map(|(r, a)| (a.to_string(), r.to_string())).collect());
        let mut public = Vec::new();
        let items = parse_items(input, &mut public)?;
        Ok(Program { items, module, external, usings, imports, interfaces, missing, public })
    }
}

/// The name an item declares, if any.
pub fn declared_name(item: &Item) -> Option<&Ident> {
    match item {
        Item::Structure(s) => Some(&s.name),
        Item::Enumeration(e) => Some(&e.name),
        Item::ScopeDecl(d) => Some(&d.name),
        Item::TopDef(t) => Some(&t.name),
        Item::ScopeBlock(_) => None,
    }
}

/// Items, and in `public` the names declared inside `metadata { ... }`:
/// Catala's ```catala-metadata blocks, the part of a module others can use.
fn parse_items(input: ParseStream, public: &mut Vec<String>) -> Result<Vec<Item>> {
    let mut items = Vec::new();
    while !input.is_empty() {
        if peek_kw(input, "metadata") && input.peek2(syn::token::Brace) {
            kw(input, "metadata")?;
            let content;
            syn::braced!(content in input);
            let inner = parse_items(&content, public)?;
            public.extend(inner.iter().filter_map(declared_name).map(|n| n.to_string()));
            items.extend(inner);
            continue;
        }
        let docs = item_attributes(input)?;
        if peek_kw(input, "declaration") {
            kw(input, "declaration")?;
            if peek_kw(input, "structure") {
                items.push(Item::Structure(parse_structure(input, docs)?));
            } else if peek_kw(input, "type") {
                kw(input, "type")?;
                let name = name(input, "a type name")?;
                input.parse::<Token![:]>()?;
                kw(input, "external")?;
                items.push(Item::Structure(StructDecl { docs, name, fields: Vec::new(), external: true }));
            } else if peek_kw(input, "enumeration") {
                items.push(Item::Enumeration(parse_enumeration(input, docs)?));
            } else if peek_kw(input, "scope") {
                items.push(Item::ScopeDecl(parse_scope_decl(input, docs)?));
            } else if input.cursor().ident().is_some() {
                items.push(Item::TopDef(parse_topdef(input, docs)?));
            } else {
                return Err(input.error(
                    "expected `structure`, `enumeration`, `scope` or the name of a top-level definition after `declaration`",
                ));
            }
        } else if peek_kw(input, "scope") {
            items.push(Item::ScopeBlock(parse_scope_block(input, docs)?));
        } else {
            return Err(input.error("expected `declaration`, `scope` or `metadata { ... }`"));
        }
    }
    Ok(items)
}

thread_local! {
    /// Numbers the type variables of bare `anything`s.
    static FRESH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn parse_type(input: ParseStream) -> Result<Type> {
    // Attributes on a type, such as `content #[x] integer`, are ignored.
    parse_catala_attributes(input)?;
    if input.peek(syn::token::Paren) {
        let content;
        syn::parenthesized!(content in input);
        let mut types = vec![parse_type(&content)?];
        while content.peek(Token![,]) {
            content.parse::<Token![,]>()?;
            types.push(parse_type(&content)?);
        }
        if !content.is_empty() {
            return Err(content.error("expected `,` or `)`"));
        }
        return Ok(if types.len() == 1 { types.pop().unwrap() } else { Type::Tuple(types) });
    }
    if peek_words(input, &["list", "of"]) {
        words(input, &["list", "of"])?;
        return Ok(Type::List(Box::new(parse_type(input)?)));
    }
    if peek_words(input, &["optional", "of"]) {
        words(input, &["optional", "of"])?;
        return Ok(Type::Optional(Box::new(parse_type(input)?)));
    }
    if peek_kw(input, "anything") {
        let span = kw(input, "anything")?;
        if peek_words(input, &["of", "type"]) {
            words(input, &["of", "type"])?;
            return Ok(Type::Var(name(input, "a type variable")?));
        }
        // Each bare `anything` is a type of its own.
        let n = FRESH.with(|n| {
            n.set(n.get() + 1);
            n.get()
        });
        return Ok(Type::Var(Ident::new(&format!("anything_{n}"), span)));
    }
    if let Some((first, _)) = input.cursor().ident() {
        if crate::builtins::is_module(&first.to_string()) && input.peek2(Token![.]) {
            let ident = name(input, "a type")?;
            input.parse::<Token![.]>()?;
            let ty = name(input, "a type")?;
            return match crate::builtins::stdlib_type(&ident.to_string(), &ty.to_string()) {
                Some(internal) => Ok(Type::Named(Ident::new(&internal.to_string(), ty.span()))),
                None => Err(syn::Error::new(ty.span(), format!("`{ident}.{ty}` is not a type of Catala's standard library that rustala supports"))),
            };
        }
    }
    let ident = qualified_name(input, "a type")?;
    Ok(match ident.to_string().as_str() {
        "integer" => Type::Integer,
        "decimal" => Type::Decimal,
        "money" => Type::Money,
        "boolean" => Type::Boolean,
        "date" => Type::Date,
        "duration" => Type::Duration,
        "code_location" => Type::Location(false),
        _ => match crate::builtins::eponymous_struct(&ident) {
            Some(internal) => Type::Named(internal),
            None => Type::Named(ident),
        },
    })
}

/// `content T`'s type, followed by `depends on x content A, y content B` for
/// a function. The parameters may also be written in parentheses.
fn parse_content(input: ParseStream) -> Result<Type> {
    let ty = parse_type(input)?;
    parse_depends_on(input, ty)
}

fn parse_depends_on(input: ParseStream, result: Type) -> Result<Type> {
    if !peek_kw(input, "depends") {
        return Ok(result);
    }
    Ident::parse_any(input)?;
    kw(input, "on")?;
    let params = if input.peek(syn::token::Paren) {
        let content;
        syn::parenthesized!(content in input);
        let params = parse_params(&content)?;
        if !content.is_empty() {
            return Err(content.error("expected `,` or `)`"));
        }
        params
    } else {
        parse_params(input)?
    };
    Ok(Type::Function(params, Box::new(result)))
}

fn parse_params(input: ParseStream) -> Result<Vec<(Ident, Type)>> {
    let mut params = Vec::new();
    loop {
        let implicit = implicit_position_argument(input)?;
        let param = name(input, "a parameter name")?;
        kw(input, "content")?;
        let ty = parse_type(input)?;
        let ty = match ty {
            Type::Location(_) if implicit => Type::Location(true),
            _ if implicit => {
                return Err(syn::Error::new(param.span(), "an `#[implicit_position_argument]` must have type `code_location`"))
            }
            ty => ty,
        };
        params.push((param, ty));
        if !input.peek(Token![,]) {
            return Ok(params);
        }
        input.parse::<Token![,]>()?;
    }
}

/// Skips the attributes before a parameter, and says whether one of them is
/// `#[implicit_position_argument]`.
fn implicit_position_argument(input: ParseStream) -> Result<bool> {
    let fork = input.fork();
    let mut implicit = false;
    while fork.peek(Token![#]) && fork.peek2(syn::token::Bracket) {
        fork.parse::<Token![#]>()?;
        let content;
        syn::bracketed!(content in fork);
        let tokens: proc_macro2::TokenStream = content.parse()?;
        if tokens.to_string() == "implicit_position_argument" {
            implicit = true;
        }
    }
    parse_catala_attributes(input)?;
    Ok(implicit)
}

/// `x content T equals e`, after `declaration`; `T` may be a function
/// type with `depends on`.
fn parse_topdef(input: ParseStream, docs: Vec<String>) -> Result<TopDef> {
    let name = name(input, "a structure, enumeration, scope or top-level definition")?;
    if peek_kw(input, "condition") {
        return Err(input.error("a top-level definition is declared with `content <type>`, not `condition`"));
    }
    kw(input, "content")?;
    let ty = parse_content(input)?;
    // `declaration x content t` alone: a signature, defined elsewhere in the
    // block (Catala puts it in the metadata to export only the signature).
    if !peek_kw(input, "equals") {
        let span = name.span();
        return Ok(TopDef { docs, rust_name: name.clone(), name, ty, body: Expr::Impossible(span, None), signature: true });
    }
    kw(input, "equals")?;
    let body = parse_expr(input)?;
    Ok(TopDef { docs, rust_name: name.clone(), name, ty, body, signature: false })
}

fn parse_structure(input: ParseStream, docs: Vec<String>) -> Result<StructDecl> {
    kw(input, "structure")?;
    let name = name(input, "a structure name")?;
    input.parse::<Token![:]>()?;
    let mut fields = Vec::new();
    while attributes_before(input, |i| peek_kw(i, "data"))? {
        kw(input, "data")?;
        let field = self::name(input, "a field name")?;
        kw(input, "content")?;
        fields.push((field, parse_content(input)?));
    }
    Ok(StructDecl { docs, name, fields, external: false })
}

fn parse_enumeration(input: ParseStream, docs: Vec<String>) -> Result<EnumDecl> {
    kw(input, "enumeration")?;
    let name = name(input, "an enumeration name")?;
    input.parse::<Token![:]>()?;
    let mut cases = Vec::new();
    while attributes_before(input, peek_alt)? {
        alt(input)?;
        let case = constructor_name(input)?;
        let content = if peek_kw(input, "content") {
            kw(input, "content")?;
            Some(parse_type(input)?)
        } else {
            None
        };
        cases.push((case, content));
    }
    if cases.is_empty() {
        return Err(syn::Error::new(
            name.span(),
            format!("No cases defined for enumeration {name}. Please define at least one."),
        ));
    }
    Ok(EnumDecl { docs, name, cases, builtin: false })
}

fn constructor_name(input: ParseStream) -> Result<Ident> {
    if !peek_uident(input) {
        return Err(input.error("expected a constructor: a name starting with a capital letter"));
    }
    Ident::parse_any(input)
}

/// `Case`, `Enum.Case`, `Module.Enum.Case` or `Module.Case`.
fn parse_constructor(input: ParseStream) -> Result<Constructor> {
    if let Some(module) = module_prefix(input)? {
        let first = constructor_name(input)?;
        if !input.peek(Token![.]) {
            return Ok(Constructor { enumeration: None, module: Some(module), case: first });
        }
        let enumeration = crate::modules::mangle_public(&module, &first)?;
        input.parse::<Token![.]>()?;
        return Ok(Constructor { enumeration: Some(enumeration), module: None, case: constructor_name(input)? });
    }
    let first = constructor_name(input)?;
    if crate::builtins::is_module(&first.to_string()) && input.peek(Token![.]) {
        let fork = input.fork();
        fork.parse::<Token![.]>()?;
        if constructor_name(&fork).is_ok() && fork.peek(Token![.]) {
            input.parse::<Token![.]>()?;
            let enumeration: Ident = Ident::parse_any(input)?;
            input.parse::<Token![.]>()?;
            let case = constructor_name(input)?;
            let Some(internal) = crate::builtins::enum_type(&first.to_string(), &enumeration.to_string()) else {
                return Err(syn::Error::new(
                    enumeration.span(),
                    format!("`{first}.{enumeration}` is not an enumeration of Catala's standard library that rustala supports"),
                ));
            };
            let internal = Ident::new(&internal.to_string(), enumeration.span());
            return Ok(Constructor { enumeration: Some(internal), module: None, case });
        }
    }
    if input.peek(Token![.]) {
        let fork = input.fork();
        fork.parse::<Token![.]>()?;
        if peek_uident(&fork) {
            input.parse::<Token![.]>()?;
            let case = constructor_name(input)?;
            return Ok(Constructor { enumeration: Some(first), module: None, case });
        }
    }
    Ok(Constructor { enumeration: None, module: None, case: first })
}

/// `Case`, `Case content x` or `Case content (x, y)`.
fn parse_pattern(input: ParseStream) -> Result<Pattern> {
    let constructor = parse_constructor(input)?;
    let binding = if peek_kw(input, "content") {
        kw(input, "content")?;
        if input.peek(syn::token::Paren) {
            let span = input.span();
            let content;
            syn::parenthesized!(content in input);
            let mut names = vec![name(&content, "a variable name")?];
            while content.peek(Token![,]) {
                content.parse::<Token![,]>()?;
                names.push(name(&content, "a variable name")?);
            }
            if !content.is_empty() {
                return Err(content.error("expected `,` or `)`"));
            }
            if names.len() == 1 {
                Binding::One(names.pop().unwrap())
            } else {
                Binding::Tuple(names, span)
            }
        } else {
            Binding::One(name(input, "a variable name")?)
        }
    } else {
        Binding::None
    };
    Ok(Pattern { constructor, binding })
}

/// `p1 or p2 or ...`.
fn parse_patterns(input: ParseStream) -> Result<Vec<Pattern>> {
    let mut patterns = vec![parse_pattern(input)?];
    while peek_kw(input, "or") {
        kw(input, "or")?;
        patterns.push(parse_pattern(input)?);
    }
    Ok(patterns)
}

fn parse_match(input: ParseStream) -> Result<Expr> {
    let span = kw(input, "match")?;
    let scrutinee = parse_expr(input)?;
    kw(input, "with")?;
    kw(input, "pattern")?;
    let mut arms = Vec::new();
    while peek_alt(input) {
        let span = alt(input)?;
        let patterns = if peek_kw(input, "anything") {
            kw(input, "anything")?;
            Vec::new()
        } else {
            parse_patterns(input)?
        };
        input.parse::<Token![:]>()?;
        let body = parse_expr(input)?;
        arms.push(Arm { patterns, body, span });
    }
    if arms.is_empty() {
        return Err(input.error("expected `--`: a match needs at least one case"));
    }
    Ok(Expr::Match(Box::new(scrutinee), arms, span))
}

fn parse_scope_decl(input: ParseStream, docs: Vec<String>) -> Result<ScopeDecl> {
    kw(input, "scope")?;
    let name = name(input, "a scope name")?;
    input.parse::<Token![:]>()?;
    let mut vars = Vec::new();
    let mut subscopes = Vec::new();
    loop {
        attributes_before(input, |i| {
            ["input", "internal", "output", "context"].iter().any(|k| peek_kw(i, k))
                || (self::name(i, "").is_ok() && peek_kw(i, "scope"))
        })?;
        // `sub scope Callee` and `output sub scope Callee`.
        let fork = input.fork();
        let output = peek_kw(&fork, "output") && kw(&fork, "output").is_ok();
        if self::name(&fork, "").is_ok() && peek_kw(&fork, "scope") {
            if output {
                kw(input, "output")?;
            }
            let sub = self::name(input, "a sub-scope name")?;
            kw(input, "scope")?;
            let scope = qualified_name(input, "a scope name")?;
            subscopes.push(SubScope { name: sub, scope, output });
            continue;
        }
        let (kind, context, input_output) = if peek_kw(input, "input") {
            kw(input, "input")?;
            if peek_kw(input, "output") {
                kw(input, "output")?;
                (VarKind::Input, false, true)
            } else {
                (VarKind::Input, false, false)
            }
        } else if peek_kw(input, "internal") {
            kw(input, "internal")?;
            (VarKind::Internal, false, false)
        } else if peek_kw(input, "output") {
            kw(input, "output")?;
            (VarKind::Output, false, false)
        } else if peek_kw(input, "context") {
            kw(input, "context")?;
            if peek_kw(input, "output") {
                kw(input, "output")?;
                (VarKind::Output, true, false)
            } else {
                (VarKind::Internal, true, false)
            }
        } else {
            break;
        };
        let var = self::name(input, "a variable name")?;
        let (ty, condition) = if peek_kw(input, "condition") {
            kw(input, "condition")?;
            (parse_depends_on(input, Type::Boolean)?, true)
        } else {
            kw(input, "content")?;
            (parse_content(input)?, false)
        };
        let mut states = Vec::new();
        while peek_kw(input, "state") {
            kw(input, "state")?;
            states.push(self::name(input, "a state name")?);
        }
        vars.push(ScopeVar { kind, context, condition, input_output, name: var, ty, states, state_of: None });
    }
    Ok(ScopeDecl { docs, name, vars, subscopes })
}

fn parse_scope_block(input: ParseStream, docs: Vec<String>) -> Result<ScopeBlock> {
    kw(input, "scope")?;
    let name = name(input, "a scope name")?;
    // `scope S under condition c:`: `c` is added to the condition of every
    // definition and assertion of the block, as Catala does. Kept as tokens
    // and parsed again for each of them.
    let precondition = if peek_kw(input, "under") {
        let span = kw(input, "under")?;
        kw(input, "condition")?;
        let start = input.fork();
        parse_expr(input)?;
        let mut tokens = proc_macro2::TokenStream::new();
        let mut cursor = start.cursor();
        while cursor != input.cursor() {
            let Some((tree, next)) = cursor.token_tree() else { break };
            tokens.extend(std::iter::once(tree));
            cursor = next;
        }
        Some((tokens, span))
    } else {
        None
    };
    input.parse::<Token![:]>()?;
    let mut definitions = Vec::new();
    let mut rounding = Vec::new();
    let mut assertions = Vec::new();
    loop {
        // Catala accepts `#[error.message = "..."]` before any item, and
        // ignores it (with a warning) on anything but an assertion. Doc
        // comments before the next `scope` belong to that block.
        let fork = input.fork();
        parse_catala_attributes(&fork)?;
        let item_follows =
            ["assertion", "label", "exception", "definition", "rule", "date"].iter().any(|k| peek_kw(&fork, k));
        if !item_follows {
            break;
        }
        let message = parse_catala_attributes(input)?;
        if peek_kw(input, "assertion") {
            let span = kw(input, "assertion")?;
            let check = parse_expr(input)?;
            assertions.push(Assertion { check, message, span });
        } else if ["label", "exception", "definition", "rule"].iter().any(|k| peek_kw(input, k)) {
            definitions.push(parse_def(input)?);
        } else if peek_kw(input, "date") {
            let span = kw(input, "date")?;
            let round = kw(input, "round")?;
            let mode = if peek_kw(input, "up") {
                Rounding::Up
            } else if peek_kw(input, "down") {
                Rounding::Down
            } else {
                return Err(input.error("Expected the form 'date round up' or 'date round down'"));
            };
            let last = Ident::parse_any(input)?.span();
            rounding.push((mode, span.join(round).and_then(|s| s.join(last)).unwrap_or(span)));
        } else {
            break;
        }
    }
    if let Some((tokens, span)) = precondition {
        let precondition = || syn::parse::Parser::parse2(parse_expr, tokens.clone());
        for def in &mut definitions {
            let pre = precondition()?;
            def.condition = Some(match def.condition.take() {
                Some(own) => Expr::Binary(BinOp::And, Box::new(pre), Box::new(own), span),
                None => pre,
            });
        }
        // An assertion holds where the precondition does not.
        for assertion in &mut assertions {
            let check = std::mem::replace(&mut assertion.check, Expr::Bool(true, span));
            assertion.check = Expr::If(Box::new(precondition()?), Box::new(check), Box::new(Expr::Bool(true, span)));
        }
    }
    Ok(ScopeBlock { docs, name, definitions, rounding, assertions })
}

fn parse_def(input: ParseStream) -> Result<Def> {
    let span = input.span();
    let label = if peek_kw(input, "label") {
        kw(input, "label")?;
        Some(name(input, "a label")?)
    } else {
        None
    };
    let exception = if peek_kw(input, "exception") {
        let span = kw(input, "exception")?;
        let label = if peek_kw(input, "definition") || peek_kw(input, "rule") {
            None
        } else {
            Some(name(input, "the label of the definition this is an exception to")?)
        };
        Some(Exception { label, span })
    } else {
        None
    };
    let is_rule = peek_kw(input, "rule");
    if is_rule {
        kw(input, "rule")?;
    } else {
        kw(input, "definition")?;
    }
    let mut variable = name(input, "a variable name")?;
    let mut subscope = None;
    if input.peek(Token![.]) {
        input.parse::<Token![.]>()?;
        subscope = Some(std::mem::replace(&mut variable, name(input, "a variable of the sub-scope")?));
    }
    let params = if peek_kw(input, "of") {
        kw(input, "of")?;
        let mut params = vec![name(input, "a parameter name")?];
        while input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
            params.push(name(input, "a parameter name")?);
        }
        Some(params)
    } else {
        None
    };
    let state = if peek_kw(input, "state") {
        kw(input, "state")?;
        Some(name(input, "a state name")?)
    } else {
        None
    };
    let condition = if peek_kw(input, "under") {
        kw(input, "under")?;
        kw(input, "condition")?;
        let condition = parse_expr(input)?;
        kw(input, "consequence")?;
        Some(condition)
    } else {
        None
    };
    let consequence = if is_rule {
        let span = input.span();
        let fulfilled = if peek_kw(input, "not") {
            kw(input, "not")?;
            false
        } else {
            true
        };
        kw(input, "fulfilled")?;
        Expr::Bool(fulfilled, span)
    } else {
        kw(input, "equals")?;
        parse_expr(input)?
    };
    Ok(Def { label, exception, subscope, variable, params, state, condition, consequence, span })
}

// Expressions, loosest binding first: or, and, not, comparison, + -, * /,
// unary minus, function call (`f of x`), field access.

fn parse_expr(input: ParseStream) -> Result<Expr> {
    let message = parse_catala_attributes(input)?;
    if peek_kw(input, "assertion") {
        let span = kw(input, "assertion")?;
        let check = parse_expr(input)?;
        kw(input, "in")?;
        let body = parse_expr(input)?;
        return Ok(Expr::Assert(Box::new(Assertion { check, message, span }), Box::new(body)));
    }
    if message.is_some() && peek_kw(input, "impossible") {
        return Ok(Expr::Impossible(kw(input, "impossible")?, message));
    }
    if peek_kw(input, "if") {
        kw(input, "if")?;
        let condition = parse_expr(input)?;
        kw(input, "then")?;
        let then = parse_expr(input)?;
        kw(input, "else")?;
        let otherwise = parse_expr(input)?;
        return Ok(Expr::If(Box::new(condition), Box::new(then), Box::new(otherwise)));
    }
    if peek_kw(input, "let") {
        kw(input, "let")?;
        let local = parse_binder(input)?;
        kw(input, "equals")?;
        let value = parse_expr(input)?;
        kw(input, "in")?;
        let body = parse_expr(input)?;
        return Ok(Expr::Let(local, Box::new(value), Box::new(body)));
    }
    parse_or(input)
}

/// The logical operator that comes next, if any: `and` (not `and then`),
/// `or` (not `or if list empty`) or `xor`.
fn peek_logical(input: ParseStream) -> Option<BinOp> {
    if peek_kw(input, "and") && !peek_words(input, &["and", "then"]) {
        Some(BinOp::And)
    } else if peek_kw(input, "or") && !peek_words(input, &["or", "if", "list", "empty"]) {
        Some(BinOp::Or)
    } else if peek_kw(input, "xor") {
        Some(BinOp::Xor)
    } else {
        None
    }
}

/// `a and b and c`, `a or b`, `a xor b`. As in Catala, `and`, `or` and `xor`
/// have the same precedence, and mixing them needs parentheses.
fn parse_or(input: ParseStream) -> Result<Expr> {
    let first = parse_and_operand(input)?;
    let mut rest = Vec::new();
    let mut first_op: Option<(BinOp, Span)> = None;
    while let Some(op) = peek_logical(input) {
        let span = Ident::parse_any(input)?.span();
        match &first_op {
            Some((first, first_span)) if *first != op => {
                let mut err = syn::Error::new(span, "Mixing `and`, `or` and `xor` needs parentheses to say which comes first");
                err.combine(syn::Error::new(*first_span, "the other operator"));
                return Err(err);
            }
            Some(_) => {}
            None => first_op = Some((op, span)),
        }
        rest.push((span, parse_and_operand(input)?));
    }
    let Some((op, _)) = first_op else { return Ok(first) };
    // Right-associative, as in Catala: `a and (b and c)`.
    let mut operands = vec![first];
    let mut spans = Vec::new();
    for (span, e) in rest {
        spans.push(span);
        operands.push(e);
    }
    let mut right = operands.pop().unwrap();
    while let (Some(left), Some(span)) = (operands.pop(), spans.pop()) {
        right = Expr::Binary(op, Box::new(left), Box::new(right), span);
    }
    Ok(right)
}

/// In `e with pattern C content x and x > 1`, everything after `and` can read
/// `x` (Catala's `and` is right-associative).
fn parse_and_operand(input: ParseStream) -> Result<Expr> {
    let mut operand = parse_not(input)?;
    if let Expr::TestPattern(_, patterns, condition @ None, _) = &mut operand {
        if patterns.iter().any(|p| !p.binding.names().is_empty()) && peek_kw(input, "and") && !peek_words(input, &["and", "then"]) {
            kw(input, "and")?;
            *condition = Some(Box::new(parse_or(input)?));
        }
    }
    Ok(operand)
}

fn parse_not(input: ParseStream) -> Result<Expr> {
    if peek_kw(input, "not") {
        let span = kw(input, "not")?;
        return Ok(Expr::Not(Box::new(parse_not(input)?), span));
    }
    parse_comparison(input)
}

fn parse_comparison(input: ParseStream) -> Result<Expr> {
    let left = parse_additive(input)?;
    let span = input.span();
    // Two-character operators first: `>` also matches the start of `>=`.
    let op = if input.peek(Token![>=]) {
        input.parse::<Token![>=]>()?;
        BinOp::Ge
    } else if input.peek(Token![<=]) {
        input.parse::<Token![<=]>()?;
        BinOp::Le
    } else if input.peek(Token![!=]) {
        input.parse::<Token![!=]>()?;
        BinOp::Ne
    } else if input.peek(Token![==]) {
        return Err(input.error("Catala writes equality as `=`, not `==`"));
    } else if input.peek(Token![>]) {
        input.parse::<Token![>]>()?;
        BinOp::Gt
    } else if input.peek(Token![<]) {
        input.parse::<Token![<]>()?;
        BinOp::Lt
    } else if input.peek(Token![=]) {
        input.parse::<Token![=]>()?;
        BinOp::Eq
    } else {
        return Ok(left);
    };
    typed_suffix(input)?;
    Ok(Expr::Binary(op, Box::new(left), Box::new(parse_additive(input)?), span))
}

fn parse_additive(input: ParseStream) -> Result<Expr> {
    let mut left = parse_multiplicative(input)?;
    loop {
        let span = input.span();
        if peek_concat(input) {
            input.parse::<Token![+]>()?;
            input.parse::<Token![+]>()?;
            let right = parse_multiplicative(input)?;
            left = Expr::ListOp(Box::new(ListOp::Concat(left, right)), span);
            continue;
        }
        let op = if input.peek(Token![+]) {
            input.parse::<Token![+]>()?;
            BinOp::Add
        } else if input.peek(Token![-]) && !input.peek(Token![->]) && !peek_alt(input) {
            input.parse::<Token![-]>()?;
            BinOp::Sub
        } else {
            return Ok(left);
        };
        typed_suffix(input)?;
        left = Expr::Binary(op, Box::new(left), Box::new(parse_multiplicative(input)?), span);
    }
}

/// The type mark of Catala's typed operators, such as `+!` (integers), `+.`
/// (decimals), `+$` (money), `+@` (dates) and `+^` (durations): accepted and
/// dropped, since Rust checks the operands' types anyway. A `$` followed by a
/// number is a money literal, not a mark: `- $5`.
fn typed_suffix(input: ParseStream) -> Result<()> {
    let Some((mark, rest)) = input.cursor().punct() else { return Ok(()) };
    let is_mark = match mark.as_char() {
        '!' | '.' | '@' | '^' => true,
        '$' => rest.literal().is_none(),
        _ => false,
    };
    if is_mark {
        input.step(|cursor| Ok(((), cursor.punct().unwrap().1)))?;
    }
    Ok(())
}

/// `++`, which Rust sees as two `+`.
fn peek_concat(input: ParseStream) -> bool {
    let Some((first, rest)) = input.cursor().punct() else { return false };
    first.as_char() == '+'
        && first.spacing() == proc_macro2::Spacing::Joint
        && rest.punct().is_some_and(|(second, _)| second.as_char() == '+')
}

fn parse_multiplicative(input: ParseStream) -> Result<Expr> {
    let mut left = parse_with(input)?;
    loop {
        let span = input.span();
        let op = if input.peek(Token![*]) {
            input.parse::<Token![*]>()?;
            BinOp::Mul
        } else if input.peek(Token![/]) {
            input.parse::<Token![/]>()?;
            BinOp::Div
        } else {
            return Ok(left);
        };
        typed_suffix(input)?;
        left = Expr::Binary(op, Box::new(left), Box::new(parse_with(input)?), span);
    }
}

/// `e with pattern p` and `e with pattern (p1 or p2)`.
fn parse_with(input: ParseStream) -> Result<Expr> {
    let expr = parse_unary(input)?;
    // `match e with pattern -- ...` also has `with pattern`, followed by `--`.
    let fork = input.fork();
    let is_test = kw(&fork, "with").is_ok() && kw(&fork, "pattern").is_ok() && !peek_alt(&fork);
    if !is_test {
        return Ok(expr);
    }
    let span = kw(input, "with")?;
    kw(input, "pattern")?;
    let patterns = if input.peek(syn::token::Paren) {
        let content;
        syn::parenthesized!(content in input);
        let patterns = parse_patterns(&content)?;
        if !content.is_empty() {
            return Err(content.error("expected `or` or `)`"));
        }
        patterns
    } else {
        vec![parse_pattern(input)?]
    };
    Ok(Expr::TestPattern(Box::new(expr), patterns, None, span))
}

fn parse_unary(input: ParseStream) -> Result<Expr> {
    if let Some(json) = json_literal(input)? {
        return Ok(json);
    }
    // Catala accepts attributes, such as `#[debug.print]`, before any
    // operand; Rustala ignores them.
    parse_catala_attributes(input)?;
    if input.peek(Token![-]) && !peek_alt(input) {
        let span = input.parse::<Token![-]>()?.span;
        typed_suffix(input)?;
        return Ok(Expr::Neg(Box::new(parse_unary(input)?), span));
    }
    let mut expr = parse_primary(input)?;
    while input.peek(Token![.]) {
        input.parse::<Token![.]>()?;
        if input.peek(LitInt) || input.peek(LitFloat) {
            // `t.1`, or `t.1.2`, which Rust reads as `t` `.` `1.2`.
            let (text, span) = number(input)?;
            for index in text.split('.') {
                let index: usize = index.parse().map_err(|_| syn::Error::new(span, "expected a tuple index"))?;
                if index == 0 {
                    return Err(syn::Error::new(span, "Tuple indices must be >= 1"));
                }
                expr = Expr::TupleIndex(Box::new(expr), index, span);
            }
        } else {
            // `x.Mod.S.field`: a field named with its structure's module and
            // name, which Rustala does not need.
            if module_prefix(input)?.is_some() {
                constructor_name(input)?;
                input.parse::<Token![.]>()?;
            }
            let field = name(input, "a field name")?;
            // `x.S.f`: a capitalized name followed by `.` names the
            // structure, as fields start with a lowercase letter.
            if field.to_string().starts_with(char::is_uppercase) && input.peek(Token![.]) {
                expr = Expr::AsStruct(Box::new(expr), field);
            } else {
                expr = Expr::Field(Box::new(expr), field);
            }
        }
    }
    // `f of a, b`: arguments bind tighter than `*`, as in Catala, so
    // `f of x + 1` is `(f of x) + 1`.
    if peek_kw(input, "of") {
        let span = kw(input, "of")?;
        let mut args = vec![parse_unary(input)?];
        while input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
            args.push(parse_unary(input)?);
        }
        expr = Expr::Call(Box::new(expr), args, span);
    }
    while peek_words(input, &["but", "replace"]) {
        let span = words(input, &["but", "replace"])?;
        expr = Expr::Replace(Box::new(expr), parse_fields(input)?, span);
    }
    while peek_kw(input, "contains") {
        let span = kw(input, "contains")?;
        let element = parse_unary(input)?;
        expr = Expr::ListOp(Box::new(ListOp::Contains(expr, element)), span);
    }
    Ok(expr)
}

fn parse_primary(input: ParseStream) -> Result<Expr> {
    // `x + if c then a else b`: as in Catala, `if` and `let` may be an
    // operand, and reach as far right as they can.
    if peek_kw(input, "if") || peek_kw(input, "let") {
        return parse_expr(input);
    }
    if input.peek(syn::token::Paren) {
        let span = input.span();
        let content;
        syn::parenthesized!(content in input);
        let mut items = vec![parse_expr(&content)?];
        while content.peek(Token![,]) {
            content.parse::<Token![,]>()?;
            items.push(parse_expr(&content)?);
        }
        if !content.is_empty() {
            return Err(content.error("unexpected token in parentheses"));
        }
        return Ok(if items.len() == 1 { items.pop().unwrap() } else { Expr::Tuple(items, span) });
    }
    if input.peek(syn::token::Bracket) {
        let span = input.span();
        let content;
        syn::bracketed!(content in input);
        let mut items = Vec::new();
        while !content.is_empty() {
            items.push(parse_expr(&content)?);
            if content.is_empty() {
                break;
            }
            content.parse::<Token![;]>()?;
        }
        return Ok(Expr::List(items, span));
    }
    if let Some(e) = parse_list_op(input)? {
        return Ok(e);
    }
    if peek_kw(input, "match") {
        return parse_match(input);
    }
    if peek_kw(input, "impossible") {
        return Ok(Expr::Impossible(kw(input, "impossible")?, None));
    }
    if peek_kw(input, "output") {
        let start = kw(input, "output")?;
        kw(input, "of")?;
        let scope = qualified_name(input, "a scope name")?;
        let span = start.join(scope.span()).unwrap_or(start);
        let fork = input.fork();
        let args = if kw(&fork, "with").is_ok() && fork.peek(syn::token::Brace) {
            kw(input, "with")?;
            parse_fields(input)?
        } else {
            Vec::new()
        };
        return Ok(Expr::ScopeCall(scope, args, span));
    }
    for (word, conversion) in [("integer", Conversion::Integer), ("money", Conversion::Money), ("round", Conversion::Round)] {
        if peek_words(input, &[word, "of"]) {
            let span = words(input, &[word, "of"])?;
            return Ok(Expr::Convert(conversion, Box::new(parse_unary(input)?), span));
        }
    }
    if peek_kw(input, "decimal") {
        let fork = input.fork();
        Ident::parse_any(&fork)?;
        if peek_kw(&fork, "of") {
            let span = Ident::parse_any(input)?.span();
            kw(input, "of")?;
            return Ok(Expr::DecimalOf(Box::new(parse_unary(input)?), span));
        }
    }
    if input.peek(Token![|]) && !input.peek(Token![||]) {
        return parse_date(input);
    }
    // `Mod.x`, `Mod.Struct { ... }`, `Mod.Enum.Case`: names from a module.
    {
        let fork = input.fork();
        if module_prefix(&fork)?.is_some() {
            if fork.cursor().ident().is_some_and(|(i, _)| is_uident(&i)) {
                let fork2 = input.fork();
                module_prefix(&fork2)?;
                Ident::parse_any(&fork2)?;
                if fork2.peek(syn::token::Brace) {
                    let name = qualified_name(input, "a structure")?;
                    return Ok(Expr::StructLit(name, parse_fields(input)?));
                }
                let constructor = parse_constructor(input)?;
                let content = if peek_kw(input, "content") {
                    kw(input, "content")?;
                    Some(Box::new(parse_unary(input)?))
                } else {
                    None
                };
                return Ok(Expr::Constructor(constructor, content));
            }
            return Ok(Expr::Var(qualified_name(input, "a name")?));
        }
    }
    // `Date.get_year`: a function of the standard library.
    if input.cursor().ident().is_some_and(|(i, _)| crate::builtins::is_module(&i.to_string())) && input.peek2(Token![.]) {
        let fork = input.fork();
        let module = Ident::parse_any(&fork)?;
        fork.parse::<Token![.]>()?;
        // `Period.Period { -- begin: ... }`: a structure of the standard library.
        if peek_uident(&fork) && fork.peek2(syn::token::Brace) {
            let name = Ident::parse_any(&fork)?;
            if let Some(internal) = crate::builtins::stdlib_type(&module.to_string(), &name.to_string()) {
                Ident::parse_any(input)?;
                input.parse::<Token![.]>()?;
                Ident::parse_any(input)?;
                let internal = Ident::new(&internal.to_string(), name.span());
                return Ok(Expr::StructLit(internal, parse_fields(input)?));
            }
        }
        if fork.cursor().ident().is_some_and(|(i, _)| !is_uident(&i)) {
            input.parse::<Ident>()?;
            input.parse::<Token![.]>()?;
            let function = Ident::parse_any(input)?;
            return Ok(Expr::Builtin(module, function));
        }
    }
    if peek_uident(input) && input.peek2(syn::token::Brace) {
        let name = Ident::parse_any(input)?;
        let name = crate::builtins::eponymous_struct(&name).unwrap_or(name);
        return Ok(Expr::StructLit(name, parse_fields(input)?));
    }
    if peek_uident(input) {
        let constructor = parse_constructor(input)?;
        let content = if peek_kw(input, "content") {
            kw(input, "content")?;
            Some(Box::new(parse_unary(input)?))
        } else {
            None
        };
        return Ok(Expr::Constructor(constructor, content));
    }
    if input.peek(Token![$]) {
        return parse_money(input);
    }
    if input.peek(LitInt) || input.peek(LitFloat) {
        let (text, span) = number(input)?;
        if input.peek(Token![%]) {
            input.parse::<Token![%]>()?;
            return Ok(Expr::Percent(text, span));
        }
        if let Some(unit) = ["year", "month", "day"].into_iter().position(|u| peek_kw(input, u)) {
            let unit_span = Ident::parse_any(input)?.span();
            let span = span.join(unit_span).unwrap_or(span);
            if text.contains('.') {
                return Err(syn::Error::new(span, "Impossible to specify decimal amounts of days, months or years."));
            }
            let mut amounts = [String::from("0"), String::from("0"), String::from("0")];
            amounts[unit] = text;
            return Ok(Expr::Duration(amounts, span));
        }
        return Ok(if text.contains('.') { Expr::Decimal(text, span) } else { Expr::Integer(text, span) });
    }
    if peek_kw(input, "true") {
        return Ok(Expr::Bool(true, kw(input, "true")?));
    }
    if peek_kw(input, "false") {
        return Ok(Expr::Bool(false, kw(input, "false")?));
    }
    if input.cursor().ident().is_some() {
        let var = name(input, "an expression")?;
        if peek_kw(input, "state") {
            kw(input, "state")?;
            return Ok(Expr::State(var, name(input, "a state name")?));
        }
        return Ok(Expr::Var(var));
    }
    Err(input.error("expected an expression"))
}

/// `x` or `(x, y)`, as bound by `let` or `among`.
fn parse_binder(input: ParseStream) -> Result<Binder> {
    if input.peek(syn::token::Paren) {
        let content;
        syn::parenthesized!(content in input);
        let mut names = vec![name(&content, "a variable name")?];
        while content.peek(Token![,]) {
            content.parse::<Token![,]>()?;
            names.push(name(&content, "a variable name")?);
        }
        if !content.is_empty() {
            return Err(content.error("expected `,` or `)`"));
        }
        return Ok(if names.len() == 1 { Binder::One(names.pop().unwrap()) } else { Binder::Tuple(names) });
    }
    Ok(Binder::One(name(input, "a variable name")?))
}

/// `x among l`; `(x, y) among (l1, l2)` takes the lists side by side.
fn parse_among(input: ParseStream) -> Result<Among> {
    let binder = parse_binder(input)?;
    kw(input, "among")?;
    let span = input.span();
    let list = parse_expr(input)?;
    let lists = match list {
        Expr::Tuple(items, _) => items,
        other => vec![other],
    };
    Ok(Among { binder, lists, span })
}

/// `or if list empty then d`, the default of an extremum.
fn parse_list_default(input: ParseStream) -> Result<Option<Expr>> {
    if !peek_words(input, &["or", "if", "list", "empty"]) {
        return Ok(None);
    }
    words(input, &["or", "if", "list", "empty", "then"])?;
    Ok(Some(parse_unary(input)?))
}

/// The list operations that start an expression, or `None`.
fn parse_list_op(input: ParseStream) -> Result<Option<Expr>> {
    let op = |op: ListOp, span: Span| Ok(Some(Expr::ListOp(Box::new(op), span)));
    if peek_kw(input, "exists") {
        let span = kw(input, "exists")?;
        let among = parse_among(input)?;
        words(input, &["such", "that"])?;
        return op(ListOp::Exists(among, parse_expr(input)?), span);
    }
    if peek_words(input, &["for", "all"]) {
        let span = words(input, &["for", "all"])?;
        let among = parse_among(input)?;
        words(input, &["we", "have"])?;
        return op(ListOp::ForAll(among, parse_expr(input)?), span);
    }
    if peek_words(input, &["map", "each"]) {
        let span = words(input, &["map", "each"])?;
        let among = parse_among(input)?;
        let filter = if peek_kw(input, "such") {
            words(input, &["such", "that"])?;
            Some(parse_expr(input)?)
        } else {
            None
        };
        kw(input, "to")?;
        return op(ListOp::Map(among, filter, parse_expr(input)?), span);
    }
    if peek_words(input, &["list", "of"]) {
        let span = words(input, &["list", "of"])?;
        let among = parse_among(input)?;
        words(input, &["such", "that"])?;
        return op(ListOp::Filter(among, parse_expr(input)?), span);
    }
    if peek_words(input, &["combine", "all"]) {
        let span = words(input, &["combine", "all"])?;
        let among = parse_among(input)?;
        kw(input, "in")?;
        let acc = parse_binder(input)?;
        kw(input, "initially")?;
        let init = parse_expr(input)?;
        kw(input, "with")?;
        return op(ListOp::Fold(among, acc, init, parse_expr(input)?), span);
    }
    if peek_kw(input, "sum") {
        let span = kw(input, "sum")?;
        let ty = parse_type(input)?;
        kw(input, "of")?;
        return op(ListOp::Sum(ty, parse_unary(input)?), span);
    }
    if peek_words(input, &["number", "of"]) {
        let span = words(input, &["number", "of"])?;
        return op(ListOp::Count(parse_unary(input)?), span);
    }
    if peek_kw(input, "maximum") || peek_kw(input, "minimum") {
        let max = peek_kw(input, "maximum");
        let span = Ident::parse_any(input)?.span();
        kw(input, "of")?;
        let list = parse_unary(input)?;
        let default = parse_list_default(input)?;
        return op(ListOp::Extremum { max, list, default }, span);
    }
    if peek_words(input, &["content", "of"]) {
        let span = words(input, &["content", "of"])?;
        let among = parse_among(input)?;
        words(input, &["such", "that"])?;
        let weight = parse_expr(input)?;
        if !peek_kw(input, "is") {
            return op(ListOp::Find(among, weight), span);
        }
        kw(input, "is")?;
        let max = if peek_kw(input, "maximum") {
            true
        } else if peek_kw(input, "minimum") {
            false
        } else {
            return Err(input.error("expected `maximum` or `minimum`"));
        };
        Ident::parse_any(input)?;
        let default = parse_list_default(input)?;
        return op(ListOp::ArgExtremum { max, among, weight, default }, span);
    }
    if peek_kw(input, "sort") {
        let span = kw(input, "sort")?;
        if peek_kw(input, "all") {
            kw(input, "all")?;
            let among = parse_among(input)?;
            let descending = parse_sort_order(input)?;
            kw(input, "of")?;
            let mut keys = vec![parse_expr(input)?];
            while peek_words(input, &["and", "then"]) {
                words(input, &["and", "then"])?;
                keys.push(parse_expr(input)?);
            }
            return op(ListOp::Sort { among, keys: Some(keys), descending }, span);
        }
        let list_span = input.span();
        let list = parse_expr(input)?;
        let descending = parse_sort_order(input)?;
        let among = Among { binder: Binder::One(Ident::new("x", span)), lists: vec![list], span: list_span };
        return op(ListOp::Sort { among, keys: None, descending }, span);
    }
    Ok(None)
}

/// `in increasing order` or `in decreasing order`: whether it is decreasing.
fn parse_sort_order(input: ParseStream) -> Result<bool> {
    if peek_words(input, &["in", "increasing", "order"]) {
        words(input, &["in", "increasing", "order"])?;
        Ok(false)
    } else if peek_words(input, &["in", "decreasing", "order"]) {
        words(input, &["in", "decreasing", "order"])?;
        Ok(true)
    } else {
        Err(input.error("expected `in increasing order` or `in decreasing order`"))
    }
}

/// `|2019-01-31|`. Rust reads it as `|`, `2019`, `-`, `01`, `-`, `31`, `|`.
fn parse_date(input: ParseStream) -> Result<Expr> {
    let start = input.parse::<Token![|]>()?.span;
    let mut parts = Vec::new();
    for i in 0..3 {
        if i > 0 {
            input.parse::<Token![-]>().map_err(|_| input.error("expected a date such as |2019-01-31|"))?;
        }
        let lit = input.parse::<LitInt>().map_err(|_| input.error("expected a date such as |2019-01-31|"))?;
        if !lit.suffix().is_empty() || !lit.to_string().chars().all(|c| c.is_ascii_digit()) {
            return Err(syn::Error::new(lit.span(), "expected a date such as |2019-01-31|"));
        }
        parts.push(lit.base10_parse::<i64>().map_err(|_| syn::Error::new(lit.span(), "this year is too large"))?);
    }
    let end = input.parse::<Token![|]>()?.span;
    let span = start.join(end).unwrap_or(start);
    let (year, month, day) = (parts[0], parts[1], parts[2]);
    if month > 12 {
        return Err(syn::Error::new(span, "There is an error in this date: the month number is bigger than 12."));
    }
    if day > 31 {
        return Err(syn::Error::new(span, "There is an error in this date: the day number is bigger than 31."));
    }
    let valid = (1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month);
    if !valid {
        return Err(syn::Error::new(span, "There is an error in this date, it does not correspond to a correct calendar day."));
    }
    Ok(Expr::Date(year, month as u8, day as u8, span))
}

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 400 == 0 || (year % 4 == 0 && year % 100 != 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Catala's attributes, `#[name.path = "value"]` or `#[name]`, written before
/// an assertion, `impossible` or a scope item. Returns the message of
/// `#[error.message = "..."]`; Catala ignores the others when running a
/// program, and so does Rustala.
fn parse_catala_attributes(input: ParseStream) -> Result<Option<String>> {
    let mut message = None;
    while input.peek(Token![#]) && input.peek2(syn::token::Bracket) {
        // `#[json = "..."] T` is a value, not an attribute.
        let fork = input.fork();
        fork.parse::<Token![#]>()?;
        let peek;
        syn::bracketed!(peek in fork);
        if peek.cursor().ident().is_some_and(|(i, _)| i == "json") {
            break;
        }
        input.parse::<Token![#]>()?;
        let content;
        syn::bracketed!(content in input);
        let mut path = vec![Ident::parse_any(&content)?.to_string()];
        while content.peek(Token![.]) {
            content.parse::<Token![.]>()?;
            path.push(Ident::parse_any(&content)?.to_string());
        }
        if content.peek(Token![=]) {
            content.parse::<Token![=]>()?;
            if path == ["error", "message"] {
                let value: Lit = content.parse()?;
                let Lit::Str(text) = value else {
                    return Err(syn::Error::new(value.span(), "expected a string: #[error.message = \"...\"]"));
                };
                message = Some(text.value());
            } else {
                // Any other attribute's value, a literal or an expression
                // such as `Enum`, is ignored.
                content.parse::<proc_macro2::TokenStream>()?;
            }
        }
        if !content.is_empty() {
            return Err(content.error("expected `]`"));
        }
    }
    Ok(message)
}

/// `#[json = "..."] T`, a value of type `T` written in JSON.
fn json_literal(input: ParseStream) -> Result<Option<Expr>> {
    if !(input.peek(Token![#]) && input.peek2(syn::token::Bracket)) {
        return Ok(None);
    }
    let fork = input.fork();
    fork.parse::<Token![#]>()?;
    let content;
    syn::bracketed!(content in fork);
    let is_json = content.cursor().ident().is_some_and(|(i, _)| i == "json");
    if !is_json {
        return Ok(None);
    }
    let span = input.parse::<Token![#]>()?.span;
    let content;
    syn::bracketed!(content in input);
    Ident::parse_any(&content)?;
    content.parse::<Token![=]>()?;
    let text = content.parse::<syn::LitStr>()?.value();
    if !content.is_empty() {
        return Err(content.error("expected `]`"));
    }
    let ty = parse_type(input)?;
    Ok(Some(Expr::Json(text, ty, span)))
}

/// Whether `next` holds after any attributes (such as `#[doc = "..."]` or a
/// `///` comment); if so the attributes are skipped, as Rustala ignores them
/// on structure fields, enumeration cases and scope variables. Attributes
/// followed by something else, such as the next declaration, are left.
fn attributes_before(input: ParseStream, next: impl Fn(ParseStream) -> bool) -> Result<bool> {
    let fork = input.fork();
    parse_catala_attributes(&fork)?;
    if !next(&fork) {
        return Ok(false);
    }
    parse_catala_attributes(input)?;
    Ok(true)
}

/// `{ -- field: e -- field: e }`.
fn parse_fields(input: ParseStream) -> Result<Vec<(Ident, Expr)>> {
    let content;
    syn::braced!(content in input);
    let mut fields = Vec::new();
    while !content.is_empty() {
        alt(&content)?;
        let field = name(&content, "a field name")?;
        content.parse::<Token![:]>()?;
        fields.push((field, parse_expr(&content)?));
    }
    Ok(fields)
}

/// An unsuffixed numeric literal: digits, optionally with a decimal point.
fn number(input: ParseStream) -> Result<(String, Span)> {
    let (text, span) = if input.peek(LitInt) {
        let lit = input.parse::<LitInt>()?;
        (lit.to_string(), lit.span())
    } else {
        let lit = input.parse::<LitFloat>()?;
        (lit.to_string(), lit.span())
    };
    let valid = text.split('.').count() <= 2
        && text.split('.').all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()));
    if !valid {
        return Err(syn::Error::new(span, format!("`{text}` is not a Catala number")));
    }
    Ok((text, span))
}

/// Whether `b` starts where `a` ends, when the compiler says where they are.
fn adjacent(a: proc_macro2::Span, b: proc_macro2::Span) -> bool {
    let (end, start) = (a.end(), b.start());
    end.line == 0 || (end.line == start.line && end.column == start.column)
}

/// `$20,000.50`. Rust splits it at the comma into `$`, `20`, `,`, `000.50`.
/// A comma followed by exactly three digits (and optional decimals) is read
/// as a thousands separator.
fn parse_money(input: ParseStream) -> Result<Expr> {
    let span = input.parse::<Token![$]>()?.span;
    let (mut text, mut last) = number(input)?;
    while !text.contains('.') && input.peek(Token![,]) {
        let fork = input.fork();
        let comma = fork.parse::<Token![,]>()?.span;
        if !(fork.peek(LitInt) || fork.peek(LitFloat)) {
            break;
        }
        let Ok((group, group_span)) = number(&fork) else { break };
        let whole = group.split('.').next().unwrap_or("");
        // `($124, 114.2)` is a tuple: a separator has no space around it.
        if whole.len() != 3 || !adjacent(last, comma) || !adjacent(comma, group_span) {
            break;
        }
        last = group_span;
        input.parse::<Token![,]>()?;
        number(input)?;
        text.push_str(&group);
    }
    let (whole, frac) = text.split_once('.').unwrap_or((&text, ""));
    if frac.len() > 2 {
        return Err(syn::Error::new(span, format!("money has at most 2 decimal places: `${text}`")));
    }
    let cents = format!("{whole}{frac:0<2}");
    let cents = cents.trim_start_matches('0');
    Ok(Expr::Money(if cents.is_empty() { "0".into() } else { cents.into() }, span))
}

#[cfg(test)]
mod tests {
    use crate::ast::{Item, Program, Type};

    /// The type of the first variable of the scope `scope` that the first
    /// imported module declares.
    fn imported_var_type(program: &Program, scope: &str) -> Type {
        program.imports[0]
            .items
            .iter()
            .find_map(|item| match item {
                Item::ScopeDecl(d) if d.name == scope => Some(d.vars[0].ty.clone()),
                _ => None,
            })
            .expect("the scope is imported")
    }

    #[test]
    fn interface_period_is_the_modules_own() {
        // A module that declares `Period`, as `Us_tax_code` does: in its
        // interface, `Period` is that structure, not the standard library's.
        let tokens: proc_macro2::TokenStream = "@interface Own { \
            declaration structure Period: data start content date \
            declaration scope L: output p content Period } \
            declaration scope S: output x content integer \
            scope S: definition x equals 1"
            .parse()
            .unwrap();
        crate::builtins::record_declared_types(tokens.clone());
        let program: Program = syn::parse2(tokens).unwrap();
        match imported_var_type(&program, "Own__L") {
            Type::Named(name) => assert_eq!(name, "Own__Period"),
            other => panic!("expected a named type, got {other}"),
        }
    }
}
