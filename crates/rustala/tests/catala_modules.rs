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

/// A constructor qualified by its module only, `Mod_def.Yes`, as
/// tests/modules/good/text_dict_use.catala_en writes it: Catala resolves the
/// case among the module's own enumerations.
mod module_qualified_constructor {
    use rustala::rustala;
    rustala! {
      > Using Mod_def

      declaration scope T:
        output e content Mod_def
        output yes content boolean

      scope T:
        definition e equals Mod_def.Yes
        definition yes equals
          match e with pattern
          -- Mod_def.Yes: true
          -- anything: false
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
fn module_qualified_constructor() {
    // derived: `e` is `Yes`.
    let out = module_qualified_constructor::t(&module_qualified_constructor::TIn {}).unwrap();
    assert!(out.yes);
    assert_eq!(out.e, mod_def::Mod_def::Yes);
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

/// tests/name_resolution/good/ambiguous_constr.catala_en: `A` is a case of
/// `Mod_Enum` and of `Mod_sub_enum`, but only `Mod_enum` is used directly,
/// so it is not ambiguous: Catala looks a constructor up in the modules a
/// program names in `> Using`, not in the modules these use.
mod ambiguous_constr {
    use rustala::rustala;
    rustala! {
      > Using Mod_enum

      metadata {
        #[test]
        declaration scope S:
          output r content integer

        scope S:
          definition r equals
            match A with pattern
            -- A : 3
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
fn ambiguous_constr() {
    // derived: the match has one case. Catala's file only typechecks it.
    assert_eq!(ambiguous_constr::s(&ambiguous_constr::SIn {}).unwrap().r, 3.into());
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

/// tests/modules/good/bool.catala_en
mod bool {
    use rustala::rustala;
    rustala! {
      > Module Bool

      metadata {
        declaration scope A:
          input x content integer
          input add_meaning_of_life content boolean
          output out content integer
      }

      scope A:
        definition out equals x
        definition out under condition add_meaning_of_life consequence equals x + 42
    }
}

/// tests/modules/good/test_case_bool.catala_en: the conflict is in the used
/// module's definitions.
mod test_case_bool {
    use rustala::rustala;
    rustala! {
      > Using Bool

      declaration scope A_test:
        output aout scope Bool.A

      scope A_test:
        definition aout.x equals 22
        definition aout.add_meaning_of_life equals true
    }
}

#[test]
fn test_case_bool() {
    // Catala: conflict between multiple valid consequences (bool.catala_en lines 12 and 13)
    match test_case_bool::a_test(&test_case_bool::A_testIn {}) {
        Err(rustala::Error::Conflict { applicable, .. }) => assert_eq!(applicable.len(), 2),
        other => panic!("expected a conflict, got {other:?}"),
    }
}

/// tests/modules/good/spaced dir/spaced_mod.catala_en
mod spaced_mod {
    use rustala::rustala;
    rustala! {
      > Module Spaced_mod

      metadata {
        declaration answer content integer
          equals 42
      }
    }
}

/// tests/modules/good/spaced dir/spaced_use.catala_en
mod spaced_use {
    use rustala::rustala;
    rustala! {
      > Using Spaced_mod

      declaration scope T:
        output o content integer

      scope T:
        definition o equals Spaced_mod.answer
    }
}

#[test]
fn spaced_use() {
    // Catala: o = 42
    assert_eq!(spaced_use::t(&spaced_use::TIn {}).unwrap().o, 42.into());
}

/// tests/modules/good/prorata_external.catala_en: an external module. Its
/// functions are written in Rust here, ported from Catala's
/// tests/modules/good/ocaml/prorata_external.ml.
mod prorata_external {
    use rustala::runtime::ops::{add, div, mul, sub, Site};
    use rustala::runtime::Rounding;
    use rustala::{rustala, Error, Money};

    rustala! {
      > Module Prorata_external external

      metadata {
        // Trivial algorithm that cumulates all rounding errors to the last element
        declaration prorata content list of money
          depends on amount content money,
                     weights content list of money
        // Another algorithm that distributes errors along the way
        declaration prorata2 content list of money
          depends on amount content money,
                     weights content list of money
      }
    }

    fn site() -> Site {
        Site::new(Rounding::Abort, file!(), line!())
    }

    fn total(weights: &[Money]) -> Result<Money, Error> {
        weights.iter().try_fold(Money::from_cents(0), |acc, w| add(&acc, w, site()))
    }

    pub fn prorata(amount: Money, weights: Vec<Money>) -> Result<Vec<Money>, Error> {
        let w_total = total(&weights)?;
        let mut rem = amount.clone();
        let mut out = Vec::new();
        for w in &weights {
            let r = mul(&amount, &div(w, &w_total, site())?, site())?;
            rem = sub(&rem, &r, site())?;
            out.push(r);
        }
        if let Some(last) = out.last_mut() {
            *last = add(last, &rem, site())?;
        }
        Ok(out)
    }

    pub fn prorata2(amount: Money, weights: Vec<Money>) -> Result<Vec<Money>, Error> {
        let (mut rem_amount, mut rem_weights) = (amount, total(&weights)?);
        let mut out = Vec::new();
        for w in &weights {
            let r = mul(&rem_amount, &div(w, &rem_weights, site())?, site())?;
            rem_amount = sub(&rem_amount, &r, site())?;
            rem_weights = sub(&rem_weights, w, site())?;
            out.push(r);
        }
        Ok(out)
    }
}

/// tests/modules/good/prorata_syntax.catala_en
mod prorata_syntax {
    use rustala::rustala;
    rustala! {
      > Using Prorata_external as Ext

      declaration structure HouseholdMember:
        data birthdate content date
        data revenue content money

      declaration structure HouseholdMemberTaxed:
        data member content HouseholdMember
        data tax content money

      declaration individual_tax_amount content list of HouseholdMemberTaxed
        depends on members content list of HouseholdMember,
                   tax_to_distribute content money
        equals
        let revenues equals map each member among members to member.revenue  in
        let distributed_tax equals Ext.prorata of tax_to_distribute, revenues in
        map each (member, tax_amount) among (members, distributed_tax) to
        HouseholdMemberTaxed {
          -- member: member
          -- tax: tax_amount
        }

      declaration scope S:
        output result content list of HouseholdMemberTaxed

      scope S:
        definition result equals
        individual_tax_amount of
          [ HouseholdMember { -- birthdate: |2000-01-01| -- revenue: $10000 };
            HouseholdMember { -- birthdate: |2000-01-02| -- revenue: $1000 };
            HouseholdMember { -- birthdate: |2000-01-02| -- revenue: $100 } ],
          $300
    }
}

#[test]
fn prorata_syntax() {
    // Catala: taxes $270.27, $27.03, $2.70
    let out = prorata_syntax::s(&prorata_syntax::SIn {}).unwrap();
    let taxes: Vec<Money> = out.result.iter().map(|m| m.tax.clone()).collect();
    assert_eq!(taxes, vec![Money::from_cents(27_027), Money::from_cents(2_703), Money::from_cents(270)]);
}

#[test]
fn prorata2() {
    // derived: errors spread along the way; the parts still sum to the amount.
    let weights = vec![Money::from_cents(1_000_000), Money::from_cents(100_000), Money::from_cents(10_000)];
    let parts = prorata_external::prorata2(Money::from_cents(30_000), weights).unwrap();
    let sum: i64 = parts.iter().map(|m| i64::try_from(m.cents().clone()).unwrap()).sum();
    assert_eq!(sum, 30_000);
}

/// tests/modules/good/external_use.catala_en
mod external_use {
    use rustala::rustala;
    rustala! {
      > Using Prorata_external as Ext

      declaration scope S:
        internal weights content list of money
        output result1 content list of money
        output result2 content list of money

      scope S:
        definition weights equals [$4;$1;$1;$4;$1;$1]
        definition result1 equals Ext.prorata of $10, weights
        assertion sum money of result1 = $10
        definition result2 equals Ext.prorata2 of $10, weights
        assertion sum money of result2 = $10
    }
}

#[test]
fn external_use() {
    let cents = |v: &[i64]| v.iter().map(|c| Money::from_cents(*c)).collect::<Vec<_>>();
    let out = external_use::s(&external_use::SIn {}).unwrap();
    // Catala: result1 = [$3.33; $0.83; $0.83; $3.33; $0.83; $0.85]
    assert_eq!(out.result1, cents(&[333, 83, 83, 333, 83, 85]));
    // Catala: result2 = [$3.33; $0.83; $0.83; $3.34; $0.84; $0.83]
    assert_eq!(out.result2, cents(&[333, 83, 83, 334, 84, 83]));
}

/// tests/modules/good/dictionnary_ext.catala_en: an external module with an
/// abstract type, written in Rust here after Catala's
/// tests/modules/good/ocaml/dictionnary_ext.ml.
mod dictionnary_ext {
    use rustala::runtime::ops::{Compare, Equal, Site};
    use rustala::{rustala, Error, Integer, Money};
    use std::collections::BTreeMap;

    rustala! {
      > Module Dictionnary_ext external

      metadata {
        declaration type Dictionnary: external
        declaration empty content Dictionnary
        declaration store content Dictionnary
          depends on dict content Dictionnary,
                     key content integer,
                     value content money
        declaration find content optional of money
          depends on dict content Dictionnary,
                     key content integer
      }
    }

    #[derive(Clone, Debug, PartialEq, Default)]
    pub struct Dictionnary(BTreeMap<Integer, Money>);

    impl Equal for Dictionnary {
        fn equal(&self, other: &Self, _: Site) -> Result<bool, Error> {
            Ok(self == other)
        }
    }

    impl Compare for Dictionnary {
        fn compare(&self, other: &Self, _: Site) -> Result<std::cmp::Ordering, Error> {
            Ok(self.0.iter().cmp(other.0.iter()))
        }
    }

    pub fn empty() -> Result<Dictionnary, Error> {
        Ok(Dictionnary::default())
    }

    pub fn store(dict: Dictionnary, key: Integer, value: Money) -> Result<Dictionnary, Error> {
        let mut dict = dict;
        dict.0.insert(key, value);
        Ok(dict)
    }

    pub fn find(dict: Dictionnary, key: Integer) -> Result<Option<Money>, Error> {
        Ok(dict.0.get(&key).cloned())
    }
}

/// tests/modules/good/dictionnary_use.catala_en
mod dictionnary_use {
    use rustala::rustala;
    rustala! {
      > Using Dictionnary_ext as Dict

      declaration scope S:
        internal dict content Dict.Dictionnary
        output o content (optional of money, optional of money, optional of money)

      declaration dict_of_list content Dict.Dictionnary
        depends on bindings content list of (integer, money)
        equals
        combine all (k, v) among bindings in dict initially Dict.empty
          with Dict.store of dict, k, v

      scope S:
        definition dict equals dict_of_list of [
          (1, $10);
          (2, $12);
          (3, $14);
          (4, $22);
          (5, $11);
          (6, $7);
          (12, $1)
        ]
        definition o equals ((Dict.find of dict, 3), (Dict.find of dict, 7), (Dict.find of dict, 1))
    }
}

#[test]
fn dictionnary_use() {
    // derived (Catala records no output): keys 3 and 1 are stored, 7 is not.
    let out = dictionnary_use::s(&dictionnary_use::SIn {}).unwrap();
    assert_eq!(out.o, (Some(Money::from_cents(1_400)), None, Some(Money::from_cents(1_000))));
}

/// tests/typing/good/abstract.catala_en
mod abstract_use {
    use rustala::rustala;
    rustala! {
      > Using Dictionnary_ext

      metadata {
        declaration scope S:
          context output foo content list of Dictionnary_ext.Dictionnary
          output bar content integer
      }

      scope S:
        definition foo equals []
        definition bar equals 1
    }
}

#[test]
fn abstract_use() {
    // Catala: foo = [], bar = 1
    let out = abstract_use::s(&abstract_use::SIn { foo: None }).unwrap();
    assert!(out.foo.is_empty());
    assert_eq!(out.bar, 1.into());
}

/// A program's own enumeration hides a used module's for a shared
/// constructor name, as Catala's `get_possible_c_uids` does (the case of
/// `SituationObligationScolaire` in catala-examples).
mod own_constructor_first {
    use rustala::rustala;
    rustala! {
      > Using Mod_sub_enum

      declaration enumeration Local:
        -- A
        -- B

      declaration scope S:
        output own content Local
        output theirs content Mod_sub_enum
        output is_a content boolean

      scope S:
        definition own equals A
        definition theirs equals Mod_sub_enum.Mod_sub_enum.A
        definition is_a equals match own with pattern
          -- A: true
          -- B: false
    }
}

#[test]
fn own_constructor_first() {
    let out = own_constructor_first::s(&own_constructor_first::SIn {}).unwrap();
    assert_eq!(out.own, own_constructor_first::Local::A);
    assert_eq!(out.theirs, mod_sub_enum::Mod_sub_enum::A);
    assert!(out.is_a);
}

/// A module's own `Period` hides the standard library's in its interface,
/// as it does in the module itself (the case of `Us_tax_code` in
/// catala-examples, whose `Period` structure is used by `list of Period`).
mod own_period {
    use rustala::rustala;
    rustala! {
      > Module Own_period

      metadata {
        declaration structure Period:
          data start content date
          data stop content date

        declaration scope Lengths:
          input periods content list of Period
          output total content duration
          output latest content Period

        declaration length content duration
          depends on p content Period
          equals p.stop - p.start
      }

      scope Lengths:
        definition total equals
          sum duration of (map each p among periods to (p.stop - p.start))
        definition latest equals
          content of p among periods such that p.start is maximum
          or if list empty then Period { -- start: |2000-01-01| -- stop: |2000-01-01| }
    }
}

mod own_period_use {
    use rustala::rustala;
    rustala! {
      > Using Own_period as P

      declaration scope S:
        l scope P.Lengths
        output total content duration
        output latest content P.Period
        output latest_length content duration
        output std content Period

      scope S:
        definition l.periods equals [
          P.Period { -- start: |2024-01-01| -- stop: |2024-01-11| };
          P.Period { -- start: |2024-02-01| -- stop: |2024-02-03| }
        ]
        definition total equals l.total
        definition latest equals l.latest
        definition latest_length equals P.length of l.latest
        // Written alone in this block, `Period` is the standard library's.
        definition std equals Period { -- begin: |2024-01-01| -- end: |2024-12-31| }
    }
}

#[test]
fn own_period() {
    // derived: 10 days + 2 days; the latest period starts on 2024-02-01.
    let out = own_period_use::s(&own_period_use::SIn {}).unwrap();
    assert_eq!(out.total, rustala::Duration::new(0, 0, 12));
    assert_eq!(out.latest.start, rustala::Date::new(2024, 2, 1).unwrap());
    assert_eq!(out.latest_length, rustala::Duration::new(0, 0, 2));
    assert_eq!(out.std.end, rustala::Date::new(2024, 12, 31).unwrap());
}
