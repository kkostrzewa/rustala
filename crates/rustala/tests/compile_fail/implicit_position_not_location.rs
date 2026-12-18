// `#[implicit_position_argument]` only goes on a `code_location` parameter.
rustala::rustala! {
  declaration f content integer
    depends on #[implicit_position_argument] pos content integer, x content integer
    equals x
}
fn main() {}
