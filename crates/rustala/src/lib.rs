//! Catala-flavoured rules in Rust.
//!
//! ```ignore
//! rustala! {
//!   /// ## Article 2
//!   scope IncomeTaxComputation:
//!     label article_2
//!     definition fixed_percentage equals 30%
//! }
//! ```

pub use rustala_macros::{rustala, rustala_fr};
pub use rustala_runtime as runtime;
pub use rustala_runtime::{CodeLocation, Date, Decimal, Duration, Error, Func, Integer, Money};
