// Ported from Catala tests/scope/bad/nothing.catala_en (Apache-2.0).
// Catala warns: In scope "Foo2", the variable "bar" is declared but never defined. Computing the scope fails.
rustala::rustala! {
  declaration scope Foo2:
    output bar content integer
}
fn main() {}
