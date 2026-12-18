// `anything` is only for top-level definitions.
rustala::rustala! {
  declaration scope S:
    input x content list of anything of type t
    output y content integer

  scope S:
    definition y equals number of x
}
fn main() {}
