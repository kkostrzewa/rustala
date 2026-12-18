// Catala rejects `=` on functions.
rustala::rustala! {
  declaration scope S:
    output f content integer depends on x content integer
    output same content boolean

  scope S:
    definition f of x equals x + 1
    definition same equals f = f
}
fn main() {}
