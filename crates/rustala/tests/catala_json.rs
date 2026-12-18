//! Catala's JSON input and output tests (`tests/json`), ported to Rustala.
//!
//! Source: https://github.com/CatalaLang/catala (Apache-2.0), commit
//! a7142e887b2e3d72ea75768249263248944abc54. Each module names the file it
//! ports. `catala test-scope S --input {...}` is `json::run(s, "{...}")`;
//! with `-F json`, its output is compared with Catala's. Without `-F json`,
//! Catala prints the result for people, so the test checks the outputs'
//! values instead. "Catala:" marks results recorded in the Catala file,
//! "derived:" results worked out by hand. The `#[json = "..."] T` literals
//! of `tests/modules/good/text_use` and `text_dict_use` are tested here too.

use rustala::runtime::json::{run, RunError};
use rustala::{rustala, Money};

/// The JSON error message, as Catala prints it after "Failed to validate JSON:".
fn input_error<T: std::fmt::Debug>(result: Result<T, RunError>) -> String {
    match result {
        Err(RunError::Input(e)) => e.to_string(),
        other => panic!("expected a JSON input error, got {other:?}"),
    }
}

/// tests/json/good/simple.catala_en
mod json_simple {
    use super::*;
    rustala! {
      declaration scope S:
        input x content integer
        input y content boolean
        input z content money

        output r content money

      scope S:
        definition r equals if x > 0 and y then z else $0
    }

