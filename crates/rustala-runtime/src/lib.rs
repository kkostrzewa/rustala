//! Runtime for Rustala: Catala's default logic and value types, as plain Rust.
//!
//! Code that the `rustala!` macro generates calls into this crate.

pub mod default;
pub mod lit;
pub mod ops;
pub mod values;

pub use default::{resolve, Definition, Error, Group, SourceInfo};
pub use values::{Decimal, Integer, Money};
