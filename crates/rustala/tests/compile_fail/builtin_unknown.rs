// `Date.day_of_week` needs the `Date.Day_of_week` enumeration, which
// rustala does not have yet.
rustala::rustala! {
  declaration scope A:
    output d content integer

  scope A:
    definition d equals Date.day_of_week of |2024-01-01|
}
fn main() {}
