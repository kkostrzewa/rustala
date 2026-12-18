// The caller does not pass an `#[implicit_position_argument]`: `f` takes one
// argument here, not two.
rustala::rustala! {
  declaration f content integer
    depends on #[implicit_position_argument] pos content code_location, x content integer
    equals x

  declaration g content integer equals f of 1, 2
}
fn main() {}
