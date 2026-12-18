rustala::rustala! {
  declaration scope S:
    internal a content integer
    output b content integer
  scope S:
    definition a equals b + 1
    definition b equals a + 1
}
fn main() {}
