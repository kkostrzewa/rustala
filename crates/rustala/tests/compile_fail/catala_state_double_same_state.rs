// Ported from Catala tests/variable_state/bad/double_same_state.catala_en (Apache-2.0).
// Catala: There are two states with the same name for the same variable: this is ambiguous.
rustala::rustala! {
  declaration scope A:
    output foo content integer
      state bar
      state bar

  scope A:
    definition foo state bar equals 2
}
fn main() {}
