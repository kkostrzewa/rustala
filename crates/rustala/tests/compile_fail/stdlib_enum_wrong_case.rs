// `Monday` is a case of `Date.Day_of_week`, not of `Date.Month`.
rustala::rustala! {
  declaration scope A:
    output m content Date.Month

  scope A:
    definition m equals Date.Month.Monday
}
fn main() {}
