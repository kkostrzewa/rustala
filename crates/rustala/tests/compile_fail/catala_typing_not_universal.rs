// Ported from Catala tests/typing/bad/not_universal.catala_en (Apache-2.0).
// Catala: This function has type <t> → <t> which requires that <t1> = <t>.
// Catala: Incompatible types: got <t>, expected list of <t>. A type cannot
// contain itself.
rustala::rustala! {
  declaration identity content anything of type t
    depends on x content anything of type t1
    equals x

  declaration scope S2:
    output a content date

  scope S2:
    definition a equals identity of 12

  declaration rectype content list of anything of type t
    depends on x content anything of type t
    equals x
}
fn main() {}
