// Ported from Catala tests/scope/bad/scope_call_duplicate.catala_en (Apache-2.0).
// Catala: Duplicate definition of scope input variable 'bar'.
rustala::rustala! {
  declaration scope Toto:
    context bar content integer
    input baz content decimal
    output foo content integer

  scope Toto:
    definition bar equals 1
    definition foo equals 1212 + bar

  declaration scope Titi:
    output fizz content Toto
  scope Titi:
    definition fizz equals output of Toto with {--bar: 1 --baz: 2.1 -- bar: 3}
}
fn main() {}
