// Catala: Reference to unknown variable state.
rustala::rustala! {
  declaration scope A:
    internal foo content integer
      state bar
      state baz
    output x content integer

  scope A:
    definition foo state bar equals 1
    definition foo state baz equals foo + 1
    definition x equals foo state basz
}
fn main() {}
