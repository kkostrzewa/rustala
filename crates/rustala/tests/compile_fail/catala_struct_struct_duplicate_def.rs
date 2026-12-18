// Ported from Catala tests/struct/bad/struct_duplicate_def.catala_en (Apache-2.0).
// Catala: Duplicate field fld1 in enumeration Str
// Rustala: rejected by rustc (the field is declared twice).
rustala::rustala! {
  declaration structure Str:
    data fld1 content integer
    data fld2 content money
    data fld1 content date
}
fn main() {}
