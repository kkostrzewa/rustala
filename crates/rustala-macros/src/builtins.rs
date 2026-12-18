//! The functions, enumerations and structures of Catala's standard library
//! that `rustala!` knows: the `Date`, `Duration`, `Integer`, `Decimal`,
//! `Money`, `List`, `MonthYear` and `Period` modules. The runtime implements
//! them in `rustala_runtime::stdlib`.

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::Ident;

use crate::ast::{EnumDecl, StructDecl, Type};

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

/// The structures of the standard library: module, Catala name, the Rust
/// module and type in `rustala_runtime::stdlib`, and fields.
const STRUCTS: &[StdStruct] = &[
    (
        "MonthYear",
        "MonthYear",
        "monthyear",
        "MonthYear",
        &[("year_number", FieldType::Integer), ("month_name", FieldType::Month)],
    ),
    ("Period", "Period", "period", "Period", &[("begin", FieldType::Date), ("end", FieldType::Date)]),
];

/// Module, Catala name, Rust module, Rust name, fields.
type StdStruct = (&'static str, &'static str, &'static str, &'static str, &'static [(&'static str, FieldType)]);

#[derive(Clone, Copy)]
enum FieldType {
    Integer,
    Date,
    Month,
}

impl FieldType {
    fn to_type(self) -> Type {
        match self {
            FieldType::Integer => Type::Integer,
            FieldType::Date => Type::Date,
            FieldType::Month => named("Date", "Month"),
        }
    }
}

/// The name `rustala!` gives `Module.Name` internally: `Module_Name`, an
/// identifier, so that it fits in `Type::Named`, `EnumDecl` and `StructDecl`.
fn internal_name(module: &str, name: &str) -> String {
    format!("{module}_{name}")
}

/// Every type of the standard library: module, Catala name, Rust module and
/// Rust name.
fn all_types() -> impl Iterator<Item = (&'static str, &'static str, &'static str, &'static str)> {
    let enums = ENUMS.iter().map(|(m, n, r, _)| (*m, *n, "date", *r));
    let structs = STRUCTS.iter().map(|(m, n, rm, r, _)| (*m, *n, *rm, *r));
    enums.chain(structs)
}

/// The internal name of the standard library's type `Module.Name`.
pub fn stdlib_type(module: &str, name: &str) -> Option<Ident> {
    all_types()
        .any(|(m, n, ..)| m == module && n == name)
        .then(|| Ident::new(&internal_name(module, name), Span::call_site()))
}

/// The internal name of the standard library's enumeration `Module.Name`.
pub fn enum_type(module: &str, name: &str) -> Option<Ident> {
    ENUMS.iter().any(|(m, n, ..)| *m == module && *n == name).then(|| Ident::new(&internal_name(module, name), Span::call_site()))
}

