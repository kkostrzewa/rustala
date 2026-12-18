// Ported from Catala tests/money/bad/no_mingle.catala_en (Apache-2.0).
// Catala: I don't know how to apply operator * on types money and money
rustala::rustala! {
  declaration scope A:
    context x content money
    context y content money
    context z content money

  scope A:
    definition x equals $123.54
    definition y equals $8548,650.96
    definition z equals (x * y)
}
fn main() {}
