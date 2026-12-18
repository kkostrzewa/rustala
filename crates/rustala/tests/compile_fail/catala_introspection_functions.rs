// Ported from Catala tests/introspection/bad/functions.catala_en (Apache-2.0).
// Catala: During evaluation: attempting to compare values with uncomparable types
// (for S1 and S2). Comparing functions directly always fails, so Rustala
// rejects it at compile time. Scopes S3a and S3b, which compare enumerations
// holding a function, are run in tests/catala_basics.rs.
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
}
fn main() {}
