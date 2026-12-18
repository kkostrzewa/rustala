//! Catala tests that Rustala already supported but had not ported yet:
//! booleans, literals, input/output kinds, structures, `let`, name
//! resolution, and programs from Catala's backend and IR tests.
//!
//! Source: https://github.com/CatalaLang/catala (Apache-2.0), commit
//! a7142e887b2e3d72ea75768249263248944abc54. Each module names the file it
//! ports; the programs Catala rejects are in `compile_fail/catala_*.rs`.
//!
//! Assertions marked "Catala:" check the result recorded in that file's
//! `catala test-scope` output. Those marked "derived:" check what the
//! Catala test does not run (several of these tests only print Catala's
//! intermediate languages or a backend's output), worked out by hand from
//! Catala's rules.
//!
//! Kept apart from `catala_conformance.rs` so that work on other features
//! does not touch this file.

// Catala allows these names (Greek and Cyrillic identifiers, and many
// enumeration cases that the program never builds).
#![allow(uncommon_codepoints, confusable_idents, dead_code)]

use rustala::runtime::Error;
use rustala::{rustala, Decimal, Money};

fn decimal(text: &str) -> Decimal {
    text.parse().unwrap()
}

/// tests/arithmetic/good/trivial.catala_en
mod arithmetic_trivial {
    use super::*;
    rustala! {
      declaration scope A:
        output w content decimal
        output m content money

      scope A:
        definition w equals 12312.1231231231
        definition m equals $12345678
    }

    /// Catala: `w = 12,312.123,123…` and `m = $12,345,678.00`.
    #[test]
    fn catala() {
        let out = a(&AIn {}).unwrap();
        assert_eq!(out.w, decimal("12312.1231231231"));
        assert_eq!(out.m, Money::from_units(12_345_678));
        assert_eq!(out.m.to_string(), "$12,345,678.00");
    }
}

/// tests/bool/good/test_bool.catala_en
mod bool_test_bool {
    use super::*;
    rustala! {
      declaration scope TestBool:
        context output foo content boolean
        context output bar content integer

      scope TestBool:
        definition bar equals 1
        definition foo under condition bar >= 0 consequence equals true
        definition foo under condition bar < 0 consequence equals false
    }

    /// Catala: `foo = true`, `bar = 1`.
    #[test]
    fn catala() {
        let out = test_bool(&TestBoolIn { foo: None, bar: None }).unwrap();
        assert!(out.foo);
        assert_eq!(out.bar, 1.into());
    }

    /// derived: a caller's `bar` below zero selects the other definition.
    #[test]
    fn derived() {
        let out = test_bool(&TestBoolIn { foo: None, bar: Some((-1).into()) }).unwrap();
        assert!(!out.foo);
    }
}

/// tests/bool/good/test_precedence.catala_en
mod bool_test_precedence {
    use super::*;
    rustala! {
      declaration scope TestBool:
        context output foo content boolean

      scope TestBool:
        definition foo equals true and not false and false = false
    }

    /// Catala: `foo = true` (`=` binds tighter than `and`, `not` tighter
    /// still).
    #[test]
    fn catala() {
        assert!(test_bool(&TestBoolIn { foo: None }).unwrap().foo);
    }
}

/// tests/io/good/all_io.catala_en
mod io_all_io {
    use super::*;
    rustala! {
      declaration scope A:
        internal a content integer
        output b content integer
        input c content integer
        input output d content integer
        context e content integer
        context output f content integer

      scope A:
        definition a equals 0
        definition b equals a + 1
        definition e equals b + c + d + 1
        definition f equals e + 1
    }

    /// derived: Catala's test only prints the program's default calculus,
    /// whose result is `{ b; d; f }` and whose input holds `c`, `d`, `e`
    /// and `f`.
    #[test]
    fn derived() {
        let out = a(&AIn { c: 2.into(), d: 3.into(), e: None, f: None }).unwrap();
        assert_eq!((out.b, out.d, out.f), (1.into(), 3.into(), 8.into()));
        let out = a(&AIn { c: 2.into(), d: 3.into(), e: Some(10.into()), f: None }).unwrap();
        assert_eq!(out.f, 11.into());
        let out = a(&AIn { c: 2.into(), d: 3.into(), e: None, f: Some(0.into()) }).unwrap();
        assert_eq!(out.f, 0.into());
    }
}

