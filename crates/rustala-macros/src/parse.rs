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
    "if", "then", "else", "and", "or", "not", "true", "false",
];

fn peek_kw(input: ParseStream, kw: &str) -> bool {
    input.cursor().ident().is_some_and(|(ident, _)| ident == kw)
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

impl Parse for Program {
    fn parse(input: ParseStream) -> Result<Self> {
        // `//!` comments: the document's preamble. Accepted and not used yet.
        doc_lines(&input.call(Attribute::parse_inner)?)?;
        let mut items = Vec::new();
        while !input.is_empty() {
            let docs = doc_lines(&input.call(Attribute::parse_outer)?)?;
            if peek_kw(input, "declaration") {
                kw(input, "declaration")?;
                if peek_kw(input, "structure") {
                    items.push(Item::Structure(parse_structure(input, docs)?));
                } else if peek_kw(input, "scope") {
                    items.push(Item::ScopeDecl(parse_scope_decl(input, docs)?));
                } else {
                    return Err(input.error("expected `structure` or `scope` after `declaration`"));
                }
            } else if peek_kw(input, "scope") {
                items.push(Item::ScopeBlock(parse_scope_block(input, docs)?));
            } else {
                return Err(input.error("expected `declaration` or `scope`"));
            }
        }
        Ok(Program { items })
    }
}

fn parse_type(input: ParseStream) -> Result<Type> {
    let ident = name(input, "a type")?;
    Ok(match ident.to_string().as_str() {
        "integer" => Type::Integer,
        "decimal" => Type::Decimal,
        "money" => Type::Money,
        "boolean" => Type::Boolean,
        "date" | "duration" => {
            return Err(syn::Error::new(ident.span(), "dates and durations are not supported yet"))
        }
        _ => Type::Named(ident),
    })
}

fn parse_structure(input: ParseStream, docs: Vec<String>) -> Result<StructDecl> {
    kw(input, "structure")?;
    let name = name(input, "a structure name")?;
    input.parse::<Token![:]>()?;
    let mut fields = Vec::new();
    while peek_kw(input, "data") {
        kw(input, "data")?;
        let field = self::name(input, "a field name")?;
        kw(input, "content")?;
        fields.push((field, parse_type(input)?));
    }
    Ok(StructDecl { docs, name, fields })
}

fn parse_scope_decl(input: ParseStream, docs: Vec<String>) -> Result<ScopeDecl> {
    kw(input, "scope")?;
    let name = name(input, "a scope name")?;
    input.parse::<Token![:]>()?;
    let mut vars = Vec::new();
    loop {
        let (kind, context) = if peek_kw(input, "input") {
            kw(input, "input")?;
            (VarKind::Input, false)
        } else if peek_kw(input, "internal") {
            kw(input, "internal")?;
            (VarKind::Internal, false)
        } else if peek_kw(input, "output") {
            kw(input, "output")?;
            (VarKind::Output, false)
        } else if peek_kw(input, "context") {
            kw(input, "context")?;
            if peek_kw(input, "output") {
                kw(input, "output")?;
                (VarKind::Output, true)
            } else {
                (VarKind::Internal, true)
            }
        } else {
            break;
        };
        let var = self::name(input, "a variable name")?;
        let (ty, condition) = if peek_kw(input, "condition") {
            kw(input, "condition")?;
            (Type::Boolean, true)
        } else {
            kw(input, "content")?;
            (parse_type(input)?, false)
        };
        vars.push(ScopeVar { kind, context, condition, name: var, ty });
    }
    Ok(ScopeDecl { docs, name, vars })
}

fn parse_scope_block(input: ParseStream, docs: Vec<String>) -> Result<ScopeBlock> {
    kw(input, "scope")?;
    let name = name(input, "a scope name")?;
    input.parse::<Token![:]>()?;
    let mut definitions = Vec::new();
    while ["label", "exception", "definition", "rule"].iter().any(|k| peek_kw(input, k)) {
        definitions.push(parse_def(input)?);
    }
    if peek_kw(input, "assertion") {
        return Err(input.error("`assertion` is not supported yet"));
    }
    Ok(ScopeBlock { docs, name, definitions })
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
    let variable = name(input, "a variable name")?;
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
    Ok(Def { label, exception, variable, condition, consequence, span })
}

// Expressions, loosest binding first: or, and, not, comparison, + -, * /, unary minus, field access.

fn parse_expr(input: ParseStream) -> Result<Expr> {
    if peek_kw(input, "if") {
        kw(input, "if")?;
        let condition = parse_expr(input)?;
        kw(input, "then")?;
        let then = parse_expr(input)?;
        kw(input, "else")?;
        let otherwise = parse_expr(input)?;
        return Ok(Expr::If(Box::new(condition), Box::new(then), Box::new(otherwise)));
    }
    parse_or(input)
}

fn parse_or(input: ParseStream) -> Result<Expr> {
    let mut left = parse_and(input)?;
    while peek_kw(input, "or") {
        let span = kw(input, "or")?;
        left = Expr::Binary(BinOp::Or, Box::new(left), Box::new(parse_and(input)?), span);
    }
    Ok(left)
}

fn parse_and(input: ParseStream) -> Result<Expr> {
    let mut left = parse_not(input)?;
    while peek_kw(input, "and") {
        let span = kw(input, "and")?;
        left = Expr::Binary(BinOp::And, Box::new(left), Box::new(parse_not(input)?), span);
    }
    Ok(left)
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
    Ok(Expr::Binary(op, Box::new(left), Box::new(parse_additive(input)?), span))
}

fn parse_additive(input: ParseStream) -> Result<Expr> {
    let mut left = parse_multiplicative(input)?;
    loop {
        let span = input.span();
        let op = if input.peek(Token![+]) {
            input.parse::<Token![+]>()?;
            BinOp::Add
        } else if input.peek(Token![-]) && !input.peek(Token![->]) {
            input.parse::<Token![-]>()?;
            BinOp::Sub
        } else {
            return Ok(left);
        };
        left = Expr::Binary(op, Box::new(left), Box::new(parse_multiplicative(input)?), span);
    }
}

fn parse_multiplicative(input: ParseStream) -> Result<Expr> {
    let mut left = parse_unary(input)?;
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
        left = Expr::Binary(op, Box::new(left), Box::new(parse_unary(input)?), span);
    }
}

