// Ported from Catala tests/exception/bad/one_ambiguous_exception.catala_en (Apache-2.0).
// Catala: This exception can refer to several definitions (for y only).
rustala::rustala! {
  declaration scope A:
    context x content integer
    context y content integer
  scope A:
    definition x equals 0
    exception
    definition x equals 1
    definition y equals 2
    definition y equals 4
    exception
    definition y equals 3
}
fn main() {}
