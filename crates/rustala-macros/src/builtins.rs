//! The functions of Catala's standard library that `rustala!` knows: those of
//! the `Date` and `Duration` modules that need no named months, the `sum`
//! of `Integer`, `Decimal`, `Money` and `Duration`, and the functions of
//! `List`. The runtime implements them in
//! `rustala_runtime::stdlib`.

use crate::ast::Type;

/// The number of parameters of `Module.name`, and its result type when it
/// does not depend on the arguments' types.
pub fn signature(module: &str, name: &str) -> Option<(usize, Option<Type>)> {
    use Type::{Decimal, Integer, Money};
    let list = |t: Type| Type::List(Box::new(t));
    let polymorphic = match (module, name) {
        ("Integer", "sum") => Some((1, Some(Integer))),
        ("Decimal", "sum") => Some((1, Some(Decimal))),
        ("Money", "sum") => Some((1, Some(Money))),
        ("Duration", "sum") => Some((1, Some(Type::Duration))),
        ("Integer", "min" | "max" | "ceiling" | "floor") => Some((2, Some(Integer))),
        ("Integer", "positive") => Some((1, Some(Integer))),
        ("Decimal", "min" | "max" | "ceiling" | "floor") => Some((2, Some(Decimal))),
        ("Decimal", "positive" | "truncate" | "round_by_excess" | "round_by_default") => Some((1, Some(Decimal))),
        ("Decimal", "round_to_decimal") => Some((2, Some(Decimal))),
        ("Money", "min" | "max" | "ceiling" | "floor" | "in_excess" | "in_default" | "round_to_decimal") => Some((2, Some(Money))),
        ("Money", "positive" | "truncate" | "round_by_excess" | "round_by_default") => Some((1, Some(Money))),
        ("List", "sequence") => Some((2, Some(list(Integer)))),
        ("List", "reverse" | "remove_first_element" | "remove_last_element") => Some((1, None)),
        ("List", "remove_nth_element" | "nth_element") => Some((2, None)),
        ("List", "first_element" | "last_element") => Some((1, None)),
        _ => None,
    };
    if polymorphic.is_some() {
        return polymorphic;
    }
    let (params, result) = typed_signature(module, name)?;
    Some((params.len(), Some(result)))
}

fn typed_signature(module: &str, name: &str) -> Option<(Vec<Type>, Type)> {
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
    matches!(name, "Date" | "Duration" | "Integer" | "Decimal" | "Money" | "List")
}
