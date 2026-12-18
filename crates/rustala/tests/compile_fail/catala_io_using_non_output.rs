// Ported from Catala tests/io/bad/using_non_output.catala_en (Apache-2.0).
// Catala: Variable a is not a declared output of scope A.
rustala::rustala! {
  declaration scope A:
    internal a content integer

  declaration scope B:
    a scope A

  scope A:
    definition a equals 0

  scope B:
    assertion a.a = 0
}
fn main() {}
