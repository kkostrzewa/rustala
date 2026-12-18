// Catala: "There is an error in this date: the month number is bigger than 12."
rustala::rustala! {
  declaration scope A:
    output d content date

  scope A:
    definition d equals |2023-13-01|
}
fn main() {}
