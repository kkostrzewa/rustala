// Ported from Catala tests/typing/bad/impossible.catala_en (Apache-2.0).
// Catala: This function has type <any type> → <any type> which requires that
// <any type (2)> = <any type>, while they are both specified as "anything".
// Catala: This function has type <t1> → <t1> which requires that <t2> = <t1>.
rustala::rustala! {
  declaration bar content anything depends on x content anything equals x

  declaration foo content anything of type t1 depends on x content anything of type t2 equals x
}
fn main() {}
