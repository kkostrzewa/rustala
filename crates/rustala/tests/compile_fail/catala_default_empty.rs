// Ported from Catala tests/default/bad/empty.catala_en (Apache-2.0).
// Catala: During evaluation: no applicable rule to define this variable in this
// situation.
rustala::rustala! {
  declaration scope A:
    output x content integer
    output y content boolean

  scope A:
    definition x equals 1
}
fn main() {}
