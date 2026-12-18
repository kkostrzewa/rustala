//! Catala constructs that `rustala!` may not support, found in a program's
//! code so failures can be put down to missing features.

use std::collections::BTreeMap;

/// A construct and where Rustala stands on it.
pub struct Feature {
    pub id: &'static str,
    pub what: &'static str,
}

pub const FEATURES: &[Feature] = &[
    Feature { id: "assertion", what: "`assertion e`" },
    Feature { id: "list-type", what: "`list of t` types and `[a; b]` literals" },
    Feature { id: "list-aggregate", what: "`sum t of l`, `number of l`, `l contains x`, `++`, `maximum of l` / `minimum of l`" },
    Feature { id: "list-comprehension", what: "`map each x among l to e`, `list of x among l such that c`, `exists`, `for all`, `combine`, `sort`" },
    Feature { id: "list-arg-extremum", what: "`content of x among l such that e is maximum` (argmax/argmin, find)" },
    Feature { id: "optional", what: "`optional of t`, `Present`, `Absent`" },
    Feature { id: "state", what: "variable states (`state s`, `definition x state s`)" },
    Feature { id: "typed-operators", what: "operators with a type suffix (`+$`, `*!`, `<@`, ...)" },
    Feature { id: "conversions", what: "`round of`, `integer of`, `money of`" },
    Feature { id: "struct-replace", what: "`s but replace { -- f: e }`" },
    Feature { id: "xor", what: "`xor`" },
    Feature { id: "polymorphic", what: "`anything of type t` (polymorphic types)" },
    Feature { id: "external-type", what: "`declaration type T: external`" },
    Feature { id: "external-module", what: "a module implemented outside Catala (`> Module M external`)" },
    Feature { id: "missing-module", what: "a module not found in the corpus" },
    Feature { id: "scope-condition", what: "a scope block that applies under a condition (`scope S under condition c:`)" },
    Feature { id: "topdef-signature", what: "a top-level declaration without `equals` (a module interface's signature, or an external function)" },
    Feature { id: "code-location", what: "`code_location` (`position`) values" },
];

/// The `Date` and `Duration` functions that `rustala!` on main knows
/// (`crates/rustala-macros/src/builtins.rs`).
const STDLIB_ON_MAIN: &[&str] = &[
    "Date.of_year_month_day",
    "Date.to_year_month_day",
    "Date.get_year",
    "Date.get_month",
    "Date.get_day",
    "Date.first_day_of_month",
    "Date.last_day_of_month",
    "Date.first_day_of_year",
    "Date.last_day_of_year",
    "Date.min",
    "Date.max",
    "Date.add_round_down",
    "Date.add_round_up",
    "Date.sub_round_down",
    "Date.sub_round_up",
    "Date.is_old_enough_rounding_down",
    "Date.is_old_enough_rounding_up",
    "Date.is_young_enough_rounding_down",
    "Date.is_young_enough_rounding_up",
    "Duration.positive",
];

/// For each feature the program uses, how many times. A standard-library
/// function or type that `rustala!` on main lacks is a feature of its own,
/// named as written (`Decimal.round_by_default`).
#[derive(Default, Debug, Clone)]
pub struct Usage {
    pub counts: BTreeMap<String, usize>,
}

/// What a feature id stands for.
pub fn describe(id: &str) -> String {
    match FEATURES.iter().find(|f| f.id == id) {
        Some(f) => f.what.to_string(),
        None => format!("standard library: `{id}`"),
    }
}

pub fn scan(sig: &[String], external: bool, missing: bool) -> Usage {
    let mut u = Usage::default();
    let mut add = |id: &str| *u.counts.entry(id.to_string()).or_default() += 1;
    let at = |i: usize| sig.get(i).map(String::as_str).unwrap_or("");
    for i in 0..sig.len() {
        let t = at(i);
        match t {
            "assertion" => add("assertion"),
            "declaration"
                if !matches!(at(i + 1), "structure" | "enumeration" | "scope" | "type") =>
            {
                let end = (i + 1..sig.len())
                    .find(|&j| matches!(at(j), "declaration" | "scope"))
                    .unwrap_or(sig.len());
                if !(i + 1..end).any(|j| at(j) == "equals") {
                    add("topdef-signature");
                }
            }
            "list of" => {
                // `list of x among l such that c` is a filter.
                if at(i + 2) == "among" {
                    add("list-comprehension");
                } else {
                    add("list-type");
                }
            }
            "[" => add("list-type"),
            "sum" | "contains" | "++" | "or if list empty" => add("list-aggregate"),
            "maximum" | "minimum" => {
                if at(i.wrapping_sub(1)) != "is" {
                    add("list-aggregate")
                }
            }
            "number" if at(i + 1) == "of" => add("list-aggregate"),
            "map each" | "exists" | "combine" | "sort" => add("list-comprehension"),
            "for" if at(i + 1) == "all" => add("list-comprehension"),
            "content" if at(i + 1) == "of" && at(i + 3) == "among" => {
                // `... is maximum` is an arg-max; without it, a search that
                // returns an optional.
                let extremum = (i..(i + 60).min(sig.len()))
                    .any(|j| at(j) == "is" && matches!(at(j + 1), "maximum" | "minimum"));
                add(if extremum {
                    "list-arg-extremum"
                } else {
                    "optional"
                });
            }
            "optional of" | "Present" | "Absent" => add("optional"),
            "state" => add("state"),
            "under condition" if at(i.wrapping_sub(2)) == "scope" => add("scope-condition"),
            "round" | "integer" | "money" if at(i + 1) == "of" => add("conversions"),
            "but replace" => add("struct-replace"),
            "xor" => add("xor"),
            "anything" if at(i + 1) == "of" && at(i + 2) == "type" => add("polymorphic"),
            "external" => add("external-type"),
            "code_location" => add("code-location"),
            _ => {
                let typed = t.len() >= 2
                    && t.starts_with(['+', '-', '*', '/', '<', '>'])
                    && t.ends_with(['!', '.', '$', '@', '^'])
                    && !matches!(t, "--" | "++");
                if typed {
                    add("typed-operators");
                }
                if let Some((m, f)) = t.split_once('.') {
                    let is_module = [
                        "Date",
                        "Duration",
                        "MonthYear",
                        "Period",
                        "Money",
                        "Integer",
                        "Decimal",
                        "List",
                    ]
                    .contains(&m);
                    if is_module && !f.is_empty() && !STDLIB_ON_MAIN.contains(&t) {
                        add(t);
                    }
                }
            }
        }
    }
    if external {
        add("external-module");
    }
    if missing {
        add("missing-module");
    }
    u
}
