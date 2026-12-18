//! The languages Catala is written in. Rustala is English-only, so French
//! and Polish programs are translated to English keywords.

use crate::tables;

/// One language's surface syntax, as Catala's `languages/*.json` gives it.
pub struct Spec {
    /// (this language, English) for every keyword, multi-word ones included.
    pub keywords: &'static [(&'static str, &'static str)],
    /// (this language, English) for primitive types and builtin functions,
    /// which Catala lexes as ordinary lowercase identifiers.
    pub builtins: &'static [(&'static str, &'static str)],
    /// `Present` and `Absent`.
    pub constructors: &'static [(&'static str, &'static str)],
    pub decimal_separator: char,
    pub money_unit: &'static str,
    pub money_unit_right: bool,
    pub money_delim: char,
    pub include: &'static str,
    pub module_use: &'static str,
    pub module_alias: &'static str,
    pub external: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Fr,
    Pl,
}

impl Lang {
    /// The language of a file, from its extension (`.catala_en`, ...).
    pub fn of_path(path: &std::path::Path) -> Option<Lang> {
        match path.extension()?.to_str()? {
            "catala_en" => Some(Lang::En),
            "catala_fr" => Some(Lang::Fr),
            "catala_pl" => Some(Lang::Pl),
            _ => None,
        }
    }

    pub fn spec(self) -> &'static Spec {
        match self {
            Lang::En => &tables::EN,
            Lang::Fr => &tables::FR,
            Lang::Pl => &tables::PL,
        }
    }

    /// The English name of a standard-library module (`Durée` is `Duration`).
    pub fn stdlib_module(self, name: &str) -> Option<&'static str> {
        const EN: &[&str] = &[
            "Date",
            "Duration",
            "MonthYear",
            "Period",
            "Money",
            "Integer",
            "Decimal",
            "List",
        ];
        if let Some(en) = EN.iter().find(|m| **m == name) {
            return Some(en);
        }
        match self {
            Lang::Fr => tables::FR_MODULES
                .iter()
                .find(|(fr, _)| *fr == name)
                .map(|(_, en)| *en),
            _ => None,
        }
    }

    /// The English name of a standard-library function, type, case or field.
    pub fn stdlib_member(self, name: &str) -> Option<&'static str> {
        match self {
            Lang::Fr => tables::FR_STDLIB
                .iter()
                .find(|(fr, _)| *fr == name)
                .map(|(_, en)| *en),
            _ => None,
        }
    }
}
