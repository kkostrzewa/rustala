// Ported from Catala tests/exception/bad/ambiguous_unlabeled_exception.catala_en (Apache-2.0).
// Catala: This exception can refer to several definitions.
rustala::rustala! {
  declaration scope A:
    context x content integer
  scope A:
    definition x equals 0
    definition x equals 1
    exception
    definition x equals 2
}
fn main() {}
