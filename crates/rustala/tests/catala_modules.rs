//! Catala's own tests of modules, ported to Rustala.
//!
//! Source: https://github.com/CatalaLang/catala (Apache-2.0), commit
//! a7142e887b2e3d72ea75768249263248944abc54, folder `tests/modules/good`.
//! Each Catala file becomes a Rust module here; a file with `> Module Name`
//! must be in the Rust module `name` (lower case), a sibling of the modules
//! that use it.
//!
//! Assertions marked "Catala:" check the result recorded in that file's
//! `catala test-scope` output. Those marked "derived:" are worked out by
//! hand from Catala's rules.
//!
//! Not ported: the external modules (`tests/modules/good/{ocaml,c,python,java}`,
//! `prorata_external`, `dictionnary_ext`, `text*`, `bool`, `external_use`),
//! which need code written in another language, and Catala's tests of
//! `--include` paths and file names (`spaced dir`, `ç` in names).

#![allow(non_snake_case, non_camel_case_types, dead_code)]

use rustala::{Decimal, Money};

/// tests/modules/good/mod_def.catala_en. Its ```catala-metadata block is
/// `metadata { ... }`: what other modules can use.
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

        declaration structure Str1:
          data fld1 content Mod_def
          data fld2 content integer

        declaration scope S:
          output sr content money
          output e1 content Mod_def

        declaration half content decimal
          depends on x content integer
          equals x / Date.get_year of |0002-01-01|

        declaration maybe content Mod_def
          depends on x content Mod_def
      }

      scope S:
        definition sr equals $1,000
        definition e1 equals Maybe

      declaration maybe content Mod_def
        depends on x content Mod_def
        equals Maybe
    }
}

/// tests/modules/good/mod_use.catala_en
mod mod_use {
    use rustala::rustala;
    rustala! {
      > Using Mod_def

      declaration scope T2:
        t1 scope Mod_def.S
        output o1 content Mod_def.Mod_def
        output o2 content Mod_def
        output o3 content money
        output o4 content decimal
        output o5 content Mod_def.Mod_def

      scope T2:
        definition o1 equals No
        definition o2 equals t1.e1
        definition o3 equals t1.sr
        definition o4 equals Mod_def.half of 10
        definition o5 equals Something content 10
        assertion (Mod_def.Str1 { -- fld1: No -- fld2: 1 }).fld1 = No
        assertion o1 = Mod_def.Mod_def.No
        assertion o2 = Maybe
        assertion o3 = $1000
        assertion o4 = 5.0
    }
}

#[test]
fn mod_use() {
    use mod_def::Mod_def;
    // Catala: o1 = No, o2 = Maybe, o3 = $1,000.00, o4 = 5.0, o5 = Something 10
    let out = mod_use::t2(&mod_use::T2In {}).unwrap();
    assert_eq!(out.o1, Mod_def::No);
    assert_eq!(out.o2, Mod_def::Maybe);
    assert_eq!(out.o3, Money::from_cents(100_000));
    assert_eq!(out.o4, "5.0".parse::<Decimal>().unwrap());
    assert_eq!(out.o5, Mod_def::Something(10.into()));
}

/// tests/modules/good/mod_middle.catala_en
mod mod_middle {
    use rustala::rustala;
    rustala! {
      > Module Mod_middle

      > Using Mod_def

      metadata {
        declaration scope S:
          input x content integer
          output o1 content Mod_def.S
          output o2 content money
          context output o3 content money
      }

      scope S:
        definition o1 equals output of Mod_def.S
        definition o2 equals o1.Mod_def.S.sr * 2.0 + o1.sr / 2.0
        definition o3 equals $44 * (decimal of x)
    }
}

/// tests/modules/good/mod_use2.catala_en: a module used under an alias,
/// and a module it uses named through it.
mod mod_use2 {
    use rustala::rustala;
    rustala! {
      > Using Mod_middle as M

      declaration scope T:
        t1 scope M.S
        output o1 content M.Mod_def.S
        output o2 content money
        output o3 content money

      scope T:
        definition t1.x equals 3
        definition o1 equals t1.o1
        definition o2 equals t1.o2
        definition o3 equals t1.o3
    }
}

#[test]
fn mod_use2() {
    // Catala: o1 = { sr = $1,000.00; e1 = Maybe }, o2 = $2,500.00, o3 = $132.00
    let out = mod_use2::t(&mod_use2::TIn {}).unwrap();
    assert_eq!(out.o1.sr, Money::from_cents(100_000));
    assert_eq!(out.o1.e1, mod_def::Mod_def::Maybe);
    assert_eq!(out.o2, Money::from_cents(250_000));
    assert_eq!(out.o3, Money::from_cents(13_200));
}

