// Catala: "There is an error in this date, it does not correspond to a
// correct calendar day."
rustala::rustala! {
  declaration scope A:
    output d content date

  scope A:
    definition d equals |2023-02-29|
}
fn main() {}
