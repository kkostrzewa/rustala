//! Catala's JSON input and output tests (`tests/json`), ported to Rustala.
//!
//! Source: https://github.com/CatalaLang/catala (Apache-2.0), commit
//! a7142e887b2e3d72ea75768249263248944abc54. Each module names the file it
//! ports. `catala test-scope S --input {...}` is `json::run(s, "{...}")`;
//! with `-F json`, its output is compared with Catala's. Without `-F json`,
//! Catala prints the result for people, so the test checks the outputs'
//! values instead. "Catala:" marks results recorded in the Catala file,
//! "derived:" results worked out by hand.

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
        // Catala: At /x, no case matched: Unexpected string instead of number
        assert_eq!(
            input_error(run(s, r#"{"x":"bla","y":true,"z":300,"s":{"x":1}}"#)),
            r#"At /x, expected an integer, found "bla""#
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
