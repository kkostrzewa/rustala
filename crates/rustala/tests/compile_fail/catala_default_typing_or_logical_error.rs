// Ported from Catala tests/default/bad/typing_or_logical_error.catala_en (Apache-2.0).
// Catala: Syntax error at "=": » expected 'under condition' followed by a condition, 'equals' followed by the definition body, or the rest of the variable qualified name. Those are valid at this point: ".", "under condition", "equals", "state", "of".
rustala::rustala! {
  declaration scope A:
    output wrong_definition content integer

  scope A:
   definition wrong_definition = 1
}
fn main() {}
