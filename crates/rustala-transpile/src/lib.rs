//! `catala2rustala`: a thin, token-level translator from Catala source files
//! (`.catala_en`, `.catala_fr`, `.catala_pl`) to Rustala, the `rustala!` macro.
//!
//! It does not parse Catala: it lexes code blocks as Catala does, rewrites
//! keywords to English, literals to Rustala's spelling and names to ones Rust
//! accepts, keeps the layout, and turns law text into doc comments. Whether
//! the result is valid Rustala is left to `rustala!`, so the transpiler never
//! lags behind the macro. Modules (`> Using M`) are inlined, since Rustala
//! has none yet.

pub mod emit;
pub mod features;
pub mod lang;
pub mod lexer;
pub mod program;
pub mod survey;
mod tables;
