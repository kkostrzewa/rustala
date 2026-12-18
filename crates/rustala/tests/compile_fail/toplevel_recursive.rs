// A top-level function cannot call itself: Catala has no recursion.
rustala::rustala! {
  declaration fact content integer depends on n content integer
    equals if n = 0 then 1 else n * fact of (n - 1)
}
fn main() {}
