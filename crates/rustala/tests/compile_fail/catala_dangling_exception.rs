// Ported from Catala tests/exception/bad/dangling_exception.catala_en (Apache-2.0).
// Catala: Unknown label for the scope variable x: "base_y".
rustala::rustala! {
  declaration scope A:
    context x content integer
    context y content integer
  scope A:
    label base_y
    definition y equals 0
    exception base_y
    definition x equals 1
}
fn main() {}
