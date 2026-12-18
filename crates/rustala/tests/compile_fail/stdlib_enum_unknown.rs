// Catala's `Date` module has no `Season` enumeration.
rustala::rustala! {
  declaration scope A:
    output s content Date.Season

  scope A:
    definition s equals Date.Season.Winter
}
fn main() {}
