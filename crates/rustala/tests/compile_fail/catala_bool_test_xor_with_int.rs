// Ported from Catala tests/bool/bad/test_xor_with_int.catala_en (Apache-2.0).
// Catala: Incompatible types: got integer, expected bool
rustala::rustala! {
  declaration scope TestXorWithInt:
    context test_var content integer

  scope TestXorWithInt:
    definition test_var equals 10 xor 20
}
fn main() {}
