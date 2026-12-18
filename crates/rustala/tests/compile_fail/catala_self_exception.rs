// Ported from Catala tests/exception/bad/self_exception.catala_en (Apache-2.0).
// Catala: Cannot define rule as an exception to itself.
rustala::rustala! {
  declaration scope A:
    output y content integer
  scope A:
    label base_y
    exception base_y
    definition y equals 0
}
fn main() {}
