// Ported from Catala tests/struct/bad/wrong_qualified_field.catala_en (Apache-2.0).
// Catala: Field g does not belong to structure Foo (however, structure Bar defines it).
rustala::rustala! {
  declaration structure Foo:
    data f content integer

  declaration structure Bar:
    data f content integer
    data g content integer

  declaration scope A:
    context x content Foo
    context y content integer

  scope A:
    definition x equals Foo { -- f: 1 }
    definition y equals x.Foo.g
}
fn main() {}
