//! Runtime for Rustala: Catala's default logic and value types, as plain Rust.
//!
//! Code that the `rustala!` macro generates calls into this crate.

pub mod default;
pub mod func;
pub mod lit;
pub mod ops;
pub mod values;

pub use default::{resolve, resolve_optional, Definition, Error, Group, SourceInfo};
pub use func::Func;
pub use values::{Decimal, Integer, Money};
