// Top-level definitions cannot use each other in a cycle.
rustala::rustala! {
  declaration a content integer equals b + 1
  declaration b content integer equals c + 1
  declaration c content integer equals a + 1
}
fn main() {}
