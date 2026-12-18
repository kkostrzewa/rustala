//! Catala's tests of attributes, and of name clashes between top-level
//! definitions and scopes, ported to Rustala.
//!
//! Source: https://github.com/CatalaLang/catala (Apache-2.0), commit
//! a7142e887b2e3d72ea75768249263248944abc54. Each module names the file it
//! ports. Assertions marked "Catala:" check the result recorded in that
//! file's output; "derived:" ones are worked out by hand from Catala's rules.
//! Catala's `##` comments are written `///`, and its `#` comments `//`.

use rustala::{rustala, Decimal};

/// tests/attributes/good/debug_print.catala_en. Rustala ignores
/// `#[debug.print]` (Catala prints the value with `--debug`).
mod attributes_debug_print {
    use super::*;
    rustala! {
      #[test] declaration scope A:
        output w content integer
        output x content integer
        output y content integer
        output z content decimal

      scope A:
        definition w equals #[debug.print] 4 - 2 - 2
        definition x equals 4 - #[debug.print = "value of x"] (2 - 2)
        definition y equals 4 - #[debug.print] 2 - -2
        definition z equals 200 / 2 * 4.0 - 50.0 / - (5.0 - #[debug.print] 20 / 2)
    }

    #[test]
    fn catala() {
        let out = a(&AIn {}).unwrap();
        assert_eq!(out.w, 0.into());
        assert_eq!(out.x, 4.into());
        assert_eq!(out.y, 4.into());
        assert_eq!(out.z, Decimal::percent(39_000));
    }
}

/// tests/attributes/good/parser_conflict.catala_en
mod attributes_parser_conflict {
    use super::*;
    rustala! {
      #[test] declaration scope S:
        output x content integer
        output y content integer

      scope S:
        definition x equals #[attr_exp] 33
        #[attr_def]
        definition y equals 44

      declaration enumeration E:
        #[attr.field] -- Constr

      #[attr.enumdecl]
      declaration enumeration F:
        -- Foo
    }

    #[test]
    fn derived() {
        let out = s(&SIn {}).unwrap();
        assert_eq!(out.x, 33.into());
        assert_eq!(out.y, 44.into());
        let _ = (E::Constr, F::Foo);
    }
}

/// tests/attributes/good/java_doc.catala_en (Catala's test checks the Java
/// backend's output; this checks the program's results).
mod attributes_java_doc {
    use super::*;
    rustala! {
      /// A very complex enumeration such that:
      /// small line
      /// another small line
      declaration enumeration E:
        /// Case A
        -- A
        /// Case B
        -- B content integer

      /// A not-so-much complex structure
      declaration structure S:
        /// Contains something
        data x1 content integer
        #[doc="Contains something else"]
        data x2 content integer

      /// A structure following another one,
      // something irrelevant
      /// documented with comments
      #[doc="and an attribute"]
      declaration structure U:
        /// Contains an integer
        data y content integer

      /// A simple scope named T
      declaration scope T:
        /// An integer input
        input x content integer
        /// An enum input
        // something irrelevant
        /// named e
        input e content E
        /// A context variable
        context c content integer
        /// An internal variable
        internal i content integer

        /// The computation result in a struct
        output s content S
        /// Another result, in a struct documented with an attribute
        output u content U

      scope T:
        definition c equals 0
        definition i equals 0
        definition s equals
          S { -- x1: x -- x2: match e with pattern -- A : c + i -- B content x : x }
        definition u equals U { -- y: x }
    }

    #[test]
    fn derived() {
        let out = t(&TIn { x: 1.into(), e: E::B(7.into()), c: None }).unwrap();
        assert_eq!(out.s, S { x1: 1.into(), x2: 7.into() });
        assert_eq!(out.u, U { y: 1.into() });
        let out = t(&TIn { x: 1.into(), e: E::A, c: Some(5.into()) }).unwrap();
        assert_eq!(out.s.x2, 5.into());
    }
}

/// tests/attributes/good/simple.catala_en, with the multi-line attribute
/// on one line (Rust's lexer rejects its string), without the `#` comment,
/// and with definitions of the outputs: Catala only warns that they are
/// never defined, where Rustala rejects a scope that would always fail.
mod attributes_simple {
    use super::*;
    rustala! {
      #[passthrough.attr = "Referring to the scope declaration"]
      declaration scope S:
        context output bla content integer
        output x content money
        #[passthrough.attr.unit]
        #[passthrough.a]
        output o content money
        #[passthrough.attr.expr = false]
        #[passthrough.attr.multi = "string"]
        output o2 content (money, #[passthrough.attr.typ] integer)

      #[passthrough.struct.attribute]
      declaration scope S2:
        output x content integer

      declaration structure Str:
        #[passthrough.field.lbl = "psst"]
        data fld content #[passthrough.typ] integer
        data fld2 content #[passthrough.attributes.can = "be multi- line as well"] (integer, date)

      #[passthrough.enum00]
      #[passthrough.this.is_an = Enum]
      declaration enumeration Enu:
        -- Foo
        #[passthrough.constructor = "Bar"]
        -- Bar

      #[passthrough.block]
      scope S:
        definition bla equals 0
        definition x equals $1
        definition o equals $2
        definition o2 equals ($3, #[passthrough.e] 4)

      scope S2:
        definition x equals 5
    }

    #[test]
    fn derived() {
        let out = s(&SIn { bla: Some(1.into()) }).unwrap();
        assert_eq!(out.bla, 1.into());
        assert_eq!(out.o2.1, 4.into());
        assert_eq!(s2(&S2In {}).unwrap().x, 5.into());
        let _ = (Enu::Foo, Enu::Bar);
    }
}

/// tests/name_resolution/good/conflicts.catala_en
mod name_resolution_conflicts {
    use super::*;
    rustala! {
      declaration structure Assert_in:
        data assert content integer

      declaration structure Assert__1:
        data assert content integer

      declaration assert content integer depends on assert__1 content integer
        equals assert__1

      declaration closure_assert content (Assert_in, Assert__1)
        equals (Assert_in { -- assert: 99 }, Assert__1 { -- assert: 199 })

      declaration scope Assert:
        output assert condition

      scope Assert:
        definition assert equals
        let assert equals map each x among [0] to (x+1) in false
    }

    #[test]
    fn catala() {
        assert!(!assert(&AssertIn {}).unwrap().assert);
    }

    #[test]
    fn derived() {
        // The top-level definition `assert` is generated as `assert_`, since
        // scope `Assert`'s function is `assert`.
        assert_eq!(assert_(7.into()).unwrap(), 7.into());
        assert_eq!(closure_assert().unwrap().0.assert, 99.into());
        assert_eq!(closure_assert().unwrap().1.assert, 199.into());
    }
}
