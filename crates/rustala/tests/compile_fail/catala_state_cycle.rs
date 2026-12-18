// Ported from Catala tests/variable_state/bad/state_cycle.catala_en (Apache-2.0).
// Catala: Cyclic dependency detected between the following variables of scope A:
// foofoo@bar → foofoo@baz → foo@bar → foo@baz → foofoo@bar
rustala::rustala! {
  declaration scope A:
    output foo content integer
      state bar
      state baz
    output foofoo content integer
      state bar
      state baz

  scope A:
    definition foo state bar equals foofoo

    definition foo state baz equals foo + 1

    definition foofoo state bar equals foo

    definition foofoo state baz equals foofoo + 1
}
fn main() {}
