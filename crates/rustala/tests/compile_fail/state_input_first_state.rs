// The first state of an input is the input itself, as in Catala.
rustala::rustala! {
  declaration scope A:
    input foo content integer
      state given
      state adjusted

  scope A:
    definition foo state given equals 1
}
fn main() {}
