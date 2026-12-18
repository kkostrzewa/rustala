// Catala: Variable x does not define states.
rustala::rustala! {
  declaration scope A:
    output x content integer

  scope A:
    definition x state bar equals 1
}
fn main() {}
