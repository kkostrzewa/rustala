// `t.S.f` where `f` is not an output of scope `S`: rejected as Catala
// rejects `(output of S).f` for a non-output `f`.
rustala::rustala! {
  declaration scope Inner:
    input x content integer
    internal doubled content integer
    output y content integer

  declaration scope Outer:
    output a content integer

  scope Inner:
    definition doubled equals x * 2
    definition y equals doubled

  scope Outer:
    definition a equals
      let t equals output of Inner with { -- x: 3 } in
      t.Inner.doubled
}
fn main() {}
