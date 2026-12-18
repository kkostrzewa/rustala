// Ported from Catala tests/enum/bad/or_pattern_duplicate_var.catala_en (Apache-2.0).
// Catala: The variable x is bound several times in this pattern.
rustala::rustala! {
  declaration enumeration E:
    -- C content (integer, integer)
    -- D content (integer, integer)

  declaration scope S:
    context e content E
    output o content integer

  scope S:
    definition e equals C content (1, 2)
    definition o equals match e with pattern
      -- C content (x, x) or D content (x, x): x
}
fn main() {}
