// Ported from Catala tests/exception/bad/exceptions_cycle.catala_en (Apache-2.0).
// Catala: Exception cycle detected when defining x.
rustala::rustala! {
  declaration scope A:
    output x content integer
  scope A:
    label base_x
    exception exception_exception_x
    definition x equals 0
    label exception_x
    exception base_x
    definition x equals 1
    label exception_exception_x
    exception exception_x
    definition x equals 2
}
fn main() {}
