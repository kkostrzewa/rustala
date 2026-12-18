// A constructor declared without content cannot be given any. Catala rejects
// this when type checking.
rustala::rustala! {
  declaration enumeration E:
    -- Case1 content integer
    -- Case2

  declaration scope A:
    output e content E

  scope A:
    definition e equals Case2 content 3
}
fn main() {}
