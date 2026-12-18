// Ported from Catala tests/enum/bad/duplicate_case.catala_en (Apache-2.0).
// Catala: The constructor Case3 has been matched twice.
rustala::rustala! {
  declaration enumeration E:
    -- Case1 content integer
    -- Case2 content boolean
    -- Case3

  declaration scope A:
    context e content E
    context out content boolean

  scope A:
    definition out equals match e with pattern
      -- Case1 content i : i = 0
      -- Case2 content b : b
      -- Case3 : false
      -- Case3 : true
}
fn main() {}
