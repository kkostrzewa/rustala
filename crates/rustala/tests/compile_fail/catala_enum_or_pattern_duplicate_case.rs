// Ported from Catala tests/enum/bad/or_pattern_duplicate_case.catala_en (Apache-2.0).
// Catala: The constructor A has been matched twice.
rustala::rustala! {
  declaration enumeration E:
    -- A
    -- B
    -- F

  declaration scope S:
    context e content E
    output o content integer

  scope S:
    definition e equals A
    definition o equals match e with pattern
      -- A or B or A: 1
      -- F: 2
}
fn main() {}
