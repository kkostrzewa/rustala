// Ported from Catala tests/parsing/bad/unrecoverable_error.catala_en (Apache-2.0).
// Catala: Syntax error at "x": unexpected token. Those are valid at this point: "all".
rustala::rustala! {
  declaration scope A:
    output i content integer

  scope A:
    definition i equals
      // a token "all" is intentionally missing
      combine x among [ 1 ; 2 ; 3 ] in acc initially 0 with
        x + acc

  declaration scope B:
    output i content integer

  some invalid catala code
}
fn main() {}
