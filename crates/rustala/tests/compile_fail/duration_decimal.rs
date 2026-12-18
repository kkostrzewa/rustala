// Catala: "Impossible to specify decimal amounts of days, months or years."
rustala::rustala! {
  declaration scope A:
    output d content duration

  scope A:
    definition d equals 1.5 day
}
fn main() {}
