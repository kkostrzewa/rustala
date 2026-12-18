// Ported from Catala tests/parsing/bad/single_error.catala_en (Apache-2.0).
// Catala: Syntax error at "contents": unexpected token. Those are valid at this
// point: "content", "condition", "scope".
rustala::rustala! {
  declaration scope A:
    output i contents decimal

  scope A:
    definition i equals 1 / 0
}
fn main() {}
