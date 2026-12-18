// Ported from Catala tests/scope/bad/scope_call_missing.catala_en (Apache-2.0).
// Catala: Definition of input variable 'baz' missing in this scope call
rustala::rustala! {
  declaration scope Toto:
    internal bar content integer
    input output baz content decimal
    output foo content integer

  scope Toto:
    definition bar equals 1
    definition foo equals 1212 + bar

  declaration scope Titi:
    output fizz content Toto
  scope Titi:
    definition fizz equals output of Toto with {--bar: 1 }
}
fn main() {}
