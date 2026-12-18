// Matching a variable of one enumeration against another's constructors.
// Catala: Incompatible types (as in tests/enum/bad/quick_pattern_2.catala_en,
// with `match` instead of `with pattern`).
rustala::rustala! {
  declaration enumeration E:
    -- Case1
  declaration enumeration F:
    -- Case2

  declaration scope A:
    input e content E
    output y content integer

  scope A:
    definition y equals match e with pattern
      -- Case2 : 0
}
fn main() {}
