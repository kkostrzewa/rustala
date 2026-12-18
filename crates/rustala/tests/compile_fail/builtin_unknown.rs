// Catala's standard library has no `Date.week_number`.
rustala::rustala! {
  declaration scope A:
    output d content integer

  scope A:
    definition d equals Date.week_number of |2024-01-01|
}
fn main() {}
