//! The `rustala!` macro: Catala syntax inside Rust.
//!
//! Supported so far: `declaration structure`, `declaration scope` with
//! `input`/`internal`/`output` variables of type `integer`, `decimal`,
//! `money`, `boolean` or a declared structure; scope blocks with `label`,
//! `exception`, `definition ... under condition ... consequence equals` and
//! `definition ... equals`; and expressions with arithmetic, comparisons,
//! `and`/`or`/`not`, `if then else`, field access and integer, decimal,
//! percent, money and boolean literals; enumerations and `match`; and
//! scope calls, through sub-scopes or `output of`; and functions declared
//! with `depends on` and called with `f of x`; and top-level definitions
//! (`declaration x content t equals e`); and dates and durations, with
//! `date round up`/`down` and the standard library's `Date` functions; and
//! `assertion`; and lists; and polymorphic top-level definitions
//! (`anything of type t`). The README lists the
//! whole subset.
//!
//! Generated code refers to `::rustala::runtime`, so use the macro through
//! the `rustala` crate.

mod ast;
mod builtins;
mod codegen;
mod enums;
mod french;
mod infer;
mod modules;
mod parse;
mod states;

use proc_macro::TokenStream;

#[proc_macro]
pub fn rustala(input: TokenStream) -> TokenStream {
    expand(input.into())
}

/// `rustala!` with Catala's French keywords: `déclaration
/// champ_d_application`, `définition x égal à ...`, `100 EUR` for `100 €`.
/// See the `french` module for what differs from Catala's French syntax.
/// The translated program is expanded as `rustala!` would.
#[proc_macro]
pub fn rustala_fr(input: TokenStream) -> TokenStream {
    expand(french::translate(input.into()))
}

fn expand(tokens: proc_macro2::TokenStream) -> TokenStream {
    builtins::record_declared_types(tokens.clone());
    let mut program = match syn::parse2::<ast::Program>(tokens.clone()) {
        Ok(program) => program,
        Err(err) => return err.to_compile_error().into(),
    };
    if let Some(module) = &program.missing {
        // Ask the module for its declarations; it calls `rustala!` again.
        let path = modules::rust_module(&module.to_string());
        return quote::quote!(super::#path::__rustala_interface! { #tokens }).into();
    }
    match states::lower(&mut program).and_then(|()| codegen::generate(program)) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}