/// tests/metadata/good/test_markup_refactoring.catala_en
mod metadata_test_markup_refactoring {
    use super::*;
    rustala! {
      declaration enumeration E:
        -- A
        -- B

      declaration scope S:
        context output a content E

      declaration scope S2:
        context output b content E

      scope S:
        definition a equals A

      scope S2:
        definition b equals B
    }

    /// Catala: `a = A` and `b = B`.
    #[test]
    fn catala() {
        assert_eq!(s(&SIn { a: None }).unwrap().a, E::A);
        assert_eq!(s2(&S2In { b: None }).unwrap().b, E::B);
    }
}

/// tests/name_resolution/good/cyrillic.catala_en
#[allow(non_snake_case)]
mod name_resolution_cyrillic {
    use super::*;
    rustala! {
      declaration scope IncomeTax2:
        context суммаНалоговыхБаз content money
        output суммаНалоговыхБаг content money // doesn't mean anything, but could trigger a conflict

      scope IncomeTax2:
        definition суммаНалоговыхБаз equals $10
        definition суммаНалоговыхБаг equals суммаНалоговыхБаз
    }

    /// Catala: `суммаНалоговыхБаг = $10.00`.
    #[test]
    fn catala() {
        let out = income_tax2(&IncomeTax2In { суммаНалоговыхБаз: None }).unwrap();
        assert_eq!(out.суммаНалоговыхБаг, Money::from_units(10));
    }
}

/// tests/name_resolution/good/greek.catala_en
#[allow(non_snake_case)]
mod name_resolution_greek {
    use super::*;
    rustala! {
      declaration enumeration ΑΒΓ:
        -- Α
        -- Β
        -- Γ
        -- Δ

      declaration structure Αβɣ:
        data α content ΑΒΓ
        data β content ΑΒΓ
        data ɣ content ΑΒΓ
        data δ content ΑΒΓ

      declaration scope S:
        output αβɣ content Αβɣ

      scope S:
        definition αβɣ equals Αβɣ {
          -- α: Α
          -- β: Β
          -- ɣ: Γ
          -- δ: Δ
        }
    }

    /// Catala: `αβɣ = Αβɣ { -- α: Α -- β: Β -- ɣ: Γ -- δ: Δ }`.
    #[test]
    fn catala() {
        let out = s(&SIn {}).unwrap().αβɣ;
        assert_eq!((out.α, out.β, out.ɣ, out.δ), (ΑΒΓ::Α, ΑΒΓ::Β, ΑΒΓ::Γ, ΑΒΓ::Δ));
    }
}

/// tests/name_resolution/good/let_in.catala_en
mod name_resolution_let_in {
    use super::*;
    rustala! {
      declaration scope S:
        context output a content A
        context output b content B

      declaration structure A:
         data x content decimal
         data y content B

      declaration structure B:
         data y content boolean
         data z content decimal

      scope S:
         definition b equals let b equals 42 in B { -- y: true -- z: decimal of b}
         definition a equals
           let b equals
             if b.y
             then B { -- y: false -- z: -1.0 }
             else B { -- y: true  -- z: -2.0 }
           in
           let a equals 2.0 * b.z in
           A { -- x: a -- y : b }

      // Check scope of let-in vs scope variable
      declaration scope S2:
         x scope S
         output y content integer

      scope S2:
        definition y equals
          let x equals 0 in
          x + 1
    }

    /// Catala: `a = A { -- x: -2.0 -- y: B { -- y: false -- z: -1.0 } }`,
    /// `b = B { -- y: true -- z: 42.0 }`, and S2's `y = 1`.
    #[test]
    fn catala() {
        let out = s(&SIn { a: None, b: None }).unwrap();
        assert_eq!(out.a.x, decimal("-2"));
        assert!(!out.a.y.y);
        assert_eq!(out.a.y.z, decimal("-1"));
        assert!(out.b.y);
        assert_eq!(out.b.z, decimal("42"));
        assert_eq!(s2(&S2In {}).unwrap().y, 1.into());
    }
}

/// tests/name_resolution/good/out_of_order.catala_en
mod name_resolution_out_of_order {
    use super::*;
    rustala! {
      declaration scope S:
        context output a content A
        context output b content B

      declaration structure A:
         data x content integer
         data y content B

      declaration structure B:
         data y content boolean
         data z content decimal

      scope S:
         definition b equals B { -- y: true -- z: 0.0}
         definition a equals A { -- x: 0 -- y : b }
    }

