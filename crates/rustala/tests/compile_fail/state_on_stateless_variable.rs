// Catala: Variable x does not define states.
rustala::rustala! {
  declaration scope A:
    output x content integer
    output y content integer

  scope A:
    definition x equals 1
    definition y equals x state bar
}
fn main() {}
