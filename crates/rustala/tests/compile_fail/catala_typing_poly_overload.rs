// Ported from Catala tests/typing/bad/poly_overload.catala_en (Apache-2.0).
// Catala: Comparison cannot be resolved at this point: the type of the
// operands is not fully known.
// Catala: In this application of operator +, the type of an operand is unknown.
rustala::rustala! {
  declaration min content anything of type t
    depends on x content anything of type t,
               y content anything of type t
    equals if x <= y then x else y

  declaration foo content integer equals
    3 + impossible
}
fn main() {}
