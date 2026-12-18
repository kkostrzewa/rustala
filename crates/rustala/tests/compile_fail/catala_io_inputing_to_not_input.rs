// Ported from Catala tests/io/bad/inputing_to_not_input.catala_en (Apache-2.0),
// without its `assertion a.a = 0`, which Rustala does not support yet.
// Catala: Invalid assignment to a subscope variable that is not tagged as input or context.
rustala::rustala! {
  declaration scope A:
    output a content integer

  declaration scope B:
    a scope A

  scope A:
    definition a equals 0

  scope B:
    definition a.a equals 0
}
fn main() {}
