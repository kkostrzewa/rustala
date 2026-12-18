// Ported from Catala tests/func/bad/recursive.catala_en (Apache-2.0).
// Catala: The variable f is used in one of its definitions (Catala doesn't support recursion).
rustala::rustala! {
  /// ## Article
  declaration scope RecursiveFunc:
    context f content integer depends on x content integer

  scope RecursiveFunc:
    definition f of x equals f of x + 1
}
fn main() {}
