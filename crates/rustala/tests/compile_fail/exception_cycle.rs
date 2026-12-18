rustala::rustala! {
  declaration scope S:
    output x content integer
  scope S:
    label a exception b definition x equals 1
    label b exception a definition x equals 2
}
fn main() {}
