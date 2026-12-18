// Ported from Catala tests/scope/bad/cyclic_scopes.catala_en (Apache-2.0).
// Catala: Cyclic dependency detected between the following scopes: B → A → B
rustala::rustala! {
  declaration scope A:
    b scope B
    context output x content integer

  declaration scope B:
    a scope A
    context output y content integer

  scope A:
    definition x equals b.y

  scope B:
    definition y equals a.x
}
fn main() {}
