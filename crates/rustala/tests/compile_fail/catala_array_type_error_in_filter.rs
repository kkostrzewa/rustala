// Ported from Catala tests/array/bad/type_error_in_filter.catala_en (Apache-2.0).
// Catala: Incompatible types: got St, expected list of <any type>
rustala::rustala! {
  declaration structure St:
    data x content integer

  declaration scope S:
    input ll content list of St
    output out content list of St

  scope S:
    definition out equals
      combine all in_n among ll in acc initially []
      with acc ++ list of x among in_n such that x.x > 2

  declaration scope Test:
    output s scope S

  declaration st content St
    depends on x content integer
    equals St { -- x: x }

  scope Test:
    definition s.ll equals [
      [st of 1; st of 2; st of 3];
      [st of 2; st of 3; st of 4];
      [st of 3; st of 4; st of 5]
    ]
}
fn main() {}
