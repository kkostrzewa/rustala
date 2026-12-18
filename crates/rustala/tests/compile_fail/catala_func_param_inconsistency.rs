// Ported from Catala tests/func/bad/param_inconsistency.catala_en (Apache-2.0).
// Catala: Function argument name mismatch between declaration ('x') and definition ('y').
rustala::rustala! {
  declaration scope S:
    input cond content boolean
    internal f1 content decimal depends on x content integer
    output out content decimal

  scope S:
    definition f1 of x under condition cond
      consequence equals decimal of (x * 2)
    definition f1 of y under condition not cond
      consequence equals y / 2
    definition out equals f1 of 10
}
fn main() {}
