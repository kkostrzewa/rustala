// Ported from Catala tests/io/bad/forgot_input.catala_en (Apache-2.0).
// Catala: This subscope variable is a mandatory input but no definition was provided.
rustala::rustala! {
  declaration scope A:
    output a content integer
    input x content integer

  declaration scope B:
    a scope A

  scope A:
    definition a equals x + 1

  scope B:
    assertion a.a = 1
}
fn main() {}
