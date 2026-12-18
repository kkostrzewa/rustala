// tests/date/bad/substraction.catala_en: "Incompatible types: got duration,
// expected date".
rustala::rustala! {
  declaration scope A:
    output o content boolean

  scope A:
    definition o equals |2024-01-16| - 0 day <= 0 day
}
fn main() {}
