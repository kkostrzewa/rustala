// Catala rejects `integer of` a boolean when type checking.
rustala::rustala! {
  declaration scope A:
    output x content integer

  scope A:
    definition x equals integer of true
}
fn main() {}