fn named(module: &str, name: &str) -> Type {
    Type::Named(stdlib_type(module, name).expect("a type of the standard library"))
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

/// The standard library's structures, declared as if by the program.
pub fn struct_decls() -> Vec<StructDecl> {
    STRUCTS
        .iter()
        .map(|(module, name, _, _, fields)| StructDecl {
            docs: Vec::new(),
            name: Ident::new(&internal_name(module, name), Span::call_site()),
            fields: fields.iter().map(|(f, t)| (Ident::new(f, Span::call_site()), t.to_type())).collect(),
            external: false,
        })
        .collect()
}

/// The Rust path of a standard library type, by internal name.
pub fn type_path(internal: &str) -> Option<TokenStream> {
    let (_, _, module, rust) = all_types().find(|(m, n, ..)| internal_name(m, n) == internal)?;
    let module = Ident::new(module, Span::call_site());
    let rust = Ident::new(rust, Span::call_site());
    Some(quote!(::rustala::runtime::stdlib::#module::#rust))
}

/// Whether an internal name is a standard library type's.
pub fn is_stdlib_type(internal: &str) -> bool {
    all_types().any(|(m, n, ..)| internal_name(m, n) == internal)
}

/// How Catala writes a type name: `Date.Month` for the standard library's.
pub fn display_name(internal: &str) -> String {
    match all_types().find(|(m, n, ..)| internal_name(m, n) == internal) {
        Some((m, n, ..)) => format!("{m}.{n}"),
        None => internal.to_string(),
    }
}

thread_local! {
    /// The names of the types and scopes the program being expanded
    /// declares, which hide the standard library's.
    static DECLARED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Records the type and scope names a program declares, from its tokens:
/// each name after `declaration structure`, `declaration enumeration` or
/// `declaration scope`, at the top level or in a `metadata { ... }` block.
/// A used module's `@interface M { ... }` is not the program's own.
pub fn record_declared_types(tokens: TokenStream) {
    fn scan(tokens: TokenStream, names: &mut Vec<String>) {
        use proc_macro2::{Delimiter, TokenTree};
        let tokens: Vec<TokenTree> = tokens.into_iter().collect();
        for window in tokens.windows(3) {
            if let [TokenTree::Ident(a), TokenTree::Ident(b), TokenTree::Ident(c)] = window {
                if a == "declaration" && (b == "structure" || b == "enumeration" || b == "scope") {
                    names.push(c.to_string());
                }
            }
        }
        for window in tokens.windows(2) {
            if let [TokenTree::Ident(m), TokenTree::Group(g)] = window {
                if m == "metadata" && g.delimiter() == Delimiter::Brace {
                    scan(g.stream(), names);
                }
            }
        }
    }
    let mut names = Vec::new();
    scan(tokens, &mut names);
    DECLARED.with(|d| *d.borrow_mut() = names);
}

/// Runs `f` with the names `tokens` declares in place of the block's: a
/// module's interface, whose own types hide the standard library's there
/// and only there.
pub fn with_declared_types<T>(tokens: TokenStream, f: impl FnOnce() -> T) -> T {
    let saved = DECLARED.with(|d| d.borrow().clone());
    record_declared_types(tokens);
    let out = f();
    DECLARED.with(|d| *d.borrow_mut() = saved);
    out
}

/// The structure an unqualified type name means, where the program
/// declares no type of that name: Catala lets `Period` stand for
/// `Period.Period`, the structure named like its module.
pub fn eponymous_struct(name: &Ident) -> Option<Ident> {
    let text = name.to_string();
    if DECLARED.with(|d| d.borrow().contains(&text)) {
        return None;
    }
    STRUCTS
        .iter()
        .any(|(m, n, ..)| *m == text && *n == text)
        .then(|| Ident::new(&internal_name(&text, &text), name.span()))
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
        ("Period", "sort_by_date") => Some((1, None)),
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
    let period = || named("Period", "Period");
    let month_year = || named("MonthYear", "MonthYear");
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
        ("MonthYear", "from_date") => (vec![Date], month_year()),
        ("MonthYear", "first_day_of_month" | "last_day_of_month") => (vec![month_year()], Date),
        (
            "MonthYear",
            "is_before_the_month"
            | "is_after_the_month"
            | "is_in_the_month"
            | "is_before_or_during_month"
            | "is_during_or_after_month",
        ) => (vec![month_year(), Date], Boolean),
        ("Period", "of_month_and_year") => (vec![named("Date", "Month"), Integer], period()),
        ("Period", "of_year") => (vec![Integer], period()),
        ("Period", "valid") => (vec![period()], Boolean),
        ("Period", "duration") => (vec![period()], Duration),
        ("Period", "are_adjacent" | "covers" | "overlaps") => (vec![period(), period()], Boolean),
        ("Period", "join") => (vec![period(), period()], period()),
        ("Period", "intersection") => (vec![period(), period()], Type::Optional(Box::new(period()))),
        ("Period", "is_contained" | "is_before" | "is_after") => (vec![period(), Date], Boolean),
        ("Period", "find_period") => (vec![Type::List(Box::new(period())), Date], Type::Optional(Box::new(period()))),
        ("Period", "split_by_month") => (vec![period()], Type::List(Box::new(period()))),
        ("Period", "split_by_year") => (vec![named("Date", "Month"), period()], Type::List(Box::new(period()))),
        ("Integer", "min" | "max" | "ceiling" | "floor") => (vec![Integer, Integer], Integer),
        ("Integer", "positive") => (vec![Integer], Integer),
        ("Decimal", "min" | "max" | "ceiling" | "floor") => (vec![Type::Decimal, Type::Decimal], Type::Decimal),
        ("Decimal", "positive" | "truncate" | "round_by_excess" | "round_by_default") => (vec![Type::Decimal], Type::Decimal),
        ("Decimal", "round_to_decimal") => (vec![Type::Decimal, Integer], Type::Decimal),
        ("Money", "min" | "max" | "ceiling" | "floor" | "in_excess" | "in_default") => (vec![Type::Money, Type::Money], Type::Money),
        ("Money", "positive" | "truncate" | "round_by_excess" | "round_by_default") => (vec![Type::Money], Type::Money),
        ("Money", "round_to_decimal") => (vec![Type::Money, Integer], Type::Money),
        ("Duration", "positive") => (vec![Duration], Duration),
        _ => return None,
    };
    Some((params, result))
}

/// The modules of the standard library, which `Module.name` can name.
pub fn is_module(name: &str) -> bool {
    matches!(name, "Date" | "Duration" | "Integer" | "Decimal" | "Money" | "List" | "MonthYear" | "Period")
}