    /// Catala: `a = A { -- x: 0 -- y: B { -- y: true -- z: 0.0 } }`,
    /// `b = B { -- y: true -- z: 0.0 }`.
    #[test]
    fn catala() {
        let out = s(&SIn { a: None, b: None }).unwrap();
        assert_eq!(out.a.x, 0.into());
        assert!(out.a.y.y && out.b.y);
        assert_eq!((out.a.y.z, out.b.z), (decimal("0"), decimal("0")));
    }
}

/// tests/scope/bad/scope.catala_en: Catala runs it and fails with a
/// conflict, so Rustala returns `Error::Conflict`.
mod scope_bad_scope {
    use super::*;
    rustala! {
      declaration scope A:
        output a content integer
        output b content integer
        internal c content boolean

      scope A:
        definition c equals false
        definition a under condition c consequence equals 42
        definition a under condition not c consequence equals 0
        definition b under condition not c consequence equals 1337
        definition b under condition not c consequence equals 0
    }

    /// Catala: "conflict between multiple valid consequences for assigning
    /// the same variable", at the two definitions of `b`.
    #[test]
    fn catala() {
        match a(&AIn {}) {
            Err(Error::Conflict { applicable, .. }) => {
                let source = include_str!("catala_basics.rs");
                let lines: Vec<&str> = applicable
                    .iter()
                    .map(|i| source.lines().nth(i.line as usize - 1).unwrap().trim())
                    .collect();
                assert_eq!(
                    lines,
                    [
                        "definition b under condition not c consequence equals 1337",
                        "definition b under condition not c consequence equals 0"
                    ]
                );
            }
            other => panic!("expected a conflict, got {other:?}"),
        }
    }
}

/// tests/struct/good/ambiguous_fields.catala_en
mod struct_ambiguous_fields {
    use super::*;
    rustala! {
      declaration structure Foo:
        data f content integer

      declaration structure Bar:
        data f content integer

      declaration scope A:
        internal x content Foo
        output y content integer

      scope A:
        definition x equals Foo { -- f: 1 }
        definition y equals x.f
    }

    /// Catala: `y = 1`.
    #[test]
    fn catala() {
        assert_eq!(a(&AIn { }).unwrap().y, 1.into());
        let _ = Bar { f: 0.into() };
    }
}

/// tests/struct/good/simple.catala_en
mod struct_simple {
    use super::*;
    rustala! {
      declaration structure S:
        data x content integer
        data y content integer

      declaration scope A:
        context output s content S
        context output z content integer

      scope A:
        definition s equals S {
          -- x : 1
          -- y : 2
        }
        definition z equals s.x + s.y
    }

    /// Catala: `s = S { -- x: 1 -- y: 2 }`, `z = 3`.
    #[test]
    fn catala() {
        let out = a(&AIn { s: None, z: None }).unwrap();
        assert_eq!((out.s.x, out.s.y, out.z), (1.into(), 2.into(), 3.into()));
    }

    /// derived: a caller's `s` is used to compute `z`.
    #[test]
    fn derived() {
        let s = S { x: 10.into(), y: 20.into() };
        assert_eq!(a(&AIn { s: Some(s), z: None }).unwrap().z, 30.into());
    }
}

/// tests/trace/good/let_in.catala_en
mod trace_let_in {
    use super::*;
    rustala! {
      declaration scope T:
        output r content integer

      scope T:
        definition r equals
          let x equals 3 in
          let (y, z, a, b) equals (1, 2, 3, 4) in
          x + y + z + a + b
    }

    /// derived: Catala's test only prints the trace; 3 + 1 + 2 + 3 + 4.
    #[test]
    fn derived() {
        assert_eq!(t(&TIn {}).unwrap().r, 13.into());
    }
}

/// tests/tuples/good/letin.catala_en
mod tuples_letin {
    use super::*;
    rustala! {
      declaration foo content integer
        equals
        let a equals (1, 2) in 0
    }

    /// derived: Catala's test only typechecks it.
    #[test]
    fn derived() {
        assert_eq!(foo(), Ok(0.into()));
    }
}