/// tests/modules/good/mod_def_context.catala_en
mod mod_def_context {
    use rustala::rustala;
    rustala! {
      > Module Mod_def_context

      metadata {
        declaration scope S:
          context output ci content integer
          context output cm content money
          context output cfun1 content decimal depends on x content integer
          input output cfun2 content decimal depends on x content integer
      }

      scope S:
        definition ci equals 0
        definition cm equals $0
        definition cfun1 of x equals x / 2

      metadata {
        declaration third content decimal
          depends on x content integer
          equals x / 3

        declaration quarter content decimal
          depends on x content integer
          equals x / 4
      }

      declaration scope Stest:
        output o1 content S
        output o2 content S
        output x11 content decimal
        output x12 content decimal
        output x21 content decimal
        output x22 content decimal

      scope Stest:
        definition o1 equals
            output of S with { -- cfun2: quarter }
        definition o2 equals
            output of S with {
              -- ci: 1
              -- cm: $1
              -- cfun1: third
              -- cfun2: quarter
            }
        definition x11 equals o1.cfun1 of 24
        definition x12 equals o1.cfun2 of 24
        definition x21 equals o2.cfun1 of 24
        definition x22 equals o2.cfun2 of 24
    }
}

/// tests/modules/good/mod_use_context.catala_en
mod mod_use_context {
    use rustala::rustala;
    rustala! {
      > Using Mod_def_context

      declaration third content decimal
        depends on x content integer
        equals x / 3

      declaration quarter content decimal
        depends on x content integer
        equals x / 4

      declaration scope TestCall:
        output o_default content Mod_def_context.S
        output o_override content Mod_def_context.S
        output x11 content decimal
        output x12 content decimal
        output x21 content decimal
        output x22 content decimal

      scope TestCall:
        definition o_default equals
            output of Mod_def_context.S with {
              -- cfun2: Mod_def_context.quarter
            }
        definition o_override equals
            output of Mod_def_context.S with {
              -- ci: 1
              -- cm: $1
              -- cfun1: third
              -- cfun2: quarter
            }
        definition x11 equals o_default.cfun1 of 24
        definition x12 equals o_default.cfun2 of 24
        definition x21 equals o_override.cfun1 of 24
        definition x22 equals o_override.cfun2 of 24

      declaration scope TestSubDefault:
        sub scope Mod_def_context.S
        output ci content integer
        output cm content money
        output x11 content decimal
        output x12 content decimal

      scope TestSubDefault:
        definition sub.cfun2 of x equals quarter of x
        definition ci equals sub.ci
        definition cm equals sub.cm
        definition x11 equals sub.cfun1 of 24
        definition x12 equals sub.cfun2 of 24

      declaration scope TestSubOverride:
        sub scope Mod_def_context.S
        output ci content integer
        output cm content money
        output x21 content decimal
        output x22 content decimal

      scope TestSubOverride:
        definition sub.ci equals 1
        definition sub.cm equals $1
        definition sub.cfun1 of x equals third of x
        definition sub.cfun2 of x equals Mod_def_context.quarter of x
        definition ci equals sub.ci
        definition cm equals sub.cm
        definition x21 equals sub.cfun1 of 24
        definition x22 equals sub.cfun2 of 24
    }
}

fn dec(s: &str) -> Decimal {
    s.parse().unwrap()
}

#[test]
fn mod_def_context() {
    // Catala: x11 = 12.0, x12 = 6.0, x21 = 8.0, x22 = 6.0
    let out = mod_def_context::stest(&mod_def_context::StestIn {}).unwrap();
    assert_eq!((out.x11, out.x12, out.x21, out.x22), (dec("12"), dec("6"), dec("8"), dec("6")));
    assert_eq!((out.o1.ci, out.o2.ci), (0.into(), 1.into()));
}

#[test]
fn mod_use_context() {
    // Catala: x11 = 12.0, x12 = 6.0, x21 = 8.0, x22 = 6.0
    let out = mod_use_context::test_call(&mod_use_context::TestCallIn {}).unwrap();
    assert_eq!((out.x11, out.x12, out.x21, out.x22), (dec("12"), dec("6"), dec("8"), dec("6")));
    assert_eq!((out.o_override.cm, out.o_default.cm), (Money::from_cents(100), Money::from_cents(0)));
}

#[test]
fn mod_use_context_subscopes() {
    // Catala: ci = 0, cm = $0.00, x11 = 12.0, x12 = 6.0
    let out = mod_use_context::test_sub_default(&mod_use_context::TestSubDefaultIn {}).unwrap();
    assert_eq!((out.ci, out.cm, out.x11, out.x12), (0.into(), Money::from_cents(0), dec("12"), dec("6")));
    // Catala: ci = 1, cm = $1.00, x21 = 8.0, x22 = 6.0
    let out = mod_use_context::test_sub_override(&mod_use_context::TestSubOverrideIn {}).unwrap();
    assert_eq!((out.ci, out.cm, out.x21, out.x22), (1.into(), Money::from_cents(100), dec("8"), dec("6")));
}

/// tests/modules/good/mod_use3.catala_en: two `> Using`, one of them also
/// used by the other.
mod mod_use3 {
    use rustala::rustala;
    rustala! {
      > Using Mod_def
      > Using Mod_middle

      declaration scope T:
        t1 scope Mod_middle.S
        output o1 content Mod_def.S
        output o2 content money
        output o3 content money

      scope T:
        definition t1.x equals 3
        definition o1 equals t1.o1
        definition o2 equals t1.o2
        definition o3 equals t1.o3
    }
}

