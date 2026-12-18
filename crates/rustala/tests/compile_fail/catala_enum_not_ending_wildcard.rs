// Ported from Catala tests/enum/bad/not_ending_wildcard.catala_en (Apache-2.0).
// Catala: Wildcard must be the last match case.
rustala::rustala! {
  declaration enumeration E:
    -- Case1
    -- Case2

  declaration scope First_case:
    context x content E
    context y content integer

  scope First_case:
    definition x equals Case1
    definition y equals match x with pattern
      -- anything : 31
      -- Case2 : 42
      -- Case1 : 42
}
fn main() {}