/// tests/backends/python_enum.catala_en
mod backends_python_enum {
    use super::*;
    rustala! {
      declaration enumeration E:
        -- AAAAAAA
        -- BBBBBBB
        -- CCCCCCC
        -- DDDDDDD
        -- EEEEEEE
        -- FFFFFFF
        -- GGGGGGG
        -- HHHHHHH
        -- IIIIIII
        -- JJJJJJJ
        -- KKKKKKK
        -- LLLLLLL
        -- MMMMMMM
        -- NNNNNNN
        -- OOOOOOO
        -- PPPPPPP
        -- QQQQQQQ
        -- RRRRRRR
        -- SSSSSSS
        -- TTTTTTT
        -- UUUUUUU
        -- VVVVVVV
        -- WWWWWWW
        -- XXXXXXX
        -- YYYYYYY
        -- ZZZZZZZ
        -- AAAAAAAA
        -- BBBBBBBB
        -- CCCCCCCC
        -- DDDDDDDD
        -- EEEEEEEE
        -- FFFFFFFF
        -- GGGGGGGG
        -- HHHHHHHH
        -- IIIIIIII
        -- JJJJJJJJ
        -- KKKKKKKK
        -- LLLLLLLL
        -- MMMMMMMM
        -- NNNNNNNN
        -- OOOOOOOO
        -- PPPPPPPP
        -- QQQQQQQQ
        -- RRRRRRRR
        -- SSSSSSSS
        -- TTTTTTTT
        -- UUUUUUUU
        -- VVVVVVVV
        -- WWWWWWWW
        -- XXXXXXXX
        -- YYYYYYYY
        -- ZZZZZZZZ

      declaration f content E depends on x content integer equals
        if x = 1 then AAAAAAAA
        else if x = 2 then BBBBBBB
        else if x = 3 then CCCCCCC
        else if x = 4 then DDDDDDD
        else if x = 5 then EEEEEEE
        else if x = 6 then FFFFFFF
        else if x = 7 then GGGGGGG
        else if x = 8 then HHHHHHH
        else if x = 9 then IIIIIII
        else if x = 10 then JJJJJJJ
        else if x = 11 then KKKKKKK
        else if x = 12 then LLLLLLL
        else if x = 13 then MMMMMMM
        else if x = 14 then NNNNNNN
        else if x = 15 then OOOOOOO
        else if x = 16 then PPPPPPP
        else if x = 17 then QQQQQQQ
        else if x = 18 then RRRRRRR
        else if x = 19 then SSSSSSS
        else if x = 20 then TTTTTTT
        else if x = 21 then UUUUUUU
        else if x = 22 then VVVVVVV
        else if x = 23 then WWWWWWW
        else if x = 24 then XXXXXXX
        else if x = 25 then YYYYYYY
        else if x = 26 then ZZZZZZZ
        else if x = 27 then AAAAAAAA
        else if x = 28 then BBBBBBBB
        else if x = 29 then CCCCCCCC
        else if x = 30 then DDDDDDDD
        else if x = 31 then EEEEEEEE
        else if x = 32 then FFFFFFFF
        else if x = 33 then GGGGGGGG
        else if x = 34 then HHHHHHHH
        else if x = 35 then IIIIIIII
        else if x = 36 then JJJJJJJJ
        else if x = 37 then KKKKKKKK
        else if x = 38 then LLLLLLLL
        else if x = 39 then MMMMMMMM
        else if x = 40 then NNNNNNNN
        else if x = 41 then OOOOOOOO
        else if x = 42 then PPPPPPPP
        else if x = 43 then QQQQQQQQ
        else if x = 44 then RRRRRRRR
        else if x = 45 then SSSSSSSS
        else if x = 46 then TTTTTTTT
        else if x = 47 then UUUUUUUU
        else if x = 48 then VVVVVVVV
        else if x = 49 then WWWWWWWW
        else if x = 50 then XXXXXXXX
        else if x = 51 then YYYYYYYY
        else if x = 52 then ZZZZZZZZ
        else impossible

      declaration scope S:
        output o condition

      scope S:
        definition o equals UUUUUUU = XXXXXXXX
        assertion not o
    }