    #[test]
    fn catala() {
        // Catala: r = $123.00, $0.00, $123.32, $123.32, $123.00
        assert_eq!(run(s, r#"{"x":1,"y":true,"z":123}"#).unwrap(), r#"{"r":"123.00"}"#);
        assert_eq!(run(s, r#"{"x":0.0,"y":false,"z":123}"#).unwrap(), r#"{"r":"0.00"}"#);
        assert_eq!(run(s, r#"{"x":"999999999","y":true,"z":123.32}"#).unwrap(), r#"{"r":"123.32"}"#);
        assert_eq!(run(s, r#"{"x":"999999999","y":true,"z":"123.32"}"#).unwrap(), r#"{"r":"123.32"}"#);
        assert_eq!(run(s, r#"{"x":"999999999","y":true,"z":"123"}"#).unwrap(), r#"{"r":"123.00"}"#);
    }
}

/// tests/json/bad/simple.catala_en
mod json_bad_simple {
    use super::*;
    rustala! {
      declaration structure Str:
        data x content integer

      declaration scope S:
        input s content Str
        input x content integer
        input y content boolean
        input z content money

        output r content money

      scope S:
        definition r equals if s.x + x > 0 and y then z else $0
    }

    #[test]
    fn catala() {
        // Catala: At /s, missing object field x
        assert_eq!(input_error(run(s, r#"{"x":1,"y":true,"s":{}}"#)), "At /s, missing object field x");
        // Catala: Missing object field z
        assert_eq!(input_error(run(s, r#"{"x":1,"y":true,"s":{"x":1}}"#)), "Missing object field z");
        // Catala: At /x, no case matched: (two lines)
        assert_eq!(
            input_error(run(s, r#"{"x":"bla","y":true,"z":300,"s":{"x":1}}"#)),
            "At /x, no case matched:\n  Unexpected string instead of number\n  Unexpected string instead of numeric string"
        );
    }
}

/// tests/json/bad/lambdas.catala_en
mod json_bad_lambdas {
    use super::*;
    rustala! {
      declaration f
        content integer
        depends on x content integer
        equals
          x + 1

      declaration scope S:
        input i content integer depends on x content integer
        output r content integer

      scope S:
        definition r equals i of 3

      declaration structure Str:
        data f content integer depends on x content integer

      declaration scope S2:
        output r content Str

      scope S2:
        definition r equals Str { -- f: f }
    }

    #[test]
    fn catala() {
        // Catala: Cannot convert functional values from JSON
        assert_eq!(input_error(run(s, "{}")), "Cannot convert functional values from JSON");
        // Catala: {"r":{"f":"<function>"}}
        assert_eq!(run(s2, "{}").unwrap(), r#"{"r":{"f":"<function>"}}"#);
    }
}

/// tests/json/good/enums.catala_en
mod json_enums {
    use super::*;
    rustala! {
      declaration enumeration E:
        -- X
        -- Y
        -- Z

      declaration enumeration F:
        -- A content integer
        -- B
        -- C content E

      declaration scope T:
        input e content F
        output r content E

      scope T:
        definition r equals
          match e with pattern
          -- A content i : if i = 0 then X else Y
          -- B : Z
          -- C content e : e
    }

    #[test]
    fn catala() {
        assert_eq!(run(t, r#"{"e":{"A":0}}"#).unwrap(), r#"{"r":"X"}"#);
        assert_eq!(run(t, r#"{"e":"B"}"#).unwrap(), r#"{"r":"Z"}"#);
        assert_eq!(run(t, r#"{"e":{"C":"Z"}}"#).unwrap(), r#"{"r":"Z"}"#);
    }

    #[test]
    fn derived() {
        assert_eq!(input_error(run(t, r#"{"e":"D"}"#)), "At /e, D is not a case of F");
        assert_eq!(input_error(run(t, r#"{"e":{"A":0},"f":1}"#)), "Unexpected object field f");
    }
}

/// tests/json/good/dates.catala_en
mod json_dates {
    use super::*;
    rustala! {
      declaration scope S:
        input x content date
        input y content duration

        output rx content date
        output ry content duration
        output rz content duration

      scope S:
        date round up
        definition rx equals x
        definition ry equals y
        definition rz equals 1 year + 2 month
    }

    #[test]
    fn catala() {
        assert_eq!(
            run(s, r#"{"x":"2025-01-31","y":{"years":1}}"#).unwrap(),
            r#"{"rx":"2025-01-31","ry":{"years":1,"months":0,"days":0},"rz":{"years":1,"months":2,"days":0}}"#
        );
        assert_eq!(
            run(s, r#"{"x":{"year":2025,"month":1,"day":31},"y":{"years":1,"months":13,"days":-365}}"#).unwrap(),
            r#"{"rx":"2025-01-31","ry":{"years":1,"months":13,"days":-365},"rz":{"years":1,"months":2,"days":0}}"#
        );
    }
}

/// tests/json/good/nested.catala_en
mod json_nested {
    use super::*;
    rustala! {
      declaration structure S:
        data x content integer
        data y content boolean

      declaration structure SS:
        data a content S
        data b content S

      declaration enumeration E:
        -- A content S
        -- B

      declaration scope T:
        input e content E
        input s content SS

        output r content S

      scope T:
        definition r equals
          match e with pattern
          -- A content s : s
          -- B :
            // removes unused warning
            if s.b.y and s.b.x > 0 then s.a else s.b
    }

    #[test]
    fn catala() {
        let input = r#"{"e":"B","s":{"a":{"x":1,"y":false},"b":{"x":2,"y":false}}}"#;
        assert_eq!(run(t, input).unwrap(), r#"{"r":{"x":"2","y":false}}"#);
    }

    #[test]
    fn derived() {
        let input = r#"{"e":{"A":{"x":5,"y":true}},"s":{"a":{"x":1,"y":false},"b":{"x":2,"y":false}}}"#;
        assert_eq!(run(t, input).unwrap(), r#"{"r":{"x":"5","y":true}}"#);
        assert_eq!(
            input_error(run(t, r#"{"e":"B","s":{"a":{"x":1,"y":false},"b":{"x":2}}}"#)),
            "At /s/b, missing object field y"
        );
    }
}

/// tests/json/good/tuples.catala_en
mod json_tuples {
    use super::*;
    rustala! {
      declaration scope S:
        input x content (integer, integer, integer)

        output r content (integer, integer, integer)

      scope S:
        definition r equals x
    }

    #[test]
    fn catala() {
        assert_eq!(run(s, r#"{"x":[1,2,3]}"#).unwrap(), r#"{"r":["1","2","3"]}"#);
    }
}

/// tests/json/good/optionals.catala_en
mod json_optionals {
    use super::*;
    rustala! {
      declaration scope S:
        input x content integer
        input y content optional of boolean
        context z content integer

        output r content integer

      scope S:
        definition z equals 3
        definition r equals x + if y = Absent then 1 else 0 + z
    }

    #[test]
    fn catala() {
        // Catala: r = 2, then r = 4
        assert_eq!(run(s, r#"{"x":1,"y":true,"z":1}"#).unwrap(), r#"{"r":"2"}"#);
        assert_eq!(run(s, r#"{"x":1,"y":true}"#).unwrap(), r#"{"r":"4"}"#);
    }

    #[test]
    fn derived() {
        // `y` missing is Absent: 1 + 1
        assert_eq!(run(s, r#"{"x":1}"#).unwrap(), r#"{"r":"2"}"#);
    }
}

/// tests/json/good/more_optionals.catala_en
mod json_more_optionals {
    use super::*;
    rustala! {
      declaration structure Slot:
        data share content optional of decimal

      declaration scope S:
        input slot content Slot
        input shares content list of optional of decimal
        output echo_slot content Slot
        output echo_shares content list of optional of decimal

      scope S:
        definition echo_slot equals slot
        definition echo_shares equals shares
    }

    #[test]
    fn catala() {
        let absent = r#"{"echo_slot":{"share":"Absent"},"echo_shares":["Absent"]}"#;
        assert_eq!(run(s, r#"{"slot":{},"shares":[{}]}"#).unwrap(), absent);
        assert_eq!(run(s, r#"{"slot":{"share":null},"shares":[null]}"#).unwrap(), absent);
        assert_eq!(run(s, r#"{"slot":{"share":"Absent"},"shares":["Absent"]}"#).unwrap(), absent);
        assert_eq!(
            run(s, r#"{"slot":{"share":{"Present":"1/2"}},"shares":[{"Present":"0.5"}]}"#).unwrap(),
            r#"{"echo_slot":{"share":{"Present":"1/2"}},"echo_shares":[{"Present":"1/2"}]}"#
        );
        assert_eq!(
            run(s, r#"{"slot":{"share":"1/2"},"shares":[]}"#).unwrap(),
            r#"{"echo_slot":{"share":{"Present":"1/2"}},"echo_shares":[]}"#
        );
    }
}

/// tests/json/good/alltypes_en.catala_en
mod json_alltypes {
    use super::*;
    rustala! {
      declaration enumeration Tenûm:
        -- Ĉ content boolean
        -- Ĉ2 content integer

      declaration structure Tstrûc:
        data f_ê content list of Tenûm
        data f_1 content (date, duration, duration, duration, duration)
        data f_ôô content (optional of Period, optional of Period)
        data f_ûû content list of (decimal, money)
        data f_ô content optional of integer

      declaration scope Ŝ:
        output ô content Tstrûc

      scope Ŝ:
        definition ô equals
          Tstrûc {
            -- f_ê : [Ĉ content true; Ĉ content false; Ĉ2 content -1000000]
            -- f_1 : (|0000-01-01|, 0 day, 1 year, 2 year + 1 month + 2 day, -1 year + 2 day)
            -- f_ôô : (Absent, Present content Period { -- begin: |2001-01-01| -- end: |2001-07-01| })
            -- f_ûû : [(0.0, $0); (-1000.0, -$1000); (1000.000001, $1000.01); (-0.0000001, -$0); (-9.99, -$9.99); (-10.01, -$10.01)]
            -- f_ô : Absent
      }
    }

    #[test]
    fn catala() {
        let expected = r#"{"ô":{"f_ê":[{"Ĉ":true},{"Ĉ":false},{"Ĉ2":"-1000000"}],"f_1":["0000-01-01",{"years":0,"months":0,"days":0},{"years":1,"months":0,"days":0},{"years":2,"months":1,"days":2},{"years":-1,"months":0,"days":2}],"f_ôô":["Absent",{"Present":{"begin":"2001-01-01","end":"2001-07-01"}}],"f_ûû":[["0","0.00"],["-1000","-1000.00"],["1000000001/1000000","1000.01"],["-1/10000000","0.00"],["-999/100","-9.99"],["-1001/100","-10.01"]],"f_ô":"Absent"}}"#;
        assert_eq!(run(ŝ, "{}").unwrap(), expected);
    }

    #[test]
    fn derived() {
        // Reading back what was written gives the same value.
        use rustala::runtime::json::{FromJson, ToJson};
        let out = ŝ(&ŜIn {}).unwrap();
        let again = ŜOut::from_json(&out.to_json()).unwrap();
        assert_eq!(again, out);
        let _ = Money::from_cents(0);
    }
}

/// tests/modules/good/text.catala_en: an external module, written here in
/// Rust as Catala's test writes it in OCaml (`tests/modules/good/ocaml/text.ml`).
mod text {
    use rustala::runtime::json::{FromJson, JsonError, ToJson, Value};
    use rustala::runtime::ops::{Compare, Equal, Site};
    use rustala::{rustala, Error, Integer};

    rustala! {
      > Module Text external

      metadata {
        declaration type Text: external

        declaration foo content Text
        declaration bar content Text
        declaration fortytwo content Text
        declaration of_int content Text depends on x content integer
      }
    }

    /// A string.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Text(pub String);

    impl Equal for Text {
        fn equal(&self, other: &Self, _: Site) -> Result<bool, Error> {
            Ok(self == other)
        }
    }

    impl Compare for Text {
        fn compare(&self, other: &Self, _: Site) -> Result<std::cmp::Ordering, Error> {
            Ok(self.0.cmp(&other.0))
        }
    }

    impl FromJson for Text {
        fn from_json(value: &Value) -> Result<Self, JsonError> {
            value.as_str().map(|s| Text(s.to_string())).ok_or_else(|| JsonError::new("expected a string"))
        }
    }

    impl ToJson for Text {
        fn to_json(&self) -> Value {
            Value::String(self.0.clone())
        }
    }

    pub fn foo() -> Result<Text, Error> {
        Ok(Text("foo\\".to_string()))
    }

    pub fn bar() -> Result<Text, Error> {
        Ok(Text("bąr".to_string()))
    }

    pub fn fortytwo() -> Result<Text, Error> {
        Ok(Text("42".to_string()))
    }

    pub fn of_int(x: Integer) -> Result<Text, Error> {
        Ok(Text(x.to_string()))
    }
}

/// tests/modules/good/text_use.catala_en
mod text_use {
    use rustala::rustala;
    rustala! {
      > Using Text

      metadata {
        declaration scope S:
          output foo content Text
          output bar content Text
          output foo_lt_bar content boolean
          output foo_gt_bar content boolean
          output answer content Text
          output answer_eq content boolean
          output answer_order content boolean
      }

      scope S:
        definition foo equals Text.foo
        definition bar equals Text.bar
        definition foo_lt_bar equals Text.foo < bar
        definition foo_gt_bar equals foo > Text.bar
        definition answer equals Text.of_int of 42
        definition answer_eq equals answer = Text.fortytwo
        definition answer_order equals Text.of_int of 19 < answer and answer < Text.of_int of 72

      metadata {
        declaration scope S2:
          output n1 content Text
          output n2 content Text

        scope S2:
          definition n1 equals #[json = "\"2243\""]Text
          definition n2 equals Text.of_int of 2243
          assertion n1 = n2
          assertion Text.foo = #[json = "\"foo\\\\\""]Text
          assertion Text.bar = #[json = "\"bąr\""]Text
      }
    }
}

#[test]
fn text_use() {
    // derived (Catala records no output): "foo\" > "bąr" as strings.
    let out = text_use::s(&text_use::SIn {}).unwrap();
    assert!(!out.foo_lt_bar);
    assert!(out.foo_gt_bar);
    assert!(out.answer_eq);
    assert!(out.answer_order);
    // The scope's assertions on the JSON literals hold.
    let out = text_use::s2(&text_use::S2In {}).unwrap();
    assert_eq!(out.n1, text::Text("2243".to_string()));
}

/// The enumeration of tests/modules/good/mod_def.catala_en, which
/// `text_dict` uses.
mod mod_def {
    use rustala::rustala;
    rustala! {
      > Module Mod_def

      metadata {
        declaration enumeration Mod_def:
          -- Yes
          -- No
          -- Maybe
          -- Something content integer
      }
    }
}

/// tests/modules/good/text_dict.catala_en (with `> Module` before the
/// `> Using` lines, as Rustala requires), an external module written here
/// in Rust (Catala's is `tests/modules/good/ocaml/text_dict.ml`).
mod text_dict {
    use rustala::runtime::ops::{Compare, Equal, Site};
    use rustala::{rustala, Error};

    rustala! {
      > Module Text_dict external

      > Using Text
      > Using Mod_def

      metadata {
        declaration type Text_dict: external

        declaration empty content Text_dict

        declaration store content Text_dict
          depends on dict content Text_dict,
                     key content Text,
                     value content Mod_def

        declaration find content optional of Mod_def
          depends on dict content Text_dict,
                     key content Text
      }
    }

    use crate::mod_def::Mod_def;
    use crate::text::Text;

    #[derive(Clone, Debug, PartialEq, Default)]
    #[allow(non_camel_case_types)]
    pub struct Text_dict(Vec<(String, Mod_def)>);

    impl Equal for Text_dict {
        fn equal(&self, other: &Self, _: Site) -> Result<bool, Error> {
            Ok(self == other)
        }
    }

    impl Compare for Text_dict {
        fn compare(&self, other: &Self, _: Site) -> Result<std::cmp::Ordering, Error> {
            Ok(self.0.len().cmp(&other.0.len()))
        }
    }

    pub fn empty() -> Result<Text_dict, Error> {
        Ok(Text_dict::default())
    }

    pub fn store(dict: Text_dict, key: Text, value: Mod_def) -> Result<Text_dict, Error> {
        let mut dict = dict;
        dict.0.retain(|(k, _)| *k != key.0);
        dict.0.push((key.0, value));
        Ok(dict)
    }

    pub fn find(dict: Text_dict, key: Text) -> Result<Option<Mod_def>, Error> {
        Ok(dict.0.iter().find(|(k, _)| *k == key.0).map(|(_, v)| v.clone()))
    }
}

/// tests/modules/good/text_dict_use.catala_en, with `Mod_def.Mod_def.Yes`
/// for Catala's module-qualified constructor `Mod_def.Yes`.
mod text_dict_use {
    use rustala::rustala;
    rustala! {
      > Using Text_dict as Dict
      > Using Text
      > Using Mod_def

      declaration scope S:
        internal dict content Dict.Text_dict
        output o content (optional of Mod_def, optional of Mod_def, optional of Mod_def)

      declaration dict_of_list content Dict.Text_dict
        depends on bindings content list of (Text, Mod_def)
        equals
        combine all (k, v) among bindings in dict initially Dict.empty
          with Dict.store of dict, k, v

      scope S:
        definition dict equals dict_of_list of [
          (#[json="\"1\""]Text, Mod_def.Mod_def.Yes);
          (#[json="\"2\""]Text, Mod_def.Mod_def.No);
          (#[json="\"3\""]Text, Mod_def.Mod_def.Maybe);
          (#[json="\"4\""]Text, Mod_def.Mod_def.Maybe);
          (#[json="\"5\""]Text, Mod_def.Mod_def.Maybe);
          (#[json="\"6\""]Text, Mod_def.Mod_def.Maybe);
          (#[json="\"12\""]Text, Mod_def.Mod_def.Maybe)
        ]

        definition o equals ((Dict.find of dict, #[json="\"3\""]Text), (Dict.find of dict, #[json="\"7\""]Text), (Dict.find of dict, #[json="\"1\""]Text))
    }
}

#[test]
fn text_dict_use() {
    use mod_def::Mod_def;
    // derived (Catala records no output): keys "3" and "1" are stored, "7" is not.
    let out = text_dict_use::s(&text_dict_use::SIn {}).unwrap();
    assert_eq!(out.o, (Some(Mod_def::Maybe), None, Some(Mod_def::Yes)));
}

/// tests/json/good/alltypes_fr.catala_fr, through `rustala_fr!`, with `€`
/// written `EUR`, `champ_d_application` for `champ d'application` (Rust
/// tokens), and `Période.Période` for the bare `Période`, which
/// `rustala_fr!` does not resolve. Catala writes JSON with the program's own spelling of the
/// standard library's names (`"Présent"`, `"début"`, `"fin"`); Rustala
/// writes them in English (`"Present"`, `"begin"`, `"end"`), as it does for
/// an English program.
mod json_alltypes_fr {
    use super::*;
    use rustala::rustala_fr;
    rustala_fr! {
      déclaration énumération Tenûm:
        -- Ĉ contenu booléen
        -- Ĉ2 contenu entier

      déclaration structure Tstrûc:
        donnée f_ê contenu liste de Tenûm
        donnée f_1 contenu (date, durée, durée, durée)
        donnée f_ôô contenu (optionnel de Période.Période, optionnel de Période.Période)
        donnée f_ûû contenu liste de (décimal, argent)

      déclaration champ_d_application Ŝ:
        résultat ô contenu Tstrûc

      champ_d_application Ŝ:
        définition ô égal à
          Tstrûc {
            -- f_ê : [Ĉ contenu vrai; Ĉ contenu faux; Ĉ2 contenu -1000000]
            -- f_1 : (|0000-01-01|, 0 jour, 1 an, 2 an + 1 mois + 2 jour)
            -- f_ôô : (Absent, Présent contenu Période.Période { -- début: |2001-01-01| -- fin: |2001-07-01| })
            -- f_ûû : [(0,0, 0 EUR); (-1000,0, -1000 EUR); (1000,000001, 1000,01 EUR); (-0,0000001, -0 EUR); (-9,99, -9,99 EUR); (-10,01, -10,01 EUR)]
      }
    }

    #[test]
    fn catala() {
        // Catala's output, with "Present", "begin" and "end" for "Présent", "début" and "fin".
        let expected = r#"{"ô":{"f_ê":[{"Ĉ":true},{"Ĉ":false},{"Ĉ2":"-1000000"}],"f_1":["0000-01-01",{"years":0,"months":0,"days":0},{"years":1,"months":0,"days":0},{"years":2,"months":1,"days":2}],"f_ôô":["Absent",{"Present":{"begin":"2001-01-01","end":"2001-07-01"}}],"f_ûû":[["0","0.00"],["-1000","-1000.00"],["1000000001/1000000","1000.01"],["-1/10000000","0.00"],["-999/100","-9.99"],["-1001/100","-10.01"]]}}"#;
        assert_eq!(run(ŝ, "{}").unwrap(), expected);
    }
}

/// tests/json/good/locations.catala_en: the position written as JSON.
mod json_locations {
    use super::*;
    rustala! {
      declaration f
        content code_location
        depends on
          #[implicit_position_argument]
          pos content code_location,
          x content integer
        equals
          pos

      declaration scope S:
        output r content code_location

      scope S:
        definition r equals f of 3
    }

    #[test]
    fn catala() {
        // Catala: {"r":{"file":"tests/json/good/locations.catala_en","start":{"line":15,"character":23},"end":{"line":15,"character":24}}}
        // here with this file's name and the position of `f` in it.
        let source = include_str!("catala_json.rs");
        let needle = "definition r equals f of 3";
        let (index, text) = source.lines().enumerate().find(|(_, l)| l.trim_end().ends_with(needle)).unwrap();
        let line = index + 1;
        let column = text.find("f of 3").unwrap() + 1;
        let expected = format!(
            r#"{{"r":{{"file":"{}","start":{{"line":{line},"character":{column}}},"end":{{"line":{line},"character":{}}}}}}}"#,
            file!(),
            column + 1
        );
        assert_eq!(run(s, "{}").unwrap(), expected);
    }
}
