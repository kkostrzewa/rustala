// Catala: Access to intermediate states is only allowed for variables of the current scope.
rustala::rustala! {
  declaration x content integer equals 1
  declaration y content integer equals x state bar
}
fn main() {}
