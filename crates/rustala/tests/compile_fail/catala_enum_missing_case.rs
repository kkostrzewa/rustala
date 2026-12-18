// Ported from Catala tests/enum/bad/missing_case.catala_en (Apache-2.0).
// Catala: The constructor Case3 of enum E is missing from this pattern matching
rustala::rustala! {
  declaration enumeration E:
    -- Case1 content integer
    -- Case2 content boolean
    -- Case3

  declaration scope A:
    input e content E
    output out content boolean

  scope A:
    definition out equals match e with pattern
      -- Case1 content i : i = 0
      -- Case2 content b : b
}
fn main() {}
