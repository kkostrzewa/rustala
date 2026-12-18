// Ported from Catala tests/arithmetic/bad/logical_prio.catala_en (Apache-2.0).
// Catala: Please add parentheses to explicit which of these operators should be applied first.
rustala::rustala! {
  declaration scope S1:
    output o content boolean

  scope S1:
    definition o equals true and (false and true and true) or false
}
fn main() {}
