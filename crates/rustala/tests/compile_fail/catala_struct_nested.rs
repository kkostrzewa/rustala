// Ported from Catala tests/struct/bad/nested.catala_en (Apache-2.0).
// Catala: The type E is defined using itself, which is not supported (Catala
// does not allow recursive types).
// Rustala: rejected by rustc (a recursive type has infinite size).
rustala::rustala! {
  declaration enumeration E:
    -- Empty
    -- Rec content E

  declaration scope A:
    output y content E

  scope A:
    definition y equals E.Empty
}
fn main() {}
