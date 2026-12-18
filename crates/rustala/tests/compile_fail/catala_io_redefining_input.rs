// Ported from Catala tests/io/bad/redefining_input.catala_en (Apache-2.0).
// Catala: There cannot be a definition for a scope variable tagged as input. Incriminated variable:
rustala::rustala! {
  declaration scope A:
    input output a content integer

  scope A:
    definition a equals 0
}
fn main() {}
