// Ported from Catala tests/enum/bad/or_pattern_different_vars.catala_en (Apache-2.0).
// Catala: The variable y is bound in pattern B but not in pattern A.
rustala::rustala! {
  declaration enumeration E:
    -- A content integer
    -- B content integer

  declaration scope S:
    context e content E
    output o content integer

  scope S:
    definition e equals A content 1
    definition o equals match e with pattern
      -- A content x or B content y: x
}
fn main() {}
