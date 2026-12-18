// A top-level definition cannot read a scope's variables.
rustala::rustala! {
  declaration scope S:
    output x content integer

  scope S:
    definition x equals 1

  declaration y content integer equals x + 1
}
fn main() {}
