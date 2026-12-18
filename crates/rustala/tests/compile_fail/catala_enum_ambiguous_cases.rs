// Ported from Catala tests/enum/bad/ambiguous_cases.catala_en (Apache-2.0).
// Catala: This constructor name is ambiguous, it can belong to E or F. Disambiguate it by prefixing it with the enum name.
rustala::rustala! {
  declaration enumeration E:
    -- Case1

  declaration enumeration F:
    -- Case1

  declaration scope A:
    context e content E

  scope A:
    definition e equals Case1
}
fn main() {}
