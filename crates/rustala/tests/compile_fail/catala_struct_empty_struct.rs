// Ported from Catala tests/struct/bad/empty_struct.catala_en (Apache-2.0).
// Catala: No fields defined for structure Foo. Please define at least one.
rustala::rustala! {
  declaration structure Foo:

  declaration scope Bar:
    internal foo content Foo
}
fn main() {}
