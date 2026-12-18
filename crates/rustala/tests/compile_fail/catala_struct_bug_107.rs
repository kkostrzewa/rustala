// Ported from Catala tests/struct/bad/bug_107.catala_en (Apache-2.0).
// Catala: struct name "S" already defined
rustala::rustala! {
  declaration structure S:
    data x content integer
    data y content integer

  declaration structure S:
    data x content integer
    data y content integer

  declaration scope A:
    context a content S

  scope A:
    definition a equals S { --x : 0 -- y : 1 }
}
fn main() {}
