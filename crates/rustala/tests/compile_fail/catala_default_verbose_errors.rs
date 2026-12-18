// Ported from Catala tests/default/bad/verbose_errors.catala_en (Apache-2.0).
// Catala: Field "field20" does not belong to structure "S".
// Rustala: rejected by rustc (no such field).
rustala::rustala! {
  declaration structure S:
    data field0 content integer
    data field1 content integer
    data field2 content integer
    data field3 content integer
    data field4 content integer
    data field5 content integer
    data field6 content integer
    data field7 content integer
    data field8 content integer
    data field9 content integer
    data field10 content integer
    data field11 content integer
    data field12 content integer
    data field13 content integer
    data field14 content integer
    data field15 content integer
    data field16 content integer
    data field17 content integer
    data field18 content integer
    data field19 content integer

  declaration scope A:
    input wrong_definition content S
    output o content integer

  scope A:
   definition o equals wrong_definition.field20
}
fn main() {}
