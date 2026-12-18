//! The `rustala!` macro.
//!
//! PLACEHOLDER: it accepts any tokens and generates nothing, so Rustala
//! source compiles but is not checked or run. The parser and code generator
//! come next; `crates/rustala/tests/income_tax.rs` holds the hand-written code
//! it should generate for the first example.

use proc_macro::TokenStream;

#[proc_macro]
pub fn rustala(_input: TokenStream) -> TokenStream {
    TokenStream::new()
}
