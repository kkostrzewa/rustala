// A constructor declared with content must be given it. Catala rejects this
// when type checking.
rustala::rustala! {
  declaration enumeration E:
    -- Case1 content integer
    -- Case2

  declaration scope A:
    output e content E

  scope A:
    definition e equals Case1
}
fn main() {}
