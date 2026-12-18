// Catala: It is impossible to sum values of type boolean together.
rustala::rustala! {
  declaration scope A:
    output x content boolean

  scope A:
    definition x equals sum boolean of [true; false]
}
fn main() {}
