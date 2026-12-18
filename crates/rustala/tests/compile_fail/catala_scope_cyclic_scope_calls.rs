// Ported from Catala tests/scope/bad/cyclic_scope_calls.catala_en (Apache-2.0).
// Catala: Cyclic dependency detected between the following scopes: S4 → S3 → S2 → S4
// (Catala notes that either of the two cycles may be reported.)
rustala::rustala! {
  declaration scope S1:
    output o content integer

  declaration scope S2:
    output o content integer

  declaration scope S3:
    output o content integer

  declaration scope S4:
    output o content integer

  scope S1:
    definition o equals (output of S2).o

  scope S2:
    definition o equals (output of S1).o + (output of S3).o

  scope S3:
    definition o equals (output of S4).o

  scope S4:
    definition o equals (output of S2).o
}
fn main() {}
