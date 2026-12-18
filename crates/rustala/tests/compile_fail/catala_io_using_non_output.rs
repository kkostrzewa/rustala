// Ported from Catala tests/io/bad/using_non_output.catala_en (Apache-2.0).
// Its `assertion a.a = 0` becomes a definition of an output, since Rustala
// does not support `assertion` yet.
// Catala: Variable a is not a declared output of scope A.
rustala::rustala! {
  declaration scope A:
    internal a content integer

  declaration scope B:
    a scope A
    output assertion_holds content boolean

  scope A:
    definition a equals 0

  scope B:
    definition assertion_holds equals a.a = 0
}
fn main() {}
