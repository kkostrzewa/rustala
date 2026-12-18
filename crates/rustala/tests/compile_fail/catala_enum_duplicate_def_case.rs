// Ported from Catala tests/enum/bad/duplicate_def_case.catala_en (Apache-2.0).
// Catala: Duplicate constructor Case1 in enumeration E (and 3 more errors, which Rustala
// reports one at a time).
rustala::rustala! {
  declaration enumeration E:
    -- Case1 content integer
    -- Case2 content boolean
    -- Case1

  declaration enumeration E2:
    -- X1
    -- X2
    -- X2

  declaration enumeration E3:
    -- X1
    -- X2 content integer
    -- X2 content integer
    -- X2 content integer
}
fn main() {}
