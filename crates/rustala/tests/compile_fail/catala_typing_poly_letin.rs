// Ported from Catala tests/typing/good/poly_letin.catala_en (Apache-2.0),
// which Catala rejects despite its folder.
// Catala: Incompatible types: got integer, expected money
rustala::rustala! {
  declaration identity content anything of type a
    depends on x content anything of type a
    equals x

  declaration foo content money
    equals
    let y equals identity of 12 in
    y
}
fn main() {}
