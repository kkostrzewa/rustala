// Ported from Catala tests/enum/bad/wrong_cons.catala_en (Apache-2.0).
// Catala: The name of this constructor has not been defined before (it's probably a
// typographical error). Maybe you wanted to write: "Case1"?
rustala::rustala! {
  declaration enumeration E:
    -- Case1

  declaration scope A:
    context e content E

  scope A:
    definition e equals Case2
}
fn main() {}
