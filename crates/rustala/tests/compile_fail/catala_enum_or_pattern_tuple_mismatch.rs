// Ported from Catala tests/enum/bad/or_pattern_tuple_mismatch.catala_en (Apache-2.0).
// Catala: The variable x has type money in pattern D but type integer in pattern C.
rustala::rustala! {
  declaration enumeration E:
    -- C content (integer, money)
    -- D content (money, integer)

  declaration scope S:
    context e content E
    output o content integer

  scope S:
    definition e equals C content (1, $2)
    definition o equals match e with pattern
      -- C content (x, y) or D content (x, y): x
}
fn main() {}
