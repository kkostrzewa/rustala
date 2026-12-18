rustala::rustala! {
  declaration scope S:
    internal f content integer depends on a content integer, b content integer
    output y content integer
  scope S:
    definition f of a, b equals a + b
    definition y equals f of 2
}
fn main() {}
