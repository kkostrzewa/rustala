// Ported from Catala tests/enum/bad/empty.catala_en (Apache-2.0).
// Catala: No cases defined for enumeration Foo. Please define at least one.
rustala::rustala! {
  declaration enumeration Foo:

  declaration scope Bar:
    internal foo content Foo
}
fn main() {}
