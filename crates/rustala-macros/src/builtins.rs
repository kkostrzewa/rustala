//! The functions of Catala's standard library that `rustala!` knows: those of
//! the `Date` and `Duration` modules that need no lists or named months.
//! The runtime implements them in `rustala_runtime::stdlib`.

use crate::ast::Type;

/// The parameter types and result type of `Module.name`.
pub fn signature(module: &str, name: &str) -> Option<(Vec<Type>, Type)> {
    use Type::{Boolean, Date, Duration, Integer};
    let (params, result) = match (module, name) {
        ("Date", "of_year_month_day") => (vec![Integer, Integer, Integer], Date),
        ("Date", "to_year_month_day") => (vec![Date], Type::Tuple(vec![Integer, Integer, Integer])),
        ("Date", "get_year" | "get_month" | "get_day") => (vec![Date], Integer),
        ("Date", "first_day_of_month" | "last_day_of_month" | "first_day_of_year" | "last_day_of_year") => {
            (vec![Date], Date)
        }
        ("Date", "min" | "max") => (vec![Date, Date], Date),
        ("Date", "add_round_down" | "add_round_up" | "sub_round_down" | "sub_round_up") => (vec![Date, Duration], Date),
        (
            "Date",
            "is_old_enough_rounding_down"
            | "is_old_enough_rounding_up"
            | "is_young_enough_rounding_down"
            | "is_young_enough_rounding_up",
        ) => (vec![Date, Duration, Date], Boolean),
        ("Duration", "positive") => (vec![Duration], Duration),
        _ => return None,
    };
    Some((params, result))
}

/// The modules of the standard library, which `Module.name` can name.
pub fn is_module(name: &str) -> bool {
    matches!(name, "Date" | "Duration")
}
