// Ported from Catala tests/variable_state/bad/def_no_state.catala_en (Apache-2.0).
// Catala: This definition does not indicate which state has to be considered for variable foo.
rustala::rustala! {
  declaration scope A:
    output foo content integer
      state bar
      state baz

  scope A:
    definition foo equals 2
}
fn main() {}
