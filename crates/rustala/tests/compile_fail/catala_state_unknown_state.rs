// Ported from Catala tests/variable_state/bad/unknown_state.catala_en (Apache-2.0).
// Catala: This identifier is not a state declared for variable foo.
rustala::rustala! {
  declaration scope A:
    output foo content integer
      state bar
      state baz

  scope A:
    definition foo state bar equals 1

    definition foo state basz equals foo + 1
}
fn main() {}
