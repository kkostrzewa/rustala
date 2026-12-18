// Ported from Catala tests/name_resolution/bad/toplevel_defs.catala_en (Apache-2.0).
// Catala: Scope calls are not allowed outside of a scope.
rustala::rustala! {
  /// ## Scope calls are not allowed outside of scopes
  declaration scope S1:
    output a content decimal

  scope S1:
     definition a equals 44.2

  declaration glob5 content decimal
    equals (output of S1).a
}
fn main() {}
