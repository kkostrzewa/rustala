// Ported from Catala tests/array/bad/fold_error.catala_en (Apache-2.0).
// Catala: Incompatible types: got integer, expected money
rustala::rustala! {
  declaration scope A:
    context list content list of integer
    context list_high_count content integer

  scope A:
    definition list equals [0; 5; 6; 7; 1; 64; 12]
    definition list_high_count equals number of list of m among list such that m >= $7
}
fn main() {}
