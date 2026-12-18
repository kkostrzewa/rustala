// Ported from Catala tests/typing/bad/mult_errs1.catala_en (Apache-2.0).
// Catala: Incompatible types: got decimal, expected integer This expression has type decimal:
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
      Structure { -- i: 3.4 -- e: Int content x };
      Structure { -- i: 4.1 -- e: y };
      Structure { -- i: 5 -- e: Dat content |1970-01-01| }
    ]
    definition a equals number of (z ++ z) / 2
}
fn main() {}
