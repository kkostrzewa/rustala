// Ported from Catala tests/enum/bad/too_many_cases.catala_en (Apache-2.0).
// Catala: This case matches a constructor of enumeration E but previous cases were
// matching constructors of enumeration F. (Catala's message swaps the two
// names; Rustala names F for Case4 and E for the cases before it.)
rustala::rustala! {
  declaration enumeration E:
    -- Case1 content integer
    -- Case2 content boolean
    -- Case3

  declaration enumeration F:
    -- Case4

  declaration scope A:
    context e content E
    context out content boolean

  scope A:
    definition out equals match e with pattern
      -- Case1 content i : i = 0
      -- Case2 content b : b
      -- Case3 : false
      -- Case4 : true
}
fn main() {}