fn parse_unary(input: ParseStream) -> Result<Expr> {
    if input.peek(Token![-]) {
        let span = input.parse::<Token![-]>()?.span;
        return Ok(Expr::Neg(Box::new(parse_unary(input)?), span));
    }
    let mut expr = parse_primary(input)?;
    while input.peek(Token![.]) {
        input.parse::<Token![.]>()?;
        let field = name(input, "a field name")?;
        expr = Expr::Field(Box::new(expr), field);
    }
    Ok(expr)
}

fn parse_primary(input: ParseStream) -> Result<Expr> {
    if input.peek(syn::token::Paren) {
        let content;
        syn::parenthesized!(content in input);
        let expr = parse_expr(&content)?;
        if !content.is_empty() {
            return Err(content.error("unexpected token in parentheses"));
        }
        return Ok(expr);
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
        return Ok(if text.contains('.') { Expr::Decimal(text, span) } else { Expr::Integer(text, span) });
    }
    if peek_kw(input, "true") {
        return Ok(Expr::Bool(true, kw(input, "true")?));
    }
    if peek_kw(input, "false") {
        return Ok(Expr::Bool(false, kw(input, "false")?));
    }
    if input.cursor().ident().is_some() {
        return Ok(Expr::Var(name(input, "an expression")?));
    }
    Err(input.error("expected an expression"))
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

/// `$20,000.50`. Rust splits it at the comma into `$`, `20`, `,`, `000.50`.
/// A comma followed by exactly three digits (and optional decimals) is read
/// as a thousands separator.
fn parse_money(input: ParseStream) -> Result<Expr> {
    let span = input.parse::<Token![$]>()?.span;
    let (mut text, _) = number(input)?;
    while !text.contains('.') && input.peek(Token![,]) {
        let fork = input.fork();
        fork.parse::<Token![,]>()?;
        if !(fork.peek(LitInt) || fork.peek(LitFloat)) {
            break;
        }
        let Ok((group, _)) = number(&fork) else { break };
        let whole = group.split('.').next().unwrap_or("");
        if whole.len() != 3 {
            break;
        }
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
