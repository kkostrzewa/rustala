// Ported from Catala tests/enum/bad/arity.catala_en (Apache-2.0).
// Catala: This pattern has 3 arguments, while 2 are expected by constructor Two.
// (The file's first part matches `optional` values, which Rustala does not have.)
rustala::rustala! {
  declaration enumeration Bob:
    -- Zero
    -- One content integer
    -- Two content (money, integer)
    -- Three content (decimal, money, integer)

  declaration scope S:
    internal param content Bob
    output o content integer

  scope S:
    definition param equals Three content (12.12, $12.12, 12)
    definition o equals
      match param with pattern
      -- Zero: 0
      -- One content x: x
      -- Two content (a, x, y): x
      -- Three content (a, b): 0
}
fn main() {}
