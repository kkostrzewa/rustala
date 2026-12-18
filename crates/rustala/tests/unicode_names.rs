//! Catala's tests of names in other scripts. Rust lints identifiers that
//! look like Latin ones crate-wide, so they live in their own test crate.
#![allow(uncommon_codepoints, confusable_idents, mixed_script_confusables)]

use rustala::*;

/// tests/name_resolution/good/greek.catala_en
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

    #[test]
    fn catala() {
        let out = s(&SIn {}).unwrap();
        assert_eq!(out.αβɣ, Αβɣ { α: ΑΒΓ::Α, β: ΑΒΓ::Β, ɣ: ΑΒΓ::Γ, δ: ΑΒΓ::Δ });
    }
}

/// tests/name_resolution/good/cyrillic.catala_en
mod name_resolution_cyrillic {
    use super::*;
    rustala! {
      declaration scope IncomeTax2:
        context суммаНалоговыхБаз content money
        output суммаНалоговыхБаг content money // does not mean anything, but could trigger a conflict

      scope IncomeTax2:
        definition суммаНалоговыхБаз equals $10
        definition суммаНалоговыхБаг equals суммаНалоговыхБаз
    }

    #[test]
    fn catala() {
        let out = income_tax2(&IncomeTax2In { суммаНалоговыхБаз: None }).unwrap();
        assert_eq!(out.суммаНалоговыхБаг, Money::from_units(10));
    }
}
