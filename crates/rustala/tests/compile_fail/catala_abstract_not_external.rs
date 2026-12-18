// Ported from Catala tests/typing/bad/abstract_not_external.catala_en (Apache-2.0).
// Catala: External types can only be declared in modules marked as "external" (> Module <Name> external).
mod abstract_not_external {
    rustala::rustala! {
      > Module Abstract_not_external

      metadata {
        declaration type Abstract: external
        declaration scope S:
          context output foo content list of Abstract
      }
    }
}
fn main() {}
