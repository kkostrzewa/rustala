// Ported from Catala tests/typing/bad/err6.catala_en (Apache-2.0).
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

  declaration scope S2:
    sub scope S
    internal r content boolean
    output a content Enum

  scope S:
    definition z equals [
      Structure { -- i: 3 -- e: Int content x };
      Structure { -- i: 4 -- e: y };
      Structure { -- i: 5 -- e: Dat content |1970-01-01| }
    ]
    definition a equals decimal of (number of (z ++ z)) / 2.0

  scope S2:
    definition sub.x equals 44.0
    definition sub.y equals Int content 44
    rule r under condition exists x among sub.z such that x.e with pattern Int
      consequence fulfilled
    definition a equals if r then Int content (number of sub.z) else Dec content 0.0
}
fn main() {}
