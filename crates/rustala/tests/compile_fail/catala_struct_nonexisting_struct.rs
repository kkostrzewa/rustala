// Ported from Catala tests/struct/bad/nonexisting_struct.catala_en (Apache-2.0).
// Catala: No struct named Fo found
rustala::rustala! {
  declaration structure Foo:
    data f content integer

  declaration scope A:
    context x content Foo
    context y content integer

  scope A:
    definition x equals Foo { -- f: 1 }
    definition y equals x.Fo.f
}
fn main() {}