#[test]
fn mod_use3() {
    // Catala: o1 = { sr = $1,000.00; e1 = Maybe }, o2 = $2,500.00, o3 = $132.00
    let out = mod_use3::t(&mod_use3::TIn {}).unwrap();
    assert_eq!(out.o1.e1, mod_def::Mod_def::Maybe);
    assert_eq!((out.o2, out.o3), (Money::from_cents(250_000), Money::from_cents(13_200)));
}

/// tests/modules/good/mod_def2.catala_en
mod mod_def2 {
    use rustala::rustala;
    rustala! {
      > Module Mod_def2

      metadata {
        declaration scope Si:
          output x content integer
        declaration scope S:
          output x content list of Si
        declaration scope Mod_def2:
          output y content integer
      }

      scope Si:
        definition x equals 1
      scope S:
        definition x equals [ (output of Si)]
      scope Mod_def2:
        definition y equals 2
    }
}

/// tests/modules/good/mod_use4.catala_en
mod mod_use4 {
    use rustala::rustala;
    rustala! {
      > Using Mod_def2

      declaration scope T:
        output r content Mod_def2.S
        output o content Mod_def2

      scope T:
        definition r equals (output of Mod_def2.S)
        definition o equals (output of Mod_def2.Mod_def2)
    }
}

#[test]
fn mod_use4() {
    // Catala: r = S { -- x: [ Si { -- x: 1 } ] }, o = Mod_def2 { -- y: 2 }
    let out = mod_use4::t(&mod_use4::TIn {}).unwrap();
    assert_eq!(out.r.x.len(), 1);
    assert_eq!(out.r.x[0].x, 1.into());
    assert_eq!(out.o.y, 2.into());
}

/// tests/name_resolution/good/mod_sub_enum.catala_en
mod mod_sub_enum {
    use rustala::rustala;
    rustala! {
      > Module Mod_sub_enum

      metadata {
        declaration enumeration Mod_sub_enum:
          -- A
      }
    }
}

/// tests/name_resolution/good/mod_enum.catala_en: a module whose enumeration
/// has the same case as one in a module it uses.
mod mod_enum {
    use rustala::rustala;
    rustala! {
      > Module Mod_enum
      > Using Mod_sub_enum

      metadata {
        declaration enumeration Mod_Enum:
          -- A
      }
    }
}

/// tests/name_resolution/good/let_in2.catala_en
mod let_in2 {
    use rustala::rustala;
    rustala! {
      > Module Let_in2

      declaration scope S:
        context output a content boolean

      scope S:
         definition a equals
          let a equals false in
          let a equals a or true in
          a
    }
}

#[test]
fn let_in2() {
    // Catala: a = true
    assert!(let_in2::s(&let_in2::SIn { a: None }).unwrap().a);
}

#[test]
fn mod_enum() {
    // derived: both enumerations exist, each with its own case `A`.
    let _ = (mod_enum::Mod_Enum::A, mod_sub_enum::Mod_sub_enum::A);
}

/// tests/modules/good/topdef_private_signature.catala_en: a top-level
/// definition declared twice, once with `equals`. Catala warns that the
/// signature outside the metadata is useless; Rustala says nothing.
mod topdef_private_signature {
    use rustala::rustala;
    rustala! {
      > Module Topdef_private_signature

      declaration signature_first content integer

      metadata {
        declaration signature_first content integer equals 1
        declaration definition_first content integer equals 2
      }

      declaration definition_first content integer
    }
}

/// Uses the module above: both definitions are public.
mod topdef_private_signature_use {
    use rustala::rustala;
    rustala! {
      > Using Topdef_private_signature

      declaration scope T:
        output x content integer

      scope T:
        definition x equals Topdef_private_signature.signature_first + Topdef_private_signature.definition_first
    }
}

#[test]
fn topdef_private_signature() {
    // derived: 1 + 2
    assert_eq!(topdef_private_signature_use::t(&topdef_private_signature_use::TIn {}).unwrap().x, 3.into());
}

/// tests/modules/bad/mod_def1.catala_en, used by the programs in
/// `compile_fail/catala_modules_mod_use*.rs`. Only `Public` is exported.
mod mod_def1 {
    use rustala::rustala;
    rustala! {
      > Module Mod_def1

      metadata {
        declaration structure Public:
          data z content integer
      }

      declaration structure Mod_def:
        data foo content Public

      declaration enumeration E:
        -- C content integer

      declaration scope S:
        internal i content Mod_def
        context output x content integer
    }
}

/// A module exporting a signature whose definition stays private.
mod signature_only {
    use rustala::rustala;
    rustala! {
      > Module Signature_only

      metadata {
        declaration rate content decimal
      }

      declaration rate content decimal equals 0.25
    }
}

mod signature_only_use {
    use rustala::rustala;
    rustala! {
      > Using Signature_only

      declaration scope T:
        output x content decimal

      scope T:
        definition x equals Signature_only.rate * 2.0
    }
}

#[test]
fn signature_only() {
    // derived: 0.25 * 2
    assert_eq!(signature_only_use::t(&signature_only_use::TIn {}).unwrap().x, dec("0.5"));
}
