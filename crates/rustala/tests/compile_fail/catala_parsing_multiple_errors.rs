// Ported from Catala tests/parsing/bad/multiple_errors.catala_en (Apache-2.0).
// Catala: Syntax error at "definitoin": » expected the next item in the scope (rule, definition or assertion), or the start of a new top-level declaration. Those are vali
rustala::rustala! {
  declaration scope A:
    output i content decimal

  declaration scope B:
    internal x content integer
    output i content money

  scope A:
    definitoin i equals 3.0

  scope B:
    definition x equals 4
    definition i equal money of (decimal of x)
}
fn main() {}
