// tests/date/bad/rounding_option_conflict.catala_en: "You cannot set
// multiple date rounding modes."
rustala::rustala! {
  declaration scope CheckAgeIsLessThan:
    input bday content date
    input today content date
    input age content duration
    output r content boolean

  scope CheckAgeIsLessThan:
    date round down
    definition r equals bday + age <= today
    date round up
}
fn main() {}
