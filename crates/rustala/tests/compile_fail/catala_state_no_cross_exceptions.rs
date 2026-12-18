// Ported from Catala tests/variable_state/bad/no_cross_exceptions.catala_en (Apache-2.0).
// Catala: Unknown label for the scope variable foo@baz: "thing".
rustala::rustala! {
  declaration scope A:
    output foo content integer
      state bar
      state baz

  scope A:
    label thing definition foo state bar equals 2

    definition foo state baz equals foo + 1

    exception thing definition foo state baz under condition true consequence equals 3
}
fn main() {}
