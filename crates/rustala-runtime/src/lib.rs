//! Runtime for Rustala: Catala's default logic and value types, as plain Rust.
//!
//! Code that the `rustala!` macro generates calls into this crate.

pub mod dates;
pub mod default;
pub mod func;
pub mod json;
pub mod list;
pub mod lit;
pub mod ops;
pub mod stdlib;
pub mod values;

pub use default::{resolve, resolve_optional, Definition, Error, Group, SourceInfo};
pub use dates::{Date, Duration, Rounding};
pub use func::Func;
pub use values::{CodeLocation, Decimal, Integer, Money};