    /// derived: Catala's test only prints the Python backend's output. The
    /// assertion holds, and `f` maps 1..52 onto the cases in an odd order
    /// (1 is `AAAAAAAA`, 2 is `BBBBBBB`).
    #[test]
    fn derived() {
        assert!(!s(&SIn {}).unwrap().o);
        assert_eq!(f(1.into()), Ok(E::AAAAAAAA));
        assert_eq!(f(2.into()), Ok(E::BBBBBBB));
        assert_eq!(f(52.into()), Ok(E::ZZZZZZZZ));
        assert!(matches!(f(0.into()), Err(Error::Impossible { .. })));
    }
}

/// tests/backends/python_name_clash.catala_en
mod backends_python_name_clash {
    use super::*;
    rustala! {
      declaration scope SomeNâme:
        input i content integer
        output o content integer

      scope SomeNâme:
        definition o equals i + 1

      declaration scope B:
        output some_nâme scope SomeNâme

      scope B:
        definition some_nâme.i equals 1
    }

    /// derived: Catala's test only prints the Python backend's output.
    #[test]
    fn derived() {
        assert_eq!(b(&BIn {}).unwrap().some_nâme.o, 2.into());
    }
}

/// tests/monomorphisation/good/context_var.catala_en
mod monomorphisation_context_var {
    use super::*;
    rustala! {
      declaration scope TestXor:
        context output t content boolean

      scope TestXor:
        definition t equals true

      declaration scope TestXor2:
        t scope TestXor
        output o content boolean

      scope TestXor2:
        definition o equals t.t
    }

    /// derived: Catala's test only prints the monomorphised program.
    #[test]
    fn derived() {
        assert!(test_xor2(&TestXor2In {}).unwrap().o);
        assert!(!test_xor(&TestXorIn { t: Some(false) }).unwrap().t);
    }
}

/// tests/default/bad/empty.catala_en: Catala runs it and fails because `y`
/// has no definition.
mod default_bad_empty {
    use super::*;
    rustala! {
      declaration scope A:
        output x content integer
        output y content boolean

      scope A:
        definition x equals 1
    }

    /// Catala: "no applicable rule to define this variable in this
    /// situation", for `y`.
    #[test]
    fn catala() {
        assert_eq!(a(&AIn {}).map(|_| ()), Err(Error::NoDefinitionApplies { variable: "y" }));
    }
}

/// tests/scope/bad/nothing.catala_en: Catala accepts it with a warning, and
/// computing the scope fails because `bar` has no definition.
mod scope_bad_nothing {
    use super::*;
    rustala! {
      declaration scope Foo2:
        output bar content integer
    }

    /// derived: Catala's test only typechecks it (with a warning) and
    /// prints a program that fails with NoValue.
    #[test]
    fn derived() {
        assert_eq!(foo2(&Foo2In {}).map(|_| ()), Err(Error::NoDefinitionApplies { variable: "bar" }));
    }
}

/// tests/introspection/bad/functions.catala_en, scopes S3a and S3b: `=` and
/// `>=` on an enumeration with a function in one case. Scopes S1 and S2,
/// which compare functions directly, are in
/// `compile_fail/catala_introspection_functions.rs`.
mod introspection_bad_functions {
    use super::*;
    rustala! {
      declaration foo content money depends on
          x content money
        equals
        x

      declaration structure St:
        data f content money depends on x content money

      declaration enumeration E:
        -- A
        -- F content St

      declaration scope S3a:
        output o content boolean

      declaration scope S3b:
        output o content boolean

      scope S3a:
        definition o equals A = A

      scope S3b:
        definition o equals F content St { -- f: foo } >= F content St { -- f: foo }
    }

    /// Catala: S3a gives `o = true`; S3b fails with "attempting to compare
    /// values with uncomparable types".
    #[test]
    fn catala() {
        assert!(s3a(&S3aIn {}).unwrap().o);
        assert!(matches!(s3b(&S3bIn {}), Err(Error::UncomparableValues { .. })));
    }

    /// derived: different cases compare without reaching the function.
    #[test]
    fn derived() {
        let st = St { f: rustala::Func::new(|x: Money| Ok(x)) };
        let site = rustala::runtime::ops::Site::new(rustala::runtime::Rounding::Abort, "f", 1);
        assert_eq!(rustala::runtime::ops::Equal::equal(&E::A, &E::F(st.clone()), site), Ok(false));
        assert!(rustala::runtime::ops::Equal::equal(&E::F(st.clone()), &E::F(st), site).is_err());
    }
}
