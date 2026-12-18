// Catala: x is a local variable, it has no states.
rustala::rustala! {
  declaration scope A:
    output y content integer

  scope A:
    definition y equals let x equals 1 in x state bar
}
fn main() {}
