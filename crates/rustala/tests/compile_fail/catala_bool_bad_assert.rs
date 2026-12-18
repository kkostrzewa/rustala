// Ported from Catala tests/bool/bad/bad_assert.catala_en (Apache-2.0).
// Catala: Incompatible types: got integer, expected bool
rustala::rustala! {
  declaration scope Foo:
    output x content integer

  scope Foo:
    definition x equals 0
    assertion x
}
fn main() {}
