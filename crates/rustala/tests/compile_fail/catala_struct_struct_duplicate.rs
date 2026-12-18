// Ported from Catala tests/struct/bad/struct_duplicate.catala_en (Apache-2.0).
// Catala: Duplicate redefinition of field fld1.
rustala::rustala! {
  declaration structure Str:
    data fld1 content integer
    data fld2 content money
    data fld3 content date

  declaration scope S:
    internal s0 content Str
    output s1 content Str

  scope S:
    definition s0 equals
      Str {
        -- fld1: 0
        -- fld2: $1
        -- fld3: |2003-01-01|
      }
    definition s1 equals s0 but replace { -- fld1: 0 -- fld1: 2 }
}
fn main() {}
