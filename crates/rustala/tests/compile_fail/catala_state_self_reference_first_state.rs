// Ported from Catala tests/variable_state/bad/self_reference_first_state.catala_en (Apache-2.0).
// Catala: The definition of the initial state of this variable refers to itself.
rustala::rustala! {
  declaration scope A:
    output foo content integer
      state bar
      state baz

  scope A:
    definition foo state bar equals foo + 1

    definition foo state baz equals foo + 1
}
fn main() {}
