// Ported from Catala tests/enum/bad/ambiguous_wildcard.catala_en (Apache-2.0).
// Catala: Couldn't infer the enumeration name from lonely wildcard (wildcard cannot be used as single match case).
rustala::rustala! {
  declaration enumeration E:
    -- Case1
    -- Case2

  declaration scope A:
    context x content E
    context y content integer

  scope A:
    definition x equals Case1
    definition y equals match x with pattern
      -- anything : 31
}
fn main() {}
