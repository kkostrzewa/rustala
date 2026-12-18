//! The functions and enumerations of Catala's standard library that
//! `rustala!` knows: those of the `Date` and `Duration` modules, the `sum`
//! of `Integer`, `Decimal`, `Money` and `Duration`, and the functions of
//! `List`. The runtime implements them in
//! `rustala_runtime::stdlib`.

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::Ident;

use crate::ast::{EnumDecl, Type};

/// The enumerations of the standard library: module, Catala name, the name
/// of the Rust type in `rustala_runtime::stdlib`, and cases.
const ENUMS: &[(&str, &str, &str, &[&str])] = &[
    (
        "Date",
        "Month",
        "Month",
        &[
            "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November",
            "December",
        ],
    ),
    ("Date", "Day_of_week", "DayOfWeek", &["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]),
];

/// The name `rustala!` gives `Module.Name` internally: `Module_Name`, an
/// identifier, so that it fits in `Type::Named` and `EnumDecl`.
fn internal_name(module: &str, name: &str) -> String {
    format!("{module}_{name}")
}

/// The internal name of the standard library's enumeration `Module.Name`.
pub fn enum_type(module: &str, name: &str) -> Option<Ident> {
    ENUMS
        .iter()
        .any(|(m, n, ..)| *m == module && *n == name)
        .then(|| Ident::new(&internal_name(module, name), Span::call_site()))
}

/// The standard library's enumerations, declared as if by the program.
pub fn enum_decls() -> Vec<EnumDecl> {
    ENUMS
        .iter()
        .map(|(module, name, _, cases)| EnumDecl {
            docs: Vec::new(),
            name: Ident::new(&internal_name(module, name), Span::call_site()),
            cases: cases.iter().map(|c| (Ident::new(c, Span::call_site()), None)).collect(),
            builtin: false,
        })
        .collect()
}

/// The Rust path of a standard library enumeration, by internal name.
pub fn enum_path(internal: &str) -> Option<TokenStream> {
    let (module, _, rust, _) = ENUMS.iter().find(|(m, n, ..)| internal_name(m, n) == internal)?;
    let module = Ident::new(&module.to_lowercase(), Span::call_site());
    let rust = Ident::new(rust, Span::call_site());
    Some(quote!(::rustala::runtime::stdlib::#module::#rust))
}

/// Whether an internal name is a standard library enumeration's.
pub fn is_stdlib_enum(internal: &str) -> bool {
    ENUMS.iter().any(|(m, n, ..)| internal_name(m, n) == internal)
}

/// How Catala writes a type name: `Date.Month` for the standard library's.
pub fn display_name(internal: &str) -> String {
    match ENUMS.iter().find(|(m, n, ..)| internal_name(m, n) == internal) {
        Some((m, n, ..)) => format!("{m}.{n}"),
        None => internal.to_string(),
    }
}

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
    let named = |module: &str, name: &str| Type::Named(enum_type(module, name).expect("a standard library enumeration"));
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
        ("Date", "month_to_integer") => (vec![named("Date", "Month")], Integer),
        ("Date", "integer_to_month") => (vec![Integer], named("Date", "Month")),
        ("Date", "day_of_week") => (vec![Date], named("Date", "Day_of_week")),
        ("Duration", "positive") => (vec![Duration], Duration),
        _ => return None,
    };
    Some((params, result))
}

/// The modules of the standard library, which `Module.name` can name.
pub fn is_module(name: &str) -> bool {
    matches!(name, "Date" | "Duration" | "Integer" | "Decimal" | "Money" | "List")
}
