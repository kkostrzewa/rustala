// Ported from Catala tests/scope/bad/cycle_in_scope.catala_en (Apache-2.0).
// Catala: Cyclic dependency detected between the following variables of scope A: z → x → y → z z is used here in the definition of x:
rustala::rustala! {
  declaration scope A:
    output x content integer
    output y content integer
    output z content integer

  scope A:
    definition y under condition x < 0 consequence equals - x
    definition y under condition x >= 0 consequence equals x
    definition z under condition y >= 1 consequence equals 10 / y
    definition z under condition y < 1 consequence equals y
    definition x equals z
}
fn main() {}
