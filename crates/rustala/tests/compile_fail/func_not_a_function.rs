rustala::rustala! {
  declaration scope S:
    internal x content integer
    output y content integer
  scope S:
    definition x equals 1
    definition y equals x of 2
}
fn main() {}
