// Ported from Catala tests/struct/bad/nested2.catala_en (Apache-2.0).
// Catala: Cyclic dependency detected between types. Cycle type S, declared:
rustala::rustala! {
  declaration structure S:
    data x content E
    data y content integer

  declaration enumeration E:
    -- Case1 content boolean
    -- Case2 content S

  declaration scope A:
    context output x content E
}
fn main() {}
