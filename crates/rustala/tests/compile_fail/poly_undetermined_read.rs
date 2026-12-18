// Catala accepts this: `number of` reads `vs.1`, whose element type `a`
// nothing determines. Rustala fixes only the type variables of the parts of
// a result that are never read, so Rust still asks for a type here.
rustala::rustala! {
  declaration two content (list of anything of type a, list of anything of type b)
    depends on dummy content integer
    equals ([], [])

  declaration n content integer equals
    let vs equals two of 0 in
    number of vs.1
}
fn main() {}
