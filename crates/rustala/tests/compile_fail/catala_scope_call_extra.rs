// Ported from Catala tests/scope/bad/scope_call_extra.catala_en (Apache-2.0).
// Catala: Scope Toto has no input variable biz.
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
    definition fizz equals output of Toto with {--biz: 1}
}
fn main() {}
