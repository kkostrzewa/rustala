// Ported from Catala tests/introspection/bad/functions.catala_en (Apache-2.0).
// Catala: During evaluation: attempting to compare values with uncomparable types
// (for S1, S2 and S3b). Catala's scope S3a, `A = A` on an enumeration with a
// function in another case, runs and gives true; Rustala rejects it (the
// enumeration has no `=`), so it is left out here.
rustala::rustala! {
  declaration scope S1:
    internal f content integer depends on x content money
    output o content boolean

  scope S1:
    definition f of x equals integer of x
    definition o equals f = f

  declaration foo content money depends on
      x content money
    equals
    x

  declaration scope S2:
    output o content boolean

  scope S2:
    definition o equals foo < foo

  declaration structure St:
    data f content money depends on x content money

  declaration enumeration E:
    -- A
    -- F content St

  declaration scope S3b:
    output o content boolean

  scope S3b:
    definition o equals F content St { -- f: foo } >= F content St { -- f: foo }
}
fn main() {}
