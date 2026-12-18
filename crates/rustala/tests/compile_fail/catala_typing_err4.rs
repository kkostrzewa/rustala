// Ported from Catala tests/typing/bad/err4.catala_en (Apache-2.0).
// Catala: Incompatible types: got Enum, expected Structure This expression has type Enum:
rustala::rustala! {
  declaration enumeration Enum:
    -- Int content integer
    -- Dec content decimal
    -- Dat content date

  declaration structure Structure:
    data i content integer
    data e content Enum

  declaration scope S:
    input x content integer
    input output y content Enum
    output z content list of Structure
    output a content decimal

  scope S:
    definition z equals [ Int content x ]
    definition a equals number of (z ++ z) / 2
}
fn main() {}
