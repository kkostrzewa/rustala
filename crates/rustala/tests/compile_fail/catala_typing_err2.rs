// Ported from Catala tests/typing/bad/err2.catala_en (Apache-2.0).
// Catala: Incompatible types: got decimal, expected list of <any type> This expression has type decimal:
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
    definition z equals [
      Structure { -- i: 3 -- e: Int content x };
      Structure { -- i: 4 -- e: y };
      Structure { -- i: 5 -- e: Dat content |1970-01-01| }
    ]
    definition a equals number of (z ++ 1.1) / 2
}
fn main() {}
