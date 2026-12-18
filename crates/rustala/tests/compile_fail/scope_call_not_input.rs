// Not from Catala's tests: `output of` cannot set a variable that is not an
// input or context variable of the scope it calls.
rustala::rustala! {
  declaration scope Toto:
    internal bar content integer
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
