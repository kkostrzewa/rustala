// Ported from Catala tests/scope/bad/sub_vars_in_sub_var.catala_en (Apache-2.0).
// Catala: The subscope a is used in the definition of its own input a.y
// (Catala doesn't support recursion).
rustala::rustala! {
  declaration scope A:
    context output x content boolean
    context output y content integer

  declaration scope B:
    a scope A

  scope B:
    definition a.x equals true
    definition a.y equals if a.x then 0 else 1
}
fn main() {}
