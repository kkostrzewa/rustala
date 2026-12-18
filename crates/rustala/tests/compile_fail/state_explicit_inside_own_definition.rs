// Catala: Referring to a previous state of the variable being defined is not supported at the moment.
rustala::rustala! {
  declaration scope A:
    output foo content integer
      state s1
      state s2
      state s3

  scope A:
    definition foo state s1 equals 1
    definition foo state s2 equals foo + 1
    definition foo state s3 equals foo state s1
}
fn main() {}
