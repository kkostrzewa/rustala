// Ported from Catala tests/exception/bad/missing_unlabeled_definition.catala_en (Apache-2.0).
// Catala: This exception does not have a corresponding definition.
rustala::rustala! {
  declaration scope A:
    context x content integer
  scope A:
    exception
    definition x equals 1
}
fn main() {}
