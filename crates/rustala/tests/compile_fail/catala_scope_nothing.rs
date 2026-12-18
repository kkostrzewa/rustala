// Ported from Catala tests/scope/bad/nothing.catala_en (Apache-2.0).
// Catala accepts it with a warning ("the variable \"bar\" is declared but never defined"),
// but computing the scope always fails with NoValue, so Rustala rejects it.
rustala::rustala! {
  declaration scope Foo2:
    output bar content integer
}
fn main() {}
